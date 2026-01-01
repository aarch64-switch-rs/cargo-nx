use std::{fs::File, path::PathBuf};

use linkle::format::nxo::Nxo;

/// The `elf2nso` subcommand CLI arguments.
/// Compatible with switch-tools elf2nso CLI.
#[derive(clap::Args)]
pub struct Args {
    /// Input ELF file
    #[arg(value_name = "elf-file")]
    pub elf_file: PathBuf,

    /// Output NSO file
    #[arg(value_name = "nso-file")]
    pub nso_file: PathBuf,
}

/// Handle the `elf2nso` subcommand.
pub fn handle_subcommand(args: Args) {
    // Validate input ELF file exists
    if !args.elf_file.exists() {
        eprintln!(
            "Error: ELF file does not exist: {}",
            args.elf_file.display()
        );
        std::process::exit(1);
    }

    if !args.elf_file.is_file() {
        eprintln!("Error: ELF path is not a file: {}", args.elf_file.display());
        std::process::exit(1);
    }

    // Load ELF and convert to NSO
    let elf_path = args.elf_file.to_string_lossy();
    let Ok(mut nxo) = Nxo::from_elf(&elf_path) else {
        eprintln!("Error: Failed to parse ELF file");
        std::process::exit(1);
    };

    // Create output file
    let Ok(mut output) = File::create(&args.nso_file) else {
        eprintln!(
            "Error: Failed to create output file {}",
            args.nso_file.display()
        );
        std::process::exit(1);
    };

    // Write NSO
    if nxo.write_nso(&mut output).is_err() {
        eprintln!("Error: Failed to write NSO");
        std::process::exit(1);
    }

    println!("Created {}", args.nso_file.display());
}
