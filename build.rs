fn configure_mingw_manifest() {
    if std::env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-gnu") {
        return;
    }
    let linker = std::env::var_os("RUSTC_LINKER")
        .unwrap_or_else(|| "x86_64-w64-mingw32-gcc".into());
    let Ok(output) = std::process::Command::new(linker).arg("-dumpspecs").output() else {
        return;
    };
    let specs = String::from_utf8_lossy(&output.stdout);
    let Some(endfile) = specs.lines().skip_while(|line| *line != "*endfile:").nth(1) else {
        return;
    };
    let default_manifest = "%{!shared:%:if-exists(default-manifest.o%s)}";
    if output.status.success() && endfile.contains(default_manifest) {
        let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
            .join("application-manifest.specs");
        let endfile = endfile.replace(default_manifest, "");
        std::fs::write(&path, format!("*endfile:\n{endfile}\n\n"))
            .expect("Cannot prepare the application manifest for MinGW");
        println!("cargo:rustc-link-arg=-specs={}", path.display());
    }
}

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        configure_mingw_manifest();
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Overload Optimizer");
        res.set("FileDescription", "Overload Optimizer");
        res.set("LegalCopyright", "Overload");
        res.set("CompanyName", "Overload");
        res.set("FileVersion", "1.0.0.0");
        res.set("ProductVersion", "1.0.0.0");
        res.set("InternalName", "overload-optimizer");
        res.set("OriginalFilename", "overload-optimizer.exe");
        res.set_manifest(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="Overload.Optimizer" type="win32"/>
  <description>Overload Optimizer</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>"#,
        );
        if let Err(err) = res.compile() {
            eprintln!("winresource error: {}", err);
            std::process::exit(1);
        }
    }
}
