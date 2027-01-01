use mmgr_orm::*;

use mechrows::traits::*;
use std::collections::HashSet;

fn stable_sqlite() -> String {
    let sqlite_files = std::env::var("SQLITE_FILES").unwrap();
    println!("Bazel-loaded sqlite files: {}", sqlite_files);
    let file = sqlite_files.split(' ').find(|v| v.contains("stable")).unwrap();
    file.to_string()
}

/// Assert that within each parent category, the category names are all unique.
#[tokio::test]
async fn unique_category_names() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let categories = ZCATEGORY::query_all().fetch_all(&pool).await.unwrap();
    let mut set = HashSet::new();
    for c in &categories {
        assert!(
            set.insert((c.puid(), c.name())),
            "Non-unique category name: {}",
            c.name()
        );
    }
}

/// Assert that within each parent category, the category names are all unique
/// even after stripping away the emojis.
#[tokio::test]
async fn unique_stripped_category_names() {
    let pool = mmgr_sqlite::read(&stable_sqlite()).await;
    let categories = ZCATEGORY::query_all().fetch_all(&pool).await.unwrap();
    let mut set = HashSet::new();
    for c in &categories {
        assert!(
            set.insert((c.puid(), c.name().ascii_only())),
            "Non-unique category name: {}",
            c.name().ascii_only()
        );
    }
}
