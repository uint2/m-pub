use crate::AssetTotal;

use decimal::Decimal;

use std::fs::File;

/// A JSON-serializeable asset meant to live in `state.json`. This has to be
/// different from ZASSET, since we need to deserialize `state.json`.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub uid: String,
    pub amount: Decimal,
}

impl From<AssetTotal> for Asset {
    fn from(v: AssetTotal) -> Self {
        Self { name: v.asset_name, uid: v.asset_uid, amount: v.amount }
    }
}

/// The data that needs to be kept constant while we're making edits to code.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct Checker {
    pub assets: Vec<Asset>,
}

const CHECKER_JSON_PATH: &str = "state.json";

impl Checker {
    pub fn new() -> Self {
        Self { assets: vec![] }
    }

    pub fn from_asset_totals(totals: &[AssetTotal]) -> Self {
        let mut x = Self::new();
        for t in totals {
            x.assets.push(Asset::from(t.clone()));
        }
        x
    }

    pub fn sort_assets(&mut self) {
        self.assets.sort_by(|a, b| a.uid.cmp(&b.uid));
    }

    pub fn write_to_json(&self) {
        let f = File::create(CHECKER_JSON_PATH).unwrap();
        serde_json::to_writer_pretty(f, self).unwrap();
    }

    pub fn read_json() -> Self {
        let f = File::open(CHECKER_JSON_PATH).unwrap();
        let mut checker: Self = serde_json::from_reader(f).unwrap();
        checker.sort_assets();
        checker
    }
}
