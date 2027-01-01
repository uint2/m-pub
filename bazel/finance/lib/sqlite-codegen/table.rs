use crate::{Field, sql};

use sqlx::{Pool, Row, Sqlite};

use std::io::Write;

macro_rules! constraint {
    ($code:ident, $type:ty) => {{
        concat!(
            "for<'de> ",
            stringify!($type),
            ": ",
            stringify!($code),
            "<'de, DB> + sqlx::Type<DB>"
        )
    }};
}

const DECODE_CONSTRAINTS: [&str; 10] = [
    constraint!(Decode, String),
    constraint!(Decode, Vec<u8>),
    // constraint!(Decode, Option<u32>),
    constraint!(Decode, u8),
    constraint!(Decode, i32),
    constraint!(Decode, i64),
    constraint!(Decode, u32),
    constraint!(Decode, f64),
    constraint!(Decode, Decimal),
    constraint!(Decode, DoType),
    "for<'de> &'de str: ColumnIndex<<DB as Database>::Row>",
];

const ENCODE_CONSTRAITS: [&str; 14] = [
    constraint!(Encode, String),
    constraint!(Encode, Vec<u8>),
    constraint!(Encode, &'de str),
    constraint!(Encode, Option<&'de str>),
    constraint!(Encode, Option<String>),
    constraint!(Encode, u8),
    constraint!(Encode, Option<u8>),
    constraint!(Encode, i32),
    constraint!(Encode, i64),
    constraint!(Encode, u32),
    constraint!(Encode, Option<u32>),
    constraint!(Encode, f64),
    constraint!(Encode, Decimal),
    constraint!(Encode, DoType),
];

/// Represents one SQL table worth of Rust-code to generate.
#[derive(Clone)]
pub struct Table {
    /// The name if the SQLite table. Will be the same name used for the Rust
    /// struct.
    pub name: &'static str,

    /// The Z_ENT value. Useful for updating the primary key table, Z_PRIMARYKEY.
    entity_number: Option<u8>,

    pool: Pool<Sqlite>,
}

impl Table {
    pub const fn new(
        name: &'static str,
        entity_number: Option<u8>,
        pool: Pool<Sqlite>,
    ) -> Self {
        Self { name, entity_number, pool }
    }

    /// Fetch this table's fields (columns' data) from the Sqlite database.
    pub async fn fetch_fields(&self) -> Vec<Field> {
        let query = format!("PRAGMA table_info({});", self.name);
        let header_rows = sqlx::query(&query).fetch_all(&self.pool).await.unwrap();
        let mut fields = vec![];
        for header_row in &header_rows {
            let field_name: &str = header_row.get("name");
            let field_type: &str = header_row.get("type");
            // Ignore the column/fields that are all NULL.
            if sql::all_null(&self.pool, self.name, field_name).await.unwrap() {
                continue;
            }
            let f = Field::new(self.name, field_name, field_type, &self.pool).await;
            if !self.is_trivial(&f) {
                fields.push(f);
            }
        }
        fields
    }

    /// Skip fields that are known to be okay with being NULL.
    fn is_trivial(&self, field: &Field) -> bool {
        let field = field.name.as_str();
        match self.name {
            "ZINOUTCOME" => match field {
                "ZAID" => true,
                "ZASSET_GROUP" => true,
                "ZASSET_ID" => true,
                "ZCARDDIVIDEMONTH" => true,
                "ZCARDTIMESTAMPSTR" => true,
                "ZCATEGORYID" => true,
                "ZCATEGORY_ID" => true,
                "ZCURRENCYID" => true,
                "ZFEE_ID" => true,
                "ZMARK" => true,
                "ZOPPOSITEAID" => true,
                "ZSYNCCHECK" => true,
                "ZSYNCVERSION" => true,
                "ZTXUIDFEE" => true,
                "ZUTIME" => true,
                _ => false,
            },
            _ => false,
        }
    }

    /// Generate the Rust-side struct definitions of the SQL table.
    pub async fn generate_struct_def<W: Write>(&self, fields: &Vec<Field>, f: &mut W) {
        // Define the struct.
        writeln!(f, "#[allow(unused, non_camel_case_types)]");
        writeln!(f, "#[derive(sqlx::FromRow, sqlx::Type, Debug, Clone, PartialEq)]");
        writeln!(f, "pub struct {} {{", self.name);
        for field in fields {
            field.generate(f);
        }
        writeln!(f, "}}");
        writeln!(f);
    }

    /// Generate the Rust-side impls of the SQL table.
    fn generate_impls_inner<W: Write>(&self, fields: &Vec<Field>, f: &mut W) {
        let field_strs: Vec<_> = fields.iter().map(|v| v.name.as_str()).collect();
        let fields_str = field_strs.join(",");

        if fields.iter().any(|v| v.name == "Z_PK") {
            writeln!(f, "pub const fn pk(&self) -> u32 {{");
            writeln!(f, "    self.Z_PK.unwrap()");
            writeln!(f, "}}");
            writeln!(f);
        }

        if fields.iter().any(|v| v.name == "ZUID") {
            writeln!(f, "pub const fn uid(&self) -> &str {{");
            writeln!(f, "    self.ZUID.as_str()");
            writeln!(f, "}}");
            writeln!(f);
        }

        writeln!(f, "pub const fn tbl() -> &'static str {{");
        writeln!(f, "    \"{}\"", self.name);
        writeln!(f, "}}");
        writeln!(f);

        writeln!(f, "pub const fn num_fields() -> usize {{");
        writeln!(f, "    {}", fields.len());
        writeln!(f, "}}");
        writeln!(f);

        writeln!(f, "/// A comma-separated list of fields of the {} table.", self.name);
        writeln!(f, "pub const fn fields_comma_sep() -> &'static str {{");
        writeln!(f, "    \"{fields_str}\"");
        writeln!(f, "}}");
        writeln!(f);

        writeln!(f, "pub const fn fields() -> [&'static str; {}] {{[", fields.len());
        field_strs.iter().for_each(|field| writeln!(f, "\"{field}\","));
        writeln!(f, "]}}");
        writeln!(f);

        if let Some(ent) = self.entity_number {
            writeln!(f, "pub const fn entity_number() -> u8 {{{}}}", ent);
            writeln!(f);
        }

        // Query for all with the classic `SELECT * FROM <Table>`.
        writeln!(f, "pub fn query_all<'q, DB: Database>()");
        writeln!(f, "-> QueryAs<'q, DB, Self, <DB as Database>::Arguments<'q>>");
        writeln!(f, "where {}", DECODE_CONSTRAINTS.join(","));
        writeln!(f, "{{");
        writeln!(f, "    sqlx::query_as(\"SELECT * FROM {}\")", self.name);
        writeln!(f, "}}");
        writeln!(f);

        // Bind to `Separated`
        writeln!(
            f,
            "pub fn bind<'z, DB, Sep>(&'z self, sep: &mut Separated<'_, 'z, DB, Sep>)"
        );
        writeln!(f, "where");
        writeln!(f, "    DB: Database,");
        writeln!(f, "    Sep: fmt::Display, {}", ENCODE_CONSTRAITS.join(","));
        writeln!(f, "{{");
        fields.iter().for_each(|v| writeln!(f, "sep.push_bind({});", v.bind_value()));
        writeln!(f, "}}");
        writeln!(f);
    }

    /// Generate the Rust-side impls of the SQL table.
    pub fn generate_impls<W: Write>(&self, fields: &Vec<Field>, f: &mut W) {
        writeln!(f, "#[allow(unused)]");
        writeln!(f, "impl {} {{", self.name);
        self.generate_impls_inner(fields, f);
        writeln!(f, "}}");
        writeln!(f);
    }
}

pub fn generate_zprimarykey<W: Write>(tables: &[Table], f: &mut W) {
    writeln!(f, "#[allow(unused)]");
    writeln!(f, "impl Z_PRIMARYKEY {{");
    // <impl>
    writeln!(f, "pub const fn pk_to_tbl(pk: u8) -> &'static str {{");
    writeln!(f, "    match pk {{");
    for t in tables {
        if let Some(ent) = t.entity_number {
            writeln!(f, "{ent} => \"{}\",", t.name);
        }
    }
    writeln!(f, "_ => panic!(\"Invalid Z_PRIMARYKEY primary key.\")");
    writeln!(f, "    }}");
    writeln!(f, "}}");
    writeln!(f);
    writeln!(f, "pub fn tbl_to_pk(tbl: &str) -> Option<u8> {{");
    writeln!(f, "    match tbl {{");
    for t in tables {
        if let Some(ent) = t.entity_number {
            writeln!(f, "\"{}\" => Some({ent}),", t.name);
        }
    }
    writeln!(f, "_ => None,");
    writeln!(f, "    }}");
    writeln!(f, "}}");
    writeln!(f);
    writeln!(f, "pub const fn all() -> [&'static str; {}] {{[", tables.len());
    for t in tables {
        writeln!(f, "\"{}\",", t.name);
    }
    writeln!(f, "]}}");
    writeln!(f);
    // </impl>
    writeln!(f, "}}");
    writeln!(f);
}
