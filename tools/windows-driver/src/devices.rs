//! The Kobo and the Kindle of the checks (docs/platforms/vm-windows.md, "Kobo and Kindle").
//!
//! - `upload` copies an image of this Mac (`~/kobo/kobo.img`, `~/kindle/kindle.img`) once
//!   into a custom block volume of Incus: the volume goes to the Windows VM as an empty disk,
//!   the image goes in as a gzip file, and the VM writes it to the disk, which stays
//!   offline, so Windows never writes to the image. An image without a partition table
//!   (the Kobo) goes after an MBR of one partition. The volume then leaves the Windows VM.
//! - `attach` gives the Windows VM a clone of the volume as a USB disk: Windows sees a fixed
//!   drive on the USB bus with a drive letter. `detach` removes the clone.
//!
//! The image on this Mac is never written.

use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{ps, scratch, win_vm};

/// The storage pool of the volumes.
const POOL: &str = "default";

/// An e-reader of the checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device {
    /// The name of the command and of the device of the Windows VM.
    pub name: &'static str,
    /// The custom volume that holds the image.
    pub volume: &'static str,
    /// The image on this Mac, relative to the home folder.
    pub image: &'static str,
    /// The variable of the environment that names another image.
    pub variable: &'static str,
    /// The image is a file system without a partition table: its volume gets an MBR with
    /// one partition over the image ([`mbr_sector`]), because Windows mounts nothing of
    /// such a disk.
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

/// The size of a volume for an image of `bytes`: whole MiB, at least the image.
pub fn volume_mib(bytes: u64) -> u64 {
    bytes.div_ceil(1 << 20)
}

/// The first MiB of a volume with a partition table: the MBR, then nothing up to the
/// partition.
const PARTITION_START: u64 = 1 << 20;

/// The size of the volume of `device` for an image of `bytes`: one more MiB for the
/// partition table of an image without one.
pub fn volume_mib_of(device: &Device, bytes: u64) -> u64 {
    volume_mib(bytes)
        + if device.partition {
            PARTITION_START >> 20
        } else {
            0
        }
}

/// The MBR of a disk with one FAT32 partition (LBA, type 0x0C) from the first MiB over an
/// image of `bytes`.
pub fn mbr_sector(bytes: u64) -> [u8; 512] {
    let mut mbr = [0u8; 512];
    let first = (PARTITION_START / 512) as u32;
    let count = u32::try_from(bytes.div_ceil(512)).unwrap_or(u32::MAX);
    let entry = &mut mbr[446..462];
    // The CHS fields stay 0: Windows reads the LBA fields.
    entry[4] = 0x0C;
    entry[8..12].copy_from_slice(&first.to_le_bytes());
    entry[12..16].copy_from_slice(&count.to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;
    mbr
}

/// The volume of the clone of `device` for the VM `vm`.
pub fn clone_name(device: &Device, vm: &str) -> String {
    format!("{vm}-{}", device.name)
}

/// The PowerShell script that writes the gzip image `gz` of `bytes` to the empty disk of
/// its volume. It takes the disk offline first, so that Windows mounts no volume of it,
/// and writes whole sectors. With `partition`, it writes the MBR of [`mbr_sector`] first
/// and the image from the first MiB.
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

/// The image of `device` on this Mac.
fn image_of(device: &Device) -> Result<PathBuf> {
    if let Some(path) = std::env::var_os(device.variable) {
        return Ok(PathBuf::from(path));
    }
    let home = std::env::home_dir().ok_or("no home folder")?;
    Ok(home.join(device.image))
}

/// True if the storage pool of the volumes has the volume `volume`.
pub(crate) fn volume_exists(incus: &Incus, volume: &str) -> bool {
    let target = format!("{}:{POOL}", incus.remote());
    incus.succeeds(&["storage", "volume", "show", &target, volume])
}

/// Copies the image of `device` into its volume, once.
pub fn upload(incus: &Incus, device: &Device) -> Result<i32> {
    if volume_exists(incus, device.volume) {
        eprintln!("{}: the volume {} exists", device.name, device.volume);
        return Ok(0);
    }
    let image = image_of(device)?;
    let bytes = std::fs::metadata(&image)
        .map_err(|e| format!("{}: {e}", image.display()))?
        .len();
    let pool = format!("{}:{POOL}", incus.remote());
    let size = format!("size={}MiB", volume_mib_of(device, bytes));
    incus.run(&[
        "storage",
        "volume",
        "create",
        &pool,
        device.volume,
        "--type=block",
        &size,
    ])?;
    let vm = win_vm();
    let result = write_into(incus, device, &image, bytes, &vm, &pool);
    // The volume leaves the Windows VM also after a failure.
    let detached = incus.run(&["storage", "volume", "detach", &pool, device.volume, &vm]);
    if !matches!(result, Ok(0)) {
        // A volume with a part of the image must not count as done.
        incus.run(&["storage", "volume", "delete", &pool, device.volume])?;
    }
    detached?;
    result
}

fn write_into(
    incus: &Incus,
    device: &Device,
    image: &Path,
    bytes: u64,
    vm: &str,
    pool: &str,
) -> Result<i32> {
    incus.run(&["storage", "volume", "attach", pool, device.volume, vm])?;
    let gz = scratch()?.join(format!("{}.img.gz", device.name));
    eprintln!("{}: compressing {}", device.name, image.display());
    gzip(image, &gz)?;
    let guest = format!("C:/work/{}.img.gz", device.name);
    eprintln!("{}: sending the image", device.name);
    incus.push(&gz, vm, &guest)?;
    // The gzip file is a copy of a private image: it leaves the scratch folder at once.
    let _ = std::fs::remove_file(&gz);
    // The disk shows in the VM a moment after the attach.
    std::thread::sleep(Duration::from_secs(5));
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

/// Gives the VM `vm` a new clone of the volume of `device` as a USB disk, and prints
/// the drive letter that Windows gives it.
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
    std::thread::sleep(Duration::from_secs(10));
    // The USB disk of QEMU is a fixed drive (it does not say "removable"): every lettered
    // volume but the system drive of the Windows VM is the device.
    incus.ps(
        vm,
        r#"Get-Volume | Where-Object { $_.DriveLetter -and $_.DriveLetter -ne "C" -and $_.DriveType -in "Removable", "Fixed" } |
    ForEach-Object { Write-Output "$($_.DriveLetter): $($_.FileSystemLabel)" }
exit 0"#,
        &scratch()?,
    )
}

/// Removes the device of `device` from the VM `vm` and deletes its clone.
pub fn detach(incus: &Incus, device: &Device, vm: &str) -> Result<i32> {
    let name = incus.name(vm);
    let _ = incus.succeeds(&["config", "device", "remove", &name, device.name]);
    let clone = clone_name(device, vm);
    if volume_exists(incus, &clone) {
        let pool = format!("{}:{POOL}", incus.remote());
        incus.run(&["storage", "volume", "delete", &pool, &clone])?;
    }
    Ok(0)
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
