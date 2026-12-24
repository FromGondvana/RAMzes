use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    println!("cargo:rerun-if-changed=../frontend/dist");
    println!("cargo:rerun-if-changed=../cmd/resources/RAMzes.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = fs::canonicalize("../cmd/resources/RAMzes.ico").unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let number = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    fs::copy(icon, out.join("RAMzes.ico")).unwrap();
    fs::write(
        out.join("ramzes.rc"),
        format!(
            r#"
3 ICON "RAMzes.ico"
1 VERSIONINFO
FILEVERSION {number}
PRODUCTVERSION {number}
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904b0"
  BEGIN
   VALUE "CompanyName", "KOS LAB\0"
   VALUE "ProductName", "RAMzes\0"
   VALUE "FileDescription", "RAMzes Memory Diagnostics and Benchmark\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "ProductVersion", "{version}\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
        ),
    )
    .unwrap();
    let (tool, args, file) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        (
            "rc.exe",
            vec!["/nologo", "/fo", "ramzes.res", "ramzes.rc"],
            "ramzes.res",
        )
    } else {
        (
            "x86_64-w64-mingw32-windres",
            vec!["ramzes.rc", "-O", "coff", "-o", "ramzes.o"],
            "ramzes.o",
        )
    };
    assert!(
        Command::new(tool)
            .current_dir(&out)
            .args(args)
            .status()
            .expect("Windows resource compiler required")
            .success()
    );
    println!("cargo:rustc-link-arg-bins={}", out.join(file).display());
}
