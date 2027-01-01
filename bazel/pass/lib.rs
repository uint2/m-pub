use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use xaes_256_gcm::aead::{Aead, Generate, Key};
use xaes_256_gcm::{Nonce, Xaes256Gcm};

const MAGIC: &[u8; 8] = b"XAES256\x01";
const NONCE_LEN: usize = core::mem::size_of::<Nonce>();

pub struct EncData {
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
        let filepath = filepath.as_ref();
        println!("Saving to: {}", filepath.display());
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
pub fn create_and_save_key() -> Key<Xaes256Gcm> {
    let key = Key::<Xaes256Gcm>::generate();
    let data = gpg_cli::encrypt_ascii_armor(key.as_slice(), &[GPG_EMAIL]);
    std::fs::write(consts::symmetric_key_filepath(), data).unwrap();
    key
}

/// Gets the GPG-encrypted symmetric key.
pub fn get_symmetric_key(filepath: &Path) -> Option<Key<Xaes256Gcm>> {
    let enc_key = fs::read_to_string(filepath).ok()?;
    let key = gpg_cli::decrypt_ascii_armor(&enc_key);
    Key::<Xaes256Gcm>::try_from(&key).ok()
}
