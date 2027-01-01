use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use xaes_256_gcm::Xaes256Gcm;
use xaes_256_gcm::aead::KeyInit;

use clap::Parser;

use pass::EncData;

mod consts {
    use super::*;

    const SYMMETRIC_KEY_FILENAME: &str = "xaes-256-gcm.asc";

    fn get_path_to_symmetric_key() -> PathBuf {
        let private_repo = dirs::nvk::private_monorepo();
        assert!(
            private_repo.is_dir(),
            "Private monorepo does not exist at {}",
            private_repo.display()
        );
        private_repo.join(SYMMETRIC_KEY_FILENAME)
    }

    pub fn symmetric_key_filepath() -> &'static Path {
        static P: OnceLock<PathBuf> = OnceLock::new();
        P.get_or_init(get_path_to_symmetric_key)
    }
}

mod cli {
    use super::*;
    use clap::{Args, Subcommand as ClapSubcommand};

    /// Batch operation on input-output pairs.
    #[derive(Debug, Args)]
    pub struct Batch {
        #[arg(long)]
        pub encrypt: bool,

        #[arg(long)]
        pub decrypt: bool,

        /// A list of filepaths, grouped into pairs, where the first of each
        /// pair is the input file and the second of each pair is the output file.
        pub files: Vec<PathBuf>,
    }

    /// Decrypt a file.
    #[derive(Debug, Args)]
    pub struct Decrypt {
        /// The input file.
        pub input: PathBuf,

        /// The output file.
        #[arg(long, short = 'o')]
        pub output: PathBuf,
    }

    /// Encrypt a file.
    #[derive(Debug, Args)]
    pub struct Encrypt {
        /// The input file.
        pub input: PathBuf,

        /// The output file.
        #[arg(long, short = 'o')]
        pub output: PathBuf,
    }

    #[derive(Debug, ClapSubcommand)]
    pub enum Subcommand {
        Batch(Batch),
        Decrypt(Decrypt),
        Encrypt(Encrypt),
        /// Walk and encrypt everything that's not encrypted.
        Walk,
    }

    #[derive(Debug, Parser)]
    #[command(version, about, long_about = None)]
    pub struct Opts {
        #[command(subcommand)]
        pub command: Subcommand,
    }
}

fn __get_cipher() -> Option<Xaes256Gcm> {
    let keypath = consts::symmetric_key_filepath();
    let Some(key) = pass::get_symmetric_key(keypath) else {
        println!("No key found at {}", keypath.display());
        return None;
    };
    Some(Xaes256Gcm::new(&key))
}

fn __encrypt(cipher: &Xaes256Gcm, input: &Path, output: &Path) {
    let Ok(plaintext) = fs::read(input) else {
        return println!("Unable to read input file.");
    };
    let enc_data = EncData::new(&plaintext, &cipher);
    enc_data.save_to_file(output);
}

fn __decrypt(cipher: &Xaes256Gcm, input: &Path, output: &Path) {
    let Some(enc_data) = EncData::load_from_file(input) else {
        return println!("Unable to read encrypted file. Possible data corruption.");
    };
    let data = enc_data.decrypt(&cipher);
    fs::write(output, &data).unwrap();
}

fn __batch(cipher: &Xaes256Gcm, opts: cli::Batch) {
    if opts.files.len() % 2 != 0 {
        return println!(
            "The input-output file list should have an even count of files."
        );
    }
    if opts.encrypt {
        for pair in opts.files.chunks(2) {
            let input = &pair[0];
            let output = &pair[1];
            println!("{} -> {}", input.display(), output.display());
            __encrypt(cipher, input, output);
        }
    } else if opts.decrypt {
        for pair in opts.files.chunks(2) {
            let input = &pair[0];
            let output = &pair[1];
            println!("{} -> {}", input.display(), output.display());
            __decrypt(cipher, input, output);
        }
    } else {
        println!("Please specify an action with --decrypt or --encrypt");
    }
}

fn __walk(cipher: &Xaes256Gcm) {
    for x in ignore::Walk::new(".") {
        let Ok(x) = x else { continue };
        let Some(ft) = x.file_type() else { continue };
        if !ft.is_file() {
            continue;
        }
        let path = x.path();
        if let Some(_) = EncData::load_from_file(path) {
            println!("Already encrypted: {}", path.display());
        } else {
            println!("Encrypt: {}", path.display());
            __encrypt(cipher, path, path);
        }
    }
}

fn main() {
    let opts = cli::Opts::parse();
    let Some(cipher) = __get_cipher() else { return };
    match opts.command {
        cli::Subcommand::Batch(opts) => __batch(&cipher, opts),
        cli::Subcommand::Decrypt(opts) => __decrypt(&cipher, &opts.input, &opts.output),
        cli::Subcommand::Encrypt(opts) => __encrypt(&cipher, &opts.input, &opts.output),
        cli::Subcommand::Walk => __walk(&cipher),
    }
}
