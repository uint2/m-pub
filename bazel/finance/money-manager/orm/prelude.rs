pub(crate) use futures::future;
pub(crate) use sqlx::query::QueryAs;
pub(crate) use sqlx::query_builder::Separated;
pub(crate) use sqlx::{
    ColumnIndex, Database, Decode, Encode, Pool, QueryBuilder, Sqlite,
};

pub(crate) use datatype::{DoType as DT, TransferDirection as TD, *};
pub(crate) use date::Date;
pub(crate) use decimal::Decimal;
pub(crate) use mechrows::sqlx_query;
pub(crate) use mechrows::traits::*;

pub(crate) use crate::get_by_uid::GetByUid;
pub(crate) use crate::*;

pub(crate) use core::fmt;
pub(crate) use std::collections::HashMap;

pub(crate) fn new_uuid() -> String {
    uuid::Uuid::new_v4().to_string().to_uppercase()
}
