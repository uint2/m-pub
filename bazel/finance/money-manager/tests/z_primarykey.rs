use mmgr_orm::*;

fn stable_sqlite() -> String {
    let sqlite_files = std::env::var("SQLITE_FILES").unwrap();
    println!("Bazel-loaded sqlite files: {}", sqlite_files);
    let file = sqlite_files.split(' ').find(|v| v.contains("stable")).unwrap();
    file.to_string()
}

#[tokio::test]
async fn max_primary_keys_correct() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let tables: Vec<_> = Z_PRIMARYKEY::all()
        .iter()
        .filter_map(|t| Some((Z_PRIMARYKEY::tbl_to_pk(t)?, *t)))
        .collect();
    assert!(!tables.is_empty(), "There should be some tables to test");
    println!("Checking these tables on Z_PRIMARYKEY: {:?}", tables);
    for (ent, tbl) in tables {
        // Get the current maximum primary key.
        let query = format!("SELECT MAX(Z_PK) FROM {};", tbl);
        let (expected,) =
            sqlx::query_as::<_, (u32,)>(&query).fetch_one(&pool).await.unwrap();

        // See if that is up-to-date on the Z_PRIMARYKEY table.
        let (received,) =
            sqlx::query_as::<_, (u32,)>("SELECT Z_MAX FROM Z_PRIMARYKEY WHERE Z_ENT=?;")
                .bind(ent)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(expected, received, "Maximum primary key not up-to-date on {tbl}");
    }
}
