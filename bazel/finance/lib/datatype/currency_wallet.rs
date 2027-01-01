use crate::Currency;

pub struct CurrencyWallet<T> {
    data: Vec<T>,
    currencies: Vec<Currency>,
}

impl<T> CurrencyWallet<T> {
    pub fn into_inner(self) -> Vec<T> {
        self.data
    }

    pub fn new() -> Self {
        Self { data: vec![], currencies: vec![] }
    }

    pub fn get(&self, currency: Currency) -> Option<&T> {
        let mut j = 0;
        while j < self.data.len() {
            if self.currencies[j] == currency {
                return Some(&self.data[j]);
            }
            j += 1;
        }
        None
    }

    pub fn get_mut(&mut self, currency: Currency) -> Option<&mut T> {
        let mut j = 0;
        while j < self.data.len() {
            if self.currencies[j] == currency {
                return Some(&mut self.data[j]);
            }
            j += 1;
        }
        None
    }

    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.data.last_mut()
    }
}

impl<T: Default> CurrencyWallet<T> {
    /// Creates a new currency entry if one doesn't exist, and returns a mutable
    /// reference to that.
    pub fn create_if_not_exists(&mut self, currency: Currency) -> &mut T {
        let mut j = 0;
        while j < self.data.len() {
            if self.currencies[j] == currency {
                return &mut self.data[j];
            }
            j += 1;
        }
        self.currencies.push(currency);
        self.data.push_mut(T::default())
    }
}
