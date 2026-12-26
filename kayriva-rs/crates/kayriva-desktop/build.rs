use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let ico_src = manifest_dir.join("../../../packaging/assets/kayriva.ico");
    println!("cargo:rerun-if-changed={}", ico_src.display());
    if !ico_src.is_file() {
        panic!("Missing Windows icon file: {}", ico_src.display());
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_dst = out_dir.join("kayriva.ico");
    fs::copy(&ico_src, &ico_dst).expect("copy kayriva.ico to OUT_DIR");

    let ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "2.0.0-beta.1".to_string());
    let base_ver = ver.split('-').next().unwrap_or("2.0.0");
    let mut parts = base_ver
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect::<Vec<_>>();
    while parts.len() < 3 {
        parts.push(0);
    }
    let build_num = ver
        .split("beta.")
        .nth(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let ver_csv = format!("{},{},{},{}", parts[0], parts[1], parts[2], build_num);

    let rc_content = format!(
        r#"1 ICON "kayriva.ico"
1 VERSIONINFO
FILEVERSION {ver_csv}
PRODUCTVERSION {ver_csv}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Kayriva"
      VALUE "FileDescription", "Kayriva - Local-First AI Workspace"
      VALUE "FileVersion", "{ver}"
      VALUE "InternalName", "Kayriva"
      VALUE "LegalCopyright", "Apache-2.0"
      VALUE "OriginalFilename", "Kayriva.exe"
      VALUE "ProductName", "Kayriva"
      VALUE "ProductVersion", "{ver}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );

    let rc_path = out_dir.join("kayriva.rc");
    fs::write(&rc_path, rc_content).expect("write kayriva.rc");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        let res_path = out_dir.join("kayriva.res");
        let status = Command::new("rc.exe")
            .current_dir(&out_dir)
            .args(["/nologo", "/fo", "kayriva.res", "kayriva.rc"])
            .status()
            .expect("invoke rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg={}", res_path.display());
    } else {
        let windres = ["x86_64-w64-mingw32-windres", "windres"]
            .into_iter()
            .find(|bin| Command::new(bin).arg("--version").output().is_ok())
            .expect("x86_64-w64-mingw32-windres or windres not found");
        let obj_path = out_dir.join("kayriva_res.o");
        let status = Command::new(windres)
            .current_dir(&out_dir)
            .args(["-i", "kayriva.rc", "-O", "coff", "-o", "kayriva_res.o"])
            .status()
            .expect("invoke windres");
        assert!(status.success(), "windres failed");
        println!("cargo:rustc-link-arg={}", obj_path.display());
    }
}
