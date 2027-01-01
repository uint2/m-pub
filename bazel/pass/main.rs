use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use xaes_256_gcm::aead::{Aead, AeadCore, Generate, Key, KeyInit};
use xaes_256_gcm::{Nonce, Xaes256Gcm};

use clap::Parser;

const MAGIC: &[u8; 8] = b"XAES256\x01";
const NONCE_LEN: usize = core::mem::size_of::<Nonce>();

struct EncData {
    nonce: Nonce,
    enc_data: Vec<u8>,
}

impl EncData {
    pub fn new(plaintext: &[u8], cipher: &Xaes256Gcm) -> Self {
        let nonce = Nonce::generate();
        let enc_data = cipher.encrypt(&nonce, plaintext).unwrap();
        Self { nonce, enc_data }
    }

    pub fn decrypt(&self, cipher: &Xaes256Gcm) -> Vec<u8> {
        cipher.decrypt(&self.nonce, &self.enc_data as &[u8]).unwrap()
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, filepath: P) {
        let mut f = fs::File::create(filepath).unwrap();
        f.write(MAGIC).unwrap();
        f.write(self.nonce.as_slice()).unwrap();
        f.write(&self.enc_data).unwrap();
    }

    pub fn from_file_bytes(bytes: &[u8]) -> Option<Self> {
        let bytes = bytes.strip_prefix(MAGIC)?;
        let (nonce_bytes, enc_data) = bytes.split_at(NONCE_LEN);
        let nonce: Nonce = Nonce::try_from(nonce_bytes).ok()?;
        Some(Self { nonce, enc_data: enc_data.to_vec() })
    }

    pub fn load_from_file<P: AsRef<Path>>(filepath: P) -> Option<Self> {
        let data = fs::read(filepath).ok()?;
        Self::from_file_bytes(&data)
    }
}

const GPG_EMAIL: &str = "brew4k@gmail.com";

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

/// one-time use.
#[allow(unused)]
fn create_and_save_key() -> Key<Xaes256Gcm> {
    let key = Key::<Xaes256Gcm>::generate();
    let data = gpg_cli::encrypt_ascii_armor(key.as_slice(), &[GPG_EMAIL]);
    std::fs::write(consts::symmetric_key_filepath(), data).unwrap();
    key
}

/// Gets the GPG-encrypted symmetric key.
fn get_symmetric_key(filepath: &Path) -> Option<Key<Xaes256Gcm>> {
    let enc_key = fs::read_to_string(filepath).ok()?;
    let key = gpg_cli::decrypt_ascii_armor(&enc_key);
    Key::<Xaes256Gcm>::try_from(&key).ok()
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
    let Some(key) = get_symmetric_key(keypath) else {
        println!("No key found at {}", keypath.display());
        return None;
    };
    Some(Xaes256Gcm::new(&key))
}

fn __encrypt(cipher: &Xaes256Gcm, input: &Path, output: &Path) {
    let Some(cipher) = __get_cipher() else { return };
    let Ok(plaintext) = fs::read(input) else {
        return println!("Unable to read input file.");
    };
    let enc_data = EncData::new(&plaintext, &cipher);
    enc_data.save_to_file(output);
}

fn __decrypt(cipher: &Xaes256Gcm, input: &Path, output: &Path) {
    let Some(cipher) = __get_cipher() else { return };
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

fn main() {
    let opts = cli::Opts::parse();
    let Some(cipher) = __get_cipher() else { return };
    match opts.command {
        cli::Subcommand::Batch(opts) => __batch(&cipher, opts),
        cli::Subcommand::Decrypt(opts) => __decrypt(&cipher, &opts.input, &opts.output),
        cli::Subcommand::Encrypt(opts) => __encrypt(&cipher, &opts.input, &opts.output),
    }
}
