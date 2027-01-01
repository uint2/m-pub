use crate::{Checker, DoType as DT, TransferDirection as TD};

use decimal::Decimal;
use mechrows::traits::Asciify;

use sqlx::{Pool, Sqlite};

use core::fmt;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AssetTotal {
    pub asset_name: String,
    pub asset_uid: String,
    pub amount: Decimal,
    pub currency_symbol: String,
    pub asset_group_uid: String,
}

impl PartialEq for AssetTotal {
    fn eq(&self, other: &Self) -> bool {
        self.asset_name == other.asset_name
            && self.asset_uid == other.asset_uid
            && self.asset_group_uid == other.asset_group_uid
            && self.currency_symbol == other.currency_symbol
            && self.amount == other.amount
    }
}

impl AssetTotal {
    /// Combines a bunch of mini "asset totals" into just one per asset.
    pub fn combine(mut vec: Vec<Self>) -> Vec<Self> {
        vec.sort_by(|a, b| a.asset_uid.cmp(&b.asset_uid));
        let Some(t) = vec.pop() else { return vec![] };
        let mut buf = vec![t];

        while let Some(t) = vec.pop() {
            let u = buf.last_mut().unwrap();
            if u.asset_uid == t.asset_uid {
                u.amount += t.amount;
            } else {
                buf.push(t);
            }
        }

        buf
    }

    /// Display a list of asset totals nicely.
    pub fn display(totals: &Vec<Self>) {
        let Some(max_amount) = totals.iter().map(|v| v.amount).max() else { return };
        let w_amt = max_amount.to_string().len() + 1;
        let w_name = totals.iter().map(|v| v.asset_name.len()).max().unwrap();

        let n = totals.len();
        for i in 0..n {
            let asset = &totals[i];
            // let prev = i.checked_sub(1).and_then(|i| totals.get(i));
            let next = i.checked_add(1).and_then(|i| totals.get(i));
            if next.map_or(true, |v| v.asset_group_uid != asset.asset_group_uid) {
                print!("╰ ");
            } else {
                print!("│ ");
            }

            println!(
                "\x1b[37m{uid}\x1b[m {asset: <w_name$} \x1b[37m|\x1b[m {amount: >w_amt$} {currency}",
                uid = asset.asset_uid,
                amount = format!("{}", asset.amount),
                asset = asset.asset_name,
                currency = asset.currency_symbol
            );
        }
    }

    /// Check the list of totals against the saved state.
    pub fn verify(totals: &Vec<Self>, allow_mismatch: &[&str]) {
        let checker = Checker::read_json();

        let mut diffs = vec![];
        for correct in checker.assets {
            let asset = totals.iter().find(|v| v.asset_uid == correct.uid);
            let Some(asset) = asset else { continue };
            if asset.amount == correct.amount {
                continue;
            }
            let banner = format!(
                "\x1b[31mMismatch at [ \x1b[33m{}\x1b[31m ].\x1b[m",
                asset.asset_name
            );
            let line = format!(
                "{banner: <70} | \x1b[32m{: >10}\x1b[m | \x1b[31m{: >10}\x1b[m",
                correct.amount, asset.amount
            );
            if allow_mismatch.contains(&correct.uid.as_str()) {
                println!("WARN: {} mismatched, but allowed", correct.name);
                continue;
            }
            diffs.push(line)
        }

        if diffs.is_empty() {
            return;
        }
        println!("{}Expected |   Received ", " ".repeat(57));
        diffs.into_iter().for_each(|v| println!("{v}"));
    }
}

/// For pretty-printing a ZINOUTCOME.
#[derive(sqlx::FromRow)]
pub struct Transaction {
    pub pk: u32,
    pub uid: String,
    pub date: String,
    pub do_type: DT,
    pub amount: Decimal,
    pub amount_account: Decimal,
    pub amount_sub: Decimal,
    pub asset: String,
    pub to_asset: String,
    pub category: String,
    pub pcategory: String,
    pub currency: String,
    pub summary: String,
    pub details: String,
}
const TRANSACTION_QUERY: &str = r#"
    SELECT
        T.Z_PK as pk,
        T.ZUID as uid,
        T.ZTXDATESTR as date,
        T.ZDO_TYPE as do_type,
        T.ZAMOUNT AS amount,
        T.ZAMOUNTACCOUNT AS amount_account,
        T.ZAMOUNTSUB AS amount_sub,
        T.ZCONTENT AS summary,
        T.ZMEMO AS details,
        A.ZNICNAME AS asset,
        A2.ZNICNAME AS to_asset,
        CT.ZNAME AS category,
        CP.ZNAME AS pcategory,
        CR.ZSYMBOL AS currency
    FROM ZINOUTCOME AS T
    LEFT JOIN ZASSET AS A ON T.ZASSETUID = A.ZUID
    LEFT JOIN ZASSET AS A2 ON T.ZTOASSETUID = A2.ZUID
    LEFT JOIN ZCATEGORY AS CT ON T.ZCATEGORYUID = CT.ZUID
    LEFT JOIN ZCATEGORY AS CP ON CT.ZPUID = CP.ZUID
    LEFT JOIN ZCURRENCY AS CR ON T.ZCURRENCYUID = CR.ZUID
    ORDER BY ZDATE
;"#;

impl Transaction {
    /// Obtains all transactions in a pretty-print-ready form.
    pub async fn get_all(pool: &Pool<Sqlite>) -> Vec<Self> {
        sqlx::query_as(TRANSACTION_QUERY).fetch_all(pool).await.unwrap()
    }

    fn pretty_asset(&self) -> String {
        match self.do_type {
            DT::Transfer(TD::Forward) => {
                format!("\x1b[32m{}\x1b[m->\x1b[31m{}\x1b[m", self.asset, self.to_asset)
            }
            DT::Transfer(TD::Backward) => {
                format!("\x1b[32m{}\x1b[m<-\x1b[31m{}\x1b[m", self.asset, self.to_asset)
            }
            _ => format!("\x1b[32m{}\x1b[m", self.asset),
        }
    }

    fn pretty_category(&self) -> String {
        let category = self.category.ascii_only();
        let pcategory = self.pcategory.ascii_only();
        match pcategory.is_empty() {
            true => category,
            false => format!("{}/{}", pcategory, category),
        }
    }
}

impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{icon}({date}, #{pk}, {category}, {asset}, \x1b[37m{currency}\x1b[m, A: {a0}, AA: {a1}, AS: {a2}, {summary}, \x1b[37m{details:?}\x1b[m)",
            icon = self.do_type.colored_icon(),
            date = self.date,
            pk = self.pk,
            category = self.pretty_category(),
            asset = self.pretty_asset(),
            currency = self.currency,
            a0 = self.amount,
            a1 = self.amount_account,
            a2 = self.amount_sub,
            summary = self.summary,
            details = self.details,
        )
    }
}

#[derive(Debug, sqlx::FromRow)]
#[allow(unused)]
pub struct SqlIndex {
    pub name: String,
    #[sqlx(rename = "tbl_name")]
    pub table_name: String,
    pub sql: String,
}
