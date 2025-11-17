use crate::{
    EXE, FORM_BIN_PATH, FORM_PATH, INSTALL_DIR, JO_BIN_PATH, JO_PATH, PS, input,
    tools::{
        run_cmd,
        run_cmd_stdout,
        // run_cmd_stdin, spawn_cmd_stdout, wrap_exit
    },
};
use const_format::formatcp;
use std::{fs::OpenOptions, io::Write, path::Path, process::Stdio};

pub fn run() {
    std::fs::create_dir_all(INSTALL_DIR).unwrap();

    // if !command_exists("cargo-binstall") {
    //     install_binstall();
    // }
    // println!();

    if std::fs::exists(JO_BIN_PATH).unwrap() {
        let user_input: String = input!("Reinstall 'java-oxide'?  [y/N]: ");
        if user_input.to_lowercase() == "y" {
            println!("Deleting previous 'java-oxide' executable...");
            std::fs::remove_file(JO_BIN_PATH).unwrap();
            install_jo();
        }
    } else {
        install_jo();
    }
    println!();

    // if command_exists("form") {
    //     let user_input: String = input!("Reinstall 'form'?  [y/N]: ");
    //     if user_input.to_lowercase() == "y" {
    //         println!("Uninstalling 'form'...");
    //         run_cmd("cargo", &["uninstall", "form"], None);
    //         install_form();
    //     }
    // } else {
    //     install_form();
    // }
    // println!();

    if std::fs::exists(FORM_BIN_PATH).unwrap() {
        let user_input: String = input!("Reinstall 'form'?  [y/N]: ");
        if user_input.to_lowercase() == "y" {
            println!("Deleting previous 'form' executable...");
            std::fs::remove_file(FORM_BIN_PATH).unwrap();
            install_form();
        }
    } else {
        install_form();
    }
    println!();
}

fn fix_cargo_manifest(dir: &str) {
    let mut manifest: std::fs::File = OpenOptions::new()
        .read(true)
        .append(true)
        .open(Path::new(dir).join("Cargo.toml"))
        .expect("failed to open manifest");
    manifest.lock().expect("failed to lock manifest");
    manifest
        .write_all(b"\n[workspace]\n")
        .expect("failed to write to manifest");
}

fn install_form() {
    println!("Installing 'form'...");

    // run_cmd("cargo", &["binstall", "-y", "form"], None);
    if std::fs::exists(FORM_PATH).unwrap() {
        println!("  - Removing old source path...");
        std::fs::remove_dir_all(FORM_PATH).unwrap();
    }

    println!("  - Cloning 'OxidizeMC/form'...");
    run_cmd_stdout(
        "git",
        &["clone", "https://github.com/OxidizeMC/form"],
        Some(INSTALL_DIR),
        Stdio::null(),
        Some(Stdio::null()),
    )
    .unwrap();
    fix_cargo_manifest(FORM_PATH);

    println!("  - Building 'form'...");
    run_cmd("cargo", &["build", "-p", "form"], Some(FORM_PATH)).unwrap();

    println!("  - Copying built executable...");
    std::fs::copy(
        formatcp!("{}{PS}target{PS}debug{PS}form{EXE}", FORM_PATH),
        FORM_BIN_PATH,
    )
    .unwrap();

    println!("  - Removing leftovers...");
    run_cmd("cargo", &["clean", "--quiet"], Some(FORM_PATH)).unwrap();
    std::fs::remove_dir_all(FORM_PATH).unwrap();

    println!("Done");
}

fn install_jo() {
    println!("Installing 'java-oxide'...");

    if std::fs::exists(JO_PATH).unwrap() {
        println!("  - Removing old source path...");
        std::fs::remove_dir_all(JO_PATH).unwrap();
    }

    println!("  - Cloning 'OxidizeMC/java-oxide'...");
    run_cmd_stdout(
        "git",
        &["clone", "https://github.com/OxidizeMC/java-oxide"],
        Some(INSTALL_DIR),
        Stdio::null(),
        Some(Stdio::null()),
    )
    .unwrap();
    fix_cargo_manifest(JO_PATH);

    println!("  - Building 'java-oxide'...");
    run_cmd(
        "cargo",
        &["build"],
        Some(JO_PATH),
    )
    .unwrap();

    println!("  - Copying built executable...");
    std::fs::copy(
        formatcp!("{}{PS}target{PS}debug{PS}java-oxide{EXE}", JO_PATH),
        JO_BIN_PATH,
    )
    .unwrap();

    println!("  - Removing leftovers...");
    run_cmd("cargo", &["clean", "--quiet"], Some(JO_PATH)).unwrap();
    std::fs::remove_dir_all(JO_PATH).unwrap();

    println!("Done");
}

// fn install_binstall() {
//     println!("Installing 'cargo-binstall'...");
//     if cfg!(windows) {
//         run_cmd(
//             "powershell",
//             &[
//                 "-ExecutionPolicy",
//                 "Unrestricted",
//                 "-Command",
//                 "Import-Module Microsoft.PowerShell.Utility; Invoke-Expression (Invoke-WebRequest 'https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.ps1').Content",
//             ],
//             None,
//         ).unwrap();
//     } else {
//         let curl_cmd: std::process::Child = spawn_cmd_stdout(
//             "curl",
//             &[
//                 "-L",
//                 "--proto",
//                 "'=https'",
//                 "--tlsv1.2",
//                 "-sSf",
//                 "https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh",
//             ],
//             None,
//             Stdio::piped(),
//             None,
//         );
//         run_cmd_stdin("bash", &[], None, Stdio::from(curl_cmd.stdout.unwrap())).unwrap();
//         wrap_exit(curl_cmd.wait().unwrap()).unwrap();
//     }
//     println!("Done")
// }
