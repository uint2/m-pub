use crate::prelude::*;

use sqlx::{Pool, Sqlite};

impl ZCATEGORY {
    /// Obtains the pretty name of a category, including its parent. If it has a
    /// parent, this returns "<parent-name>/<name>", and if there is no parent,
    /// this just returns "<name>".
    pub async fn pretty(&self, pool: &Pool<Sqlite>) -> String {
        let Some(parent_uid) = self.puid() else { return self.name().to_string() };
        let parent_category = Self::get_by_uid(pool, parent_uid).await.unwrap();
        format!("{}/{}", parent_category.name(), self.name())
    }

    /// Obtains the exact same string as `self.pretty()`, but only keeping the
    /// ascii characters.
    pub async fn pretty_ascii_only(&self, pool: &Pool<Sqlite>) -> String {
        let name = self.name().ascii_only();
        let Some(parent_uid) = self.puid() else { return name };
        let parent_category = Self::get_by_uid(pool, parent_uid).await.unwrap();
        format!("{}/{}", parent_category.name().ascii_only(), name)
    }
}
