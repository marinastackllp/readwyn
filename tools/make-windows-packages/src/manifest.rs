//! The `AppxManifest.xml` of the package (docs/platforms/windows.md, "The package").

use ryn_parse::escape::xml;

/// The file types that open in Readwyn: those of the Linux menu entry
/// (`linux/app/com.readwyn.Readwyn.desktop`). They show under Open with. The default app of
/// the user does not change.
pub const FILE_TYPES: [&str; 10] = [
    ".epub", ".mobi", ".azw", ".azw3", ".pdf", ".cbz", ".cb7", ".cbt", ".pdb", ".oeb",
];

/// The id of the startup task of the background server (`crates/ryn-app/src/login_item.rs`).
pub const STARTUP_TASK: &str = "ReadwynServer";

/// What differs from one package to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The name of the identity: the name that the Store reserved for the app.
    pub name: String,
    /// The publisher of the identity: the subject of the certificate that signs it
    /// (`CN=...`). The Store signs the package of the Store with its own.
    pub publisher: String,
    /// `MAJOR.MINOR.PATCH.0`: the Store keeps the fourth part for itself.
    pub version: String,
    /// The port of the server, for the rule of the firewall.
    pub port: u16,
    /// The line under the name.
    pub description: String,
    /// The languages of the app: the folders of `locales/`, English first
    /// (`ryn_language_declarations::Catalog::languages`).
    pub languages: Vec<String>,
}

/// The four-part version of a version of Cargo, with `revision` as its fourth part:
/// `0.1.0` and 0 give `0.1.0.0`. A version with a suffix (`-beta`) or not three numbers
/// gives `None`. A revision above 0 is a second build of one release (`--revision`), for
/// example a check that a newer package installs over the old one.
pub fn package_version_with(cargo: &str, revision: u16) -> Option<String> {
    let parts: Vec<&str> = cargo.split('.').collect();
    let numbers = parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok()
        });
    numbers.then(|| format!("{}.{revision}", parts.join(".")))
}

/// The manifest. The app is a full-trust desktop app (`runFullTrust`). Its folders in
/// `%LOCALAPPDATA%` are not virtualized (`unvirtualizedResources`,
/// `FileSystemWriteVirtualization` off): the removal of the package keeps the libraries
/// and the settings. The startup task starts `readwyn.exe --server` at login while the app
/// turns it on. The alias `readwyn-cli.exe` puts the console program of the command line on
/// the `Path` of the user (`docs/engine/cli.md`). `<Resources>` declares each language of the app, the first as the default.
pub fn appx_manifest(p: &Package) -> String {
    let types: String = FILE_TYPES
        .iter()
        .map(|t| format!("            <uap:FileType>{t}</uap:FileType>\n"))
        .collect();
    let resources: String = p
        .languages
        .iter()
        .map(|l| format!("    <Resource Language=\"{}\"/>\n", xml(l)))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<Package
  xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
  xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
  xmlns:uap3="http://schemas.microsoft.com/appx/manifest/uap/windows10/3"
  xmlns:uap10="http://schemas.microsoft.com/appx/manifest/uap/windows10/10"
  xmlns:desktop="http://schemas.microsoft.com/appx/manifest/desktop/windows10"
  xmlns:desktop2="http://schemas.microsoft.com/appx/manifest/desktop/windows10/2"
  xmlns:desktop6="http://schemas.microsoft.com/appx/manifest/desktop/windows10/6"
  xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
  IgnorableNamespaces="uap uap3 uap10 desktop desktop2 desktop6 rescap">
  <Identity Name="{name}" Publisher="{publisher}" Version="{version}" ProcessorArchitecture="x64"/>
  <Properties>
    <DisplayName>Readwyn</DisplayName>
    <PublisherDisplayName>Readwyn</PublisherDisplayName>
    <Logo>assets\StoreLogo.png</Logo>
    <desktop6:FileSystemWriteVirtualization>disabled</desktop6:FileSystemWriteVirtualization>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.22621.0" MaxVersionTested="10.0.26100.0"/>
    <PackageDependency Name="{vclibs}" MinVersion="{vclibs_version}" Publisher="{microsoft}"/>
  </Dependencies>
  <Resources>
{resources}  </Resources>
  <Applications>
    <Application Id="Readwyn" Executable="readwyn.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="Readwyn" Description="{description}" BackgroundColor="transparent" Square150x150Logo="assets\Square150x150Logo.png" Square44x44Logo="assets\Square44x44Logo.png">
        <uap:DefaultTile Wide310x150Logo="assets\Wide310x150Logo.png" Square71x71Logo="assets\Square71x71Logo.png" Square310x310Logo="assets\Square310x310Logo.png"/>
        <uap:SplashScreen Image="assets\SplashScreen.png"/>
      </uap:VisualElements>
      <Extensions>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap:FileTypeAssociation Name="books">
            <uap:SupportedFileTypes>
{types}            </uap:SupportedFileTypes>
          </uap:FileTypeAssociation>
        </uap:Extension>
        <uap:Extension Category="windows.protocol">
          <uap:Protocol Name="readwyn"/>
        </uap:Extension>
        <desktop:Extension Category="windows.startupTask" Executable="readwyn.exe" EntryPoint="Windows.FullTrustApplication" uap10:Parameters="--server">
          <desktop:StartupTask TaskId="{task}" Enabled="false" DisplayName="Readwyn server"/>
        </desktop:Extension>
        <uap3:Extension Category="windows.appExecutionAlias" Executable="readwyn-cli.exe" EntryPoint="Windows.FullTrustApplication">
          <uap3:AppExecutionAlias>
            <desktop:ExecutionAlias Alias="readwyn-cli.exe"/>
          </uap3:AppExecutionAlias>
        </uap3:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Extensions>
    <desktop2:Extension Category="windows.firewallRules">
      <desktop2:FirewallRules Executable="readwyn.exe">
        <desktop2:Rule Direction="in" IPProtocol="TCP" Profile="all" LocalPortMin="{port}" LocalPortMax="{port}"/>
      </desktop2:FirewallRules>
    </desktop2:Extension>
  </Extensions>
  <Capabilities>
    <rescap:Capability Name="runFullTrust"/>
    <rescap:Capability Name="unvirtualizedResources"/>
  </Capabilities>
</Package>
"#,
        name = xml(&p.name),
        publisher = xml(&p.publisher),
        version = xml(&p.version),
        description = xml(&p.description),
        resources = resources,
        task = STARTUP_TASK,
        port = p.port,
        vclibs = VCLIBS.0,
        vclibs_version = VCLIBS.1,
        microsoft = xml(MICROSOFT),
    )
}

/// The framework package of the Visual C++ runtime for desktop apps, with its least
/// version. `readwyn.exe` and `onnxruntime.dll` load `vcruntime140.dll`; the Store
/// installs the framework with the app. The framework gives the C runtime to `readwyn.exe`
/// and `readwyn-cli.exe`, also on a Windows without the Visual C++ runtime.
pub const VCLIBS: (&str, &str) = ("Microsoft.VCLibs.140.00.UWPDesktop", "14.0.30704.0");

/// The publisher of the frameworks of Microsoft.
const MICROSOFT: &str =
    "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";

#[cfg(test)]
#[path = "manifest_tests.rs"]
mod tests;
