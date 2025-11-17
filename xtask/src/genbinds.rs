use crate::{
    BINDPATH_FABRIC_LOADER, BINDPATH_FABRIC_API, BINDING_PATHS, PS, JO_BIN_PATH, FORM_BIN_PATH,
    tools::{pipe_cmd_output, run_cmd, run_cmd_stdout},
};
use clap::ValueEnum;
use std::process::Stdio;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum Binding {
    All,
    Api,
    Loader,
}

pub fn run(binding: Binding) {
    match binding {
        Binding::All => {
            for path in BINDING_PATHS {
                generate_bindings(path);
            }
        },
        Binding::Api => generate_bindings(BINDPATH_FABRIC_API),
        Binding::Loader => generate_bindings(BINDPATH_FABRIC_LOADER),
    }
}

fn generate_bindings(binding_path: &str) {
    println!(
        "Generating bindings for '{}'",
        std::path::Path::new(binding_path)
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
    );
    println!("  - Generating bindings...");
    pipe_cmd_output(
        JO_BIN_PATH,
        &["generate", "--config", "java-oxide.yaml"],
        Some(binding_path),
        format!("{}{PS}java-oxide-output.txt", binding_path),
    ).unwrap();
    println!("  - Separating bindings...");
    run_cmd_stdout(
        FORM_BIN_PATH,
        &["--input", "full-bindings.rs", "--outdir", "src"],
        Some(binding_path),
        Stdio::null(),
        Some(Stdio::null()),
    ).unwrap();
    println!("  - Formatting bindings...");
    run_cmd(
        "cargo",
        &[
            "fmt",
            "--",
            "--config-path",
            format!("..{PS}rustfmt.toml").as_str(),
        ],
        Some(binding_path),
    ).unwrap();
    println!("  - Checking code...");
    pipe_cmd_output(
        "cargo",
        &["check"],
        Some(binding_path),
        format!("{}{PS}cargo-check-output.txt", binding_path),
    ).unwrap();
    println!("Done\n");
}
