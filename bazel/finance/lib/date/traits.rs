use super::Date;

use core::cmp::Ordering;

pub trait Dated {
    fn date(&self) -> Date {
        self.get_date().unwrap()
    }

    fn get_date(&self) -> Option<Date>;
}

#[allow(unused)]
pub trait DatedCollection<T: Dated> {
    fn sort_by_date(&mut self);

    /// Only keep the entries that occur before a date, or have no known date
    /// yet.
    fn retain_before(&mut self, date: Date);

    /// Only keep the entries that occur within a date range.
    fn retain_in(&mut self, begin: Date, end: Date);
}

impl<T: Dated> DatedCollection<T> for Vec<T> {
    fn sort_by_date(&mut self) {
        self.sort_by(|a, b| match (a.get_date(), b.get_date()) {
            (Some(a), Some(b)) => a.cmp(&b),
            (_, Some(_)) => Ordering::Greater,
            (Some(_), _) => Ordering::Less,
            _ => Ordering::Equal,
        })
    }

    fn retain_before(&mut self, date: Date) {
        self.retain(|v| {
            // Keep the entries with no date.
            let Some(v) = v.get_date() else { return true };
            v <= date
        });
    }

    fn retain_in(&mut self, begin: Date, end: Date) {
        self.retain(|v| {
            // Keep the entries with no date.
            let Some(v) = v.get_date() else { return true };
            begin <= v && v <= end
        });
    }
}
