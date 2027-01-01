use chrono::DateTime;
use datatype::{DoType as DT, TransferDirection as TD};
use date::Date;
use mechrows::*;
use mmgr_orm::*;

mod uid {
    pub mod category {
        pub mod transport {
            pub const BUS: &str = "";
            pub const MRT: &str = "";
        }
    }
    pub mod asset {
        pub mod archive {
            pub const EZ_LINK_NUS: &str = "";
        }
    }
}

fn stable_sqlite() -> String {
    let sqlite_files = std::env::var("SQLITE_FILES").unwrap();
    println!("Bazel-loaded sqlite files: {}", sqlite_files);
    let file = sqlite_files.split(' ').find(|v| v.contains("stable")).unwrap();
    file.to_string()
}

/// Ensures that all SQL table names are present in the const that is
/// `Z_PRIMARYKEY::all()`;
#[tokio::test]
async fn money_mgr_tables_all_registered() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let sqlite_tables = sqlx::query_as::<_, (String,)>(
        "SELECT NAME FROM sqlite_master WHERE TYPE='table' ORDER BY NAME;",
    )
    .fetch_all(&pool)
    .await
    .map(|v| v.into_iter().map(|v| v.0).collect::<Vec<_>>())
    .unwrap();
    assert_eq!(sqlite_tables, Z_PRIMARYKEY::all());
}

/// Ensures that the primary keys of the ZINOUTCOME table are sorted.
#[tokio::test]
async fn zinoutcome_sorted_by_primary_key() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let query = "SELECT * FROM ZINOUTCOME ORDER BY Z_PK;";
    let transactions =
        sqlx::query_as::<_, ZINOUTCOME>(query).fetch_all(&pool).await.unwrap();
    for (pk, t) in transactions.iter().enumerate().map(|(pk, t)| (pk + 1, t)) {
        assert_eq!(
            t.pk(),
            pk as u32,
            "The ZINOUTCOME is not sorted by primary key. Run maintenance first."
        );
    }
}

/// Ensure that all the ZTXDATESTR is of the YYYY-MM-DD format. We do this by
/// parsing it with RFC
#[tokio::test]
async fn ztxdatestr_format() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let transactions = query_all!(ZINOUTCOME, &pool);
    for t in transactions {
        let t = format!("{}T00:00:00-00:00", t.tx_date_str());
        assert!(DateTime::parse_from_rfc3339(&t).is_ok());
    }
}

/// Check that our ZDATE converter is valid. Check that ZDATE -> YYYY-MM-DD
/// conversions agree with the ZTXDATESTR column.
#[tokio::test]
#[ignore = "Timezone issues for transactions done overseas"]
async fn zdate_to_ztxdatestr() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let transactions = query_all!(ZINOUTCOME, &pool);
    for t in transactions {
        assert_eq!(
            t.tx_date_str(),
            Date::from_money_manager_zdate(t.zdate()).to_yyyy_mm_dd(),
            "Assert failed for: {t:?}"
        );
    }
}

/// Check that our YYYY-MM-DD converter is valid. Check that ZTXDATESTR -> ZDATE
/// conversion agrees with the existing ZDATE column.
#[tokio::test]
#[ignore = "Timezone issues for transactions done overseas"]
async fn ztxdatestr_to_zdate() {
    // 16 hours tolerance. Under one day is fine. We use the inverse test to
    // ensure full correctness.
    // TODO: Make sure these tolerances go back to normal. Probably need to fix
    // timezones.
    let tolerance = 60. * 60. * 25.;

    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let transactions = query_all!(ZINOUTCOME, &pool);
    for t in transactions {
        let date = Date::parse_yyyy_mm_dd(&t.tx_date_str());
        assert_eq!(date.to_yyyy_mm_dd(), t.tx_date_str());
        // println!("-> {} / {}", date, t.tx_date_str());
        assert_eq_f64!(t.zdate(), date.to_money_manager_zdate(), tolerance, "Off");
    }
}

/// Check that there are an even number of transfer.
#[tokio::test]
async fn transfer_counts_even() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let transactions = query_all!(ZINOUTCOME, &pool);

    let mut forwards = 0;
    let mut backwards = 0;
    for t in &transactions {
        match t.do_type() {
            DT::Transfer(TD::Forward) => forwards += 1,
            DT::Transfer(TD::Backward) => backwards += 1,
            _ => continue,
        }
    }
    assert_eq!(forwards, backwards, "Transfers are not balanced.");
}

/// Check that every transfer has an opposite pair.
#[tokio::test]
async fn transfer_pair() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let transactions = query_all!(ZINOUTCOME, &pool);

    let n = transactions.len();
    let mut forwards = Vec::with_capacity(n / 2);
    let mut backwards = Vec::with_capacity(n / 2);

    for t in transactions {
        let DT::Transfer(direction) = t.do_type() else { continue };
        assert!(t.tx_uid_trans().is_some(), "Transfer has no ZTXUIDTRANS: {t:?}");
        match direction {
            TD::Forward => forwards.push(t),
            TD::Backward => backwards.push(t),
        }
    }

    for f in &forwards {
        let tx_uid = f.tx_uid_trans().unwrap();
        let pair = backwards.iter().find(|b| b.tx_uid_trans() == Some(tx_uid));
        let Some(b) = pair else {
            let f = f.pretty(&pool).await;
            panic!("Forward transfer has no backward transfer pair: {f}",);
        };
        assert_eq!(f.amount(), b.amount());
        assert_eq!(f.amount_sub(), b.amount_sub());
    }
    for b in &backwards {
        let tx_uid = b.tx_uid_trans().unwrap();
        let pair = forwards.iter().find(|f| f.tx_uid_trans() == Some(tx_uid));
        let Some(f) = pair else {
            let b = b.pretty(&pool).await;
            panic!("Backward transfer has no forward transfer pair: {b}");
        };
        assert_eq!(f.amount(), b.amount());
        assert_eq!(f.amount_sub(), b.amount_sub());
    }
}

#[tokio::test]
async fn bus_entries_has_arrow() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    for t in query_all!(ZINOUTCOME, &pool) {
        let DT::Expenditure = t.do_type() else { continue };
        let Some(uid::category::transport::BUS) = t.category_uid() else { continue };
        // Don't check archived assets.
        match t.asset_uid() {
            uid::asset::archive::EZ_LINK_NUS => continue,
            _ => {}
        }
        if t.date().to_yyyy_mm_dd() == "2026-11-08"
            && t.content() == "Intercept bus to retrieve lost phone"
        {
            continue;
        }
        assert!(
            t.content().contains('→'),
            "Bus entry should have an arrow:\n{}",
            t.pretty(&pool).await
        );
    }
}

#[tokio::test]
async fn mrt_entries_has_arrow() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    for t in query_all!(ZINOUTCOME, &pool) {
        let DT::Expenditure = t.do_type() else { continue };
        let Some(uid::category::transport::MRT) = t.category_uid() else { continue };
        // Only check transactions below $10. Anything above might be a card top-up.
        if t.amount_account().as_f64() >= 10. {
            continue;
        }
        assert!(
            t.content().contains('→'),
            "MRT entry should have an arrow:\n{}",
            t.pretty(&pool).await
        );
    }
}
