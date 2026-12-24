use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{instance_scratch, ps, scratch, win_vm};

const POOL: &str = "default";

const DISK_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 5_000 });
const DRIVE_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 10_000 });

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device {
    pub name: &'static str,
    pub volume: &'static str,
    pub image: &'static str,
    pub variable: &'static str,
    /// Windows mounts nothing of a disk without a partition table: such an image gets an MBR
    /// ([`mbr_sector`]).
    pub partition: bool,
}

pub const KOBO: Device = Device {
    name: "kobo",
    volume: "readwyn-kobo-mbr",
    image: "kobo/kobo.img",
    variable: "KOBO_IMAGE",
    partition: true,
};

pub const KINDLE: Device = Device {
    name: "kindle",
    volume: "readwyn-kindle",
    image: "kindle/kindle.img",
    variable: "KINDLE_IMAGE",
    partition: false,
};

pub fn volume_mib(bytes: u64) -> u64 {
    bytes.div_ceil(1 << 20)
}

const PARTITION_START: u64 = 1 << 20;

pub fn volume_mib_of(device: &Device, bytes: u64) -> u64 {
    volume_mib(bytes)
        + if device.partition {
            PARTITION_START >> 20
        } else {
            0
        }
}

pub fn mbr_sector(bytes: u64) -> [u8; 512] {
    let mut mbr = [0u8; 512];
    let first = (PARTITION_START / 512) as u32;
    let count = u32::try_from(bytes.div_ceil(512)).unwrap_or(u32::MAX);
    let entry = &mut mbr[446..462];
    entry[4] = 0x0C;
    entry[8..12].copy_from_slice(&first.to_le_bytes());
    entry[12..16].copy_from_slice(&count.to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;
    mbr
}

pub fn clone_name(device: &Device, vm: &str) -> String {
    format!("{vm}-{}", device.name)
}

pub fn upload_name(device: &Device, vm: &str) -> String {
    format!("{}-upload-{vm}", device.volume)
}

/// The disk goes offline first, so that Windows mounts no volume of it.
pub fn write_script(gz: &str, bytes: u64, partition: bool) -> String {
    let extra = if partition { PARTITION_START } else { 0 };
    let size = (volume_mib(bytes) << 20) + extra;
    let mbr = if partition {
        let bytes: Vec<String> = mbr_sector(bytes).iter().map(u8::to_string).collect();
        format!(
            "[byte[]] $mbr = @({})\n$out.Write($mbr, 0, 512)\n$out.Seek({PARTITION_START}, [IO.SeekOrigin]::Begin) | Out-Null\n",
            bytes.join(",")
        )
    } else {
        String::new()
    };
    format!(
        r#"$disk = Get-Disk | Where-Object {{ $_.Size -eq {size} -and $_.PartitionStyle -eq "RAW" -and -not $_.IsBoot }} | Select-Object -First 1
if (-not $disk) {{ Write-Output "no empty disk of {size} bytes"; exit 2 }}
if (-not $disk.IsOffline) {{ Set-Disk -Number $disk.Number -IsOffline $true }}
$in = [IO.File]::OpenRead({gz})
$zip = New-Object IO.Compression.GZipStream($in, [IO.Compression.CompressionMode]::Decompress)
$out = New-Object IO.FileStream("\\.\PhysicalDrive$($disk.Number)", [IO.FileMode]::Open, [IO.FileAccess]::Write)
{mbr}$buffer = New-Object byte[] (4MB)
$total = 0
while ($true) {{
    $filled = 0
    while ($filled -lt $buffer.Length) {{
        $n = $zip.Read($buffer, $filled, $buffer.Length - $filled)
        if ($n -eq 0) {{ break }}
        $filled += $n
    }}
    if ($filled -eq 0) {{ break }}
    $whole = [int]([math]::Ceiling($filled / 512) * 512)
    if ($whole -gt $filled) {{ [Array]::Clear($buffer, $filled, $whole - $filled) }}
    $out.Write($buffer, 0, $whole)
    $total += $filled
    if ($filled -lt $buffer.Length) {{ break }}
}}
$out.Flush(); $out.Close(); $zip.Close(); $in.Close()
Remove-Item {gz}
Write-Output "wrote $total bytes to disk $($disk.Number)"
if ($total -ne {bytes}) {{ exit 3 }}
exit 0"#,
        gz = ps::quote(gz),
    )
}

fn image_of(device: &Device) -> Result<PathBuf> {
    if let Some(path) = std::env::var_os(device.variable) {
        return Ok(PathBuf::from(path));
    }
    let home = std::env::home_dir().ok_or("no home folder")?;
    Ok(home.join(device.image))
}

pub(crate) fn volume_exists(incus: &Incus, volume: &str) -> bool {
    let target = format!("{}:{POOL}", incus.remote());
    incus.succeeds(&["storage", "volume", "show", &target, volume])
}

pub fn upload(incus: &Incus, device: &Device) -> Result<i32> {
    let vm = win_vm();
    remove_upload(incus, device, &vm)?;
    if volume_exists(incus, device.volume) {
        eprintln!("{}: the volume {} exists", device.name, device.volume);
        return Ok(0);
    }
    let image = image_of(device)?;
    let bytes = std::fs::metadata(&image)
        .map_err(|e| format!("{}: {e}", image.display()))?
        .len();
    let pool = format!("{}:{POOL}", incus.remote());
    let volume = upload_name(device, &vm);
    let size = format!("size={}MiB", volume_mib_of(device, bytes));
    incus.run(&[
        "storage",
        "volume",
        "create",
        &pool,
        &volume,
        "--type=block",
        &size,
    ])?;
    let result = write_into(incus, device, &image, bytes, &vm, &pool).and_then(|code| {
        if code == 0 {
            incus.run(&["storage", "volume", "detach", &pool, &volume, &vm])?;
            incus.name_written_volume(&volume, device.volume)?;
        }
        Ok(code)
    });
    let removed = remove_upload(incus, device, &vm);
    let code = result?;
    removed.map(|()| code)
}

fn remove_upload(incus: &Incus, device: &Device, vm: &str) -> Result<()> {
    let volume = upload_name(device, vm);
    if !volume_exists(incus, &volume) {
        return Ok(());
    }
    let pool = format!("{}:{POOL}", incus.remote());
    let _ = incus.succeeds(&["storage", "volume", "detach", &pool, &volume, vm]);
    incus.run(&["storage", "volume", "delete", &pool, &volume])
}

fn write_into(
    incus: &Incus,
    device: &Device,
    image: &Path,
    bytes: u64,
    vm: &str,
    pool: &str,
) -> Result<i32> {
    incus.run(&[
        "storage",
        "volume",
        "attach",
        pool,
        &upload_name(device, vm),
        vm,
        device.volume,
    ])?;
    let gz = instance_scratch(vm)?.join(format!("{}.img.gz", device.name));
    eprintln!("{}: compressing {}", device.name, image.display());
    gzip(image, &gz)?;
    let guest = format!("C:/work/{}.img.gz", device.name);
    eprintln!("{}: sending the image", device.name);
    incus.push(&gz, vm, &guest)?;
    let _ = std::fs::remove_file(&gz);
    // The disk shows in the VM a moment after the attach.
    std::thread::sleep(DISK_PAUSE);
    incus.ps(
        vm,
        &write_script(
            &format!(r"C:\work\{}.img.gz", device.name),
            bytes,
            device.partition,
        ),
        &scratch()?,
    )
}

fn gzip(from: &Path, to: &Path) -> Result<()> {
    let input = std::fs::File::open(from).map_err(|e| format!("{}: {e}", from.display()))?;
    let output = std::fs::File::create(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut reader = BufReader::with_capacity(1 << 20, input);
    let mut encoder =
        flate2::write::GzEncoder::new(BufWriter::new(output), flate2::Compression::fast());
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        encoder.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
    }
    encoder
        .finish()
        .and_then(|mut w| w.flush())
        .map_err(|e| format!("{}: {e}", to.display()))
}

pub fn attach(incus: &Incus, device: &Device, vm: &str) -> Result<i32> {
    if !volume_exists(incus, device.volume) {
        upload(incus, device)?;
    }
    detach(incus, device, vm)?;
    let pool = format!("{}:{POOL}", incus.remote());
    let clone = clone_name(device, vm);
    incus.run(&[
        "storage",
        "volume",
        "copy",
        &format!("{pool}/{}", device.volume),
        &format!("{pool}/{clone}"),
    ])?;
    incus.run(&[
        "config",
        "device",
        "add",
        &incus.name(vm),
        device.name,
        "disk",
        &format!("pool={POOL}"),
        &format!("source={clone}"),
        "io.bus=usb",
    ])?;
    std::thread::sleep(DRIVE_PAUSE);
    // The USB disk of QEMU is a fixed drive: it does not say "removable".
    incus.ps(
        vm,
        r#"Get-Volume | Where-Object { $_.DriveLetter -and $_.DriveLetter -ne "C" -and $_.DriveType -in "Removable", "Fixed" } |
    ForEach-Object { Write-Output "$($_.DriveLetter): $($_.FileSystemLabel)" }
exit 0"#,
        &scratch()?,
    )
}

pub fn detach(incus: &Incus, device: &Device, vm: &str) -> Result<i32> {
    let name = incus.name(vm);
    let _ = incus.succeeds(&["config", "device", "remove", &name, device.name]);
    let clone = clone_name(device, vm);
    if volume_exists(incus, &clone) {
        let pool = format!("{}:{POOL}", incus.remote());
        incus.run(&["storage", "volume", "delete", &pool, &clone])?;
    }
    remove_upload(incus, device, vm)?;
    Ok(0)
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
