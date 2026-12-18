use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=ui/app.ico");
    println!("cargo:rerun-if-changed=ui/app.rc");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let mut rc = PathBuf::from("rc.exe");
    if let Ok(program_files) = env::var("ProgramFiles(x86)") {
        let sdk = PathBuf::from(program_files).join(r"Windows Kits\10\bin");
        if let Ok(versions) = std::fs::read_dir(sdk)
            && let Some(bin) = versions
                .flatten()
                .map(|v| v.path().join(r"x64\rc.exe"))
                .filter(|f| f.exists())
                .max()
        {
            rc = bin;
        }
    }
    let res = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app.res");
    assert!(
        Command::new(rc)
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("ui/app.rc")
            .status()
            .expect("Install the Windows SDK for rc.exe")
            .success()
    );
    println!("cargo:rustc-link-arg-bin=studio={}", res.display());
}
