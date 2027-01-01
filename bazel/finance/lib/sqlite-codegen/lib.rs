#[macro_use]
mod macros;

mod field;
mod sql;
mod table;

pub use field::Field;
pub use table::{Table, generate_zprimarykey};

use sqlx::sqlite::SqlitePoolOptions;

use std::io::Write;
use std::path::Path;

pub async fn run<W: Write, P>(
    f: &mut W,
    sqlite_db_path: P,
    entity_map: &[(&'static str, Option<u8>)],
) where
    P: AsRef<Path>,
{
    let sqlite_db_path = sqlite_db_path.as_ref();
    let sqlite_db_path = sqlite_db_path.to_str().unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(sqlite_db_path)
        .await
        .unwrap();

    // Get the data types of each table.
    let mut all_tables = vec![];
    for (table, entity_number) in entity_map {
        let table = Table::new(*table, *entity_number, pool.clone());
        let fields = table.fetch_fields().await;
        if !fields.is_empty() {
            table.generate_struct_def(&fields, f).await;
            table.generate_impls(&fields, f);
        }
        all_tables.push(table);
    }
    all_tables.sort_by_key(|v| v.name);
    generate_zprimarykey(&all_tables, f);
}
