use super::*;

impl PartialEq<&ZASSET> for &ZCURRENCY {
    fn eq(&self, other: &&ZASSET) -> bool {
        self.uid() == other.currency_uid()
    }
}

impl PartialEq<&ZCURRENCY> for &ZASSET {
    fn eq(&self, other: &&ZCURRENCY) -> bool {
        self.currency_uid() == other.uid()
    }
}

impl PartialEq<&ZASSETGROUP> for &ZASSET {
    fn eq(&self, other: &&ZASSETGROUP) -> bool {
        self.group_uid() == other.uid()
    }
}

impl PartialEq<&ZASSET> for &ZASSETGROUP {
    fn eq(&self, other: &&ZASSET) -> bool {
        self.uid() == other.group_uid()
    }
}
