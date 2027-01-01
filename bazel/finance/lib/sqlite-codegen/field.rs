use crate::sql;

use sqlx::sqlite::SqliteRow;
use sqlx::{Pool, Row, Sqlite};

use std::io::Write;

pub const ZAMOUNT: &str = "\
/// This amount can be manually edited, even in the iOS app.
/// There is a default value but it can be overridden by the user.
/// The currency of this value is always the user's main currency.";

pub const ZAMOUNTACCOUNT: &str = "\
/// Use this when calculating the total value of the account.
/// Currency matches that of the **account**.";

pub const ZAMOUNTSUB: &str = "\
/// Currency matches that of the **transaction**. May be different
/// from the currency of the **account**.";

/// One field in a SQL table. A column, if you will.
pub struct Field {
    pub parent_table: &'static str,

    /// The name of the field. Will be the struct's attribute in Rust.
    pub name: String,
    /// The type of this field in SQL. "INTEGER", "TEXT", "VARCHAR", ...
    pub sql_type: String,

    pub is_optional: bool,

    /// The type in Rust. To get the full rust type, we need to know if it's
    /// wrapped in an `Option` by seeing `self.contains_null`.
    pub rust_type: &'static str,

    /// The Rust-side documentation.
    docs: Option<&'static str>,

    /// The Rust-side visibility.
    visibility: Option<&'static str>,
}

impl Field {
    pub async fn new(
        parent_table: &'static str,
        name: &str,
        sql_type: &str,
        pool: &Pool<Sqlite>,
    ) -> Self {
        let contains_null = sql::contains_null(pool, parent_table, name).await.unwrap();

        // Check that INTEGERS that are not in the ZISDEL column are all not NULL.
        if sql_type == "INTEGER" && name != "ZISDEL" {
            assert!(!contains_null, "{}.{} contains NULL.", parent_table, name);
        }

        let mut f = Self {
            parent_table,
            name: name.to_string(),
            sql_type: sql_type.to_string(),
            is_optional: contains_null,
            rust_type: "",
            visibility: None,
            docs: None,
        };

        macro_rules! set {
            ($(($attr:ident, $val:expr)),*) => {{
                $(f.$attr = $val;)*
            }};
        }

        match (name, sql_type) {
            ("Z_PK", _) => set!((rust_type, "u32"), (is_optional, true)),
            ("ZUID", _) => set!((rust_type, "String"), (is_optional, false)),
            ("ZDO_TYPE", _) => set!((rust_type, "DoType"), (is_optional, false)),
            ("ZISDEL", _) => set!((rust_type, "u8"), (is_optional, true)),
            ("ZORDER", _) => set!((rust_type, "u32"), (is_optional, false)),
            ("ZAMOUNT", _) => {
                set!((rust_type, "Decimal"), (docs, Some(ZAMOUNT.trim())))
            }
            ("ZAMOUNTACCOUNT", _) => {
                set!((rust_type, "Decimal"), (docs, Some(ZAMOUNTACCOUNT.trim())))
            }
            ("ZAMOUNTSUB", _) => {
                set!((rust_type, "Decimal"), (docs, Some(ZAMOUNTSUB.trim())))
            }
            (_, "INTEGER") => {
                let q = format!("SELECT {} FROM {};", name, parent_table);
                let data = sqlx::query(&q).fetch_all(pool).await.unwrap();
                f.rust_type = f.int_type(data);
            }
            (_, "TEXT") => set!((rust_type, "String")),
            (_, "VARCHAR") => set!((rust_type, "String")),
            (_, "VARCHAR(255)") => set!((rust_type, "String")),
            (_, "BLOB") => set!((rust_type, "Vec<u8>")),
            (_, "TIMESTAMP") => set!((rust_type, "f64")),
            (_, "FLOAT") => set!((rust_type, "f64")),
            _ => panic!(
                "Unhandled SQLite3 column: [{}.{} # {}]",
                parent_table, name, sql_type
            ),
        }

        f
    }

    /// Obtain the INTEGER type in Rust, given some sample data.
    fn int_type(&self, data: Vec<SqliteRow>) -> &'static str {
        macro_rules! generate_int {
            ($type:ty) => {
                // Try to use the $type to parse this data, and if it's okay,
                // send it.
                let type_can_parse = data
                    .iter()
                    .map(|v| v.try_get::<$type, _>(self.name.as_str()))
                    .all(|v| v.is_ok());
                if type_can_parse {
                    return stringify!($type);
                }
            };
        }
        generate_int!(u8); // Because we're always hopeful for byte types.
        generate_int!(i32); // Balance between flexibility and space.
        generate_int!(i64); // Maximum flexibility.
        panic!("SQL INTEGER types have got to be parseable by i64 already");
    }

    /// The value to use in `.bind()` calls in `sqlx`.
    pub fn bind_value(&self) -> String {
        match (self.rust_type, self.is_optional) {
            ("String", false) => format!("self.{}.as_str()", self.name),
            ("String", true) => {
                format!("self.{}.as_ref().map(|v| v.as_str())", self.name)
            }
            ("Vec<u8>", _) => format!("self.{}.clone()", self.name),
            _ => format!("self.{}", self.name),
        }
    }

    /// Generate the rust code about this one field in a SQL table.
    pub fn generate<W: Write>(&self, f: &mut W) {
        let Self { name, is_optional, rust_type, docs, visibility, .. } = self;
        if let Some(docs) = docs {
            docs.lines().for_each(|v| writeln!(f, "    {v}"));
        }
        write!(f, "    ");
        if let Some(visibility) = visibility {
            write!(f, "{visibility} ");
        }
        write!(f, "{name}: ");
        match is_optional {
            true => write!(f, "Option<{}>", rust_type),
            false => write!(f, "{}", rust_type),
        }
        writeln!(f, ",");
    }
}
