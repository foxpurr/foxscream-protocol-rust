use std::{env, path::PathBuf};

use clap::{Parser, Subcommand};

#[derive(Subcommand)]
enum Command {
    /// Generate Rust code from .proto files
    GenProto,
}

/// Utility binary for performing various tasks related to the project
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Entry point for the xtask binary
fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::GenProto => {
            if let Err(e) = gen_proto() {
                eprintln!("Error: {e}");
            }
        }
    }
}

/// Generate Rust code from .proto files
fn gen_proto() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let out_dir = root.join("src/protobuf");
    std::fs::create_dir_all(&out_dir)?;

    unsafe {
        env::set_var("PROTOC", protoc_bin_vendored::protoc_bin_path().unwrap());
    }

    prost_build::Config::new()
        .out_dir(&out_dir)
        .compile_protos(
            &[
                root.join("../protobuf/client.proto"),
                root.join("../protobuf/server.proto"),
            ],
            &[root.join("../protobuf/")],
        )?;

    println!("Generated protobuf code in {}", out_dir.display());
    Ok(())
}
