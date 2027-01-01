use std::fs::File;
use std::path::PathBuf;

use tokio::runtime::Runtime;

/// Maps the table name to the Entity Number.
pub const ZENT_MAP: &[(&str, Option<u8>)] = &[
    ("ZASSET", Some(1)),
    ("ZASSETGROUP", Some(2)),
    ("ZBUDGET", Some(3)),
    ("ZBUDGETAMOUNT", Some(4)),
    ("ZCATEGORY", Some(5)),
    ("ZCODEDATA", Some(6)),
    ("ZCODELINK", Some(7)),
    ("ZCURRENCY", Some(8)),
    ("ZETC", Some(9)),
    ("ZFAVTRANSACTION", Some(10)),
    ("ZINOUTCOME", Some(11)),
    ("ZMEMO", Some(12)),
    ("ZMESSAGEMACRO", Some(13)),
    ("ZMESSAGEMACRO2", Some(14)),
    ("ZPHOTO", Some(15)),
    ("ZPROPERTY", Some(16)),
    ("ZREPEATTRANSACTION", Some(17)),
    ("ZSMSRAWREAD", Some(18)),
    ("ZTAG", Some(19)),
    ("ZTXTAG", Some(20)),
    ("Z_PRIMARYKEY", None),
    ("Z_METADATA", None),
    ("Z_MODELCACHE", None),
];

fn runtime() -> Runtime {
    Runtime::new().expect("Unable to use tokio in build.rs")
}

fn main() {
    let out_file = PathBuf::from(std::env::args().skip(1).next().unwrap());
    let sqlite_files = std::env::var("SQLITE_FILES").unwrap();
    let sqlite_files: Vec<_> = sqlite_files.split(' ').collect();
    let schema_path = *sqlite_files.iter().find(|v| v.contains("schema.sqlite")).unwrap();

    let mut f = File::create(out_file).unwrap();
    runtime().block_on(sqlite_codegen::run(&mut f, schema_path, &ZENT_MAP))
}
