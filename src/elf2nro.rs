use std::{fs::File, path::PathBuf};

use linkle::format::{nacp::Nacp, nxo::Nxo, romfs::RomFs};

/// The `elf2nro` subcommand CLI arguments.
/// Compatible with switch-tools elf2nro CLI.
#[derive(clap::Args)]
pub struct Args {
    /// Input ELF file
    #[arg(value_name = "elf-file")]
    pub elf_file: PathBuf,

    /// Output NRO file
    #[arg(value_name = "nro-file")]
    pub nro_file: PathBuf,

    /// Embeds icon into the output file (256x256 JPEG)
    #[arg(long = "icon", value_name = "iconpath")]
    pub icon: Option<PathBuf>,

    /// Embeds control.nacp into the output file (JSON format only)
    #[arg(long = "nacp", value_name = "control.nacp")]
    pub nacp: Option<PathBuf>,

    /// Builds and embeds RomFS from directory into the output file
    #[arg(long = "romfsdir", value_name = "directory")]
    pub romfs_dir: Option<PathBuf>,
}

/// Handle the `elf2nro` subcommand.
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

    // Load RomFS from directory if provided
    let romfs = args.romfs_dir.as_ref().map(|romfs_dir| {
        if !romfs_dir.exists() {
            eprintln!(
                "Error: RomFS directory does not exist: {}",
                romfs_dir.display()
            );
            std::process::exit(1);
        }
        let Ok(romfs) = RomFs::from_directory(romfs_dir) else {
            eprintln!("Error: Failed to build RomFS from directory");
            std::process::exit(1);
        };
        romfs
    });

    // Get icon path string if provided
    let icon = args.icon.as_ref().map(|icon_path| {
        if !icon_path.exists() {
            eprintln!("Error: Icon file does not exist: {}", icon_path.display());
            std::process::exit(1);
        }
        icon_path.to_string_lossy().into_owned()
    });

    // Load NACP from JSON if provided
    let nacp = args.nacp.as_ref().map(|nacp_path| {
        if !nacp_path.exists() {
            eprintln!("Error: NACP file does not exist: {}", nacp_path.display());
            std::process::exit(1);
        }
        let nacp_str = nacp_path.to_string_lossy();
        let Ok(nacp) = Nacp::from_json(&nacp_str) else {
            eprintln!("Error: Failed to parse NACP JSON");
            eprintln!("Note: Only JSON NACP format is supported, not binary .nacp files");
            std::process::exit(1);
        };
        nacp
    });

    // Load ELF and convert to NRO
    let elf_path = args.elf_file.to_string_lossy();
    let Ok(mut nxo) = Nxo::from_elf(&elf_path) else {
        eprintln!("Error: Failed to parse ELF file");
        std::process::exit(1);
    };

    // Create output file
    let Ok(mut output) = File::create(&args.nro_file) else {
        eprintln!(
            "Error: Failed to create output file {}",
            args.nro_file.display()
        );
        std::process::exit(1);
    };

    // Write NRO
    if nxo
        .write_nro(&mut output, romfs, icon.as_deref(), nacp)
        .is_err()
    {
        eprintln!("Error: Failed to write NRO");
        std::process::exit(1);
    }

    println!("Created {}", args.nro_file.display());
}
