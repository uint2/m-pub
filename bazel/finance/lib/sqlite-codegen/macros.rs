#[macro_export]
macro_rules! writeln {
    ($dst:expr $(,)?) => {
        std::write!($dst, "\n").unwrap()
    };
    ($dst:expr, $($arg:tt)*) => {
        std::writeln!($dst, $($arg)*).unwrap()
    };
}

#[macro_export]
macro_rules! write {
    ($dst:expr $(,)?) => {
        std::write!($dst).unwrap()
    };
    ($dst:expr, $($arg:tt)*) => {
        std::write!($dst, $($arg)*).unwrap()
    };
}
