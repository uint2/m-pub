pub mod traits;

#[macro_export]
macro_rules! query_all {
    ($struct:ident, $pool:expr) => {{ $struct::query_all().fetch_all($pool).await.unwrap() }};
}

#[macro_export]
macro_rules! sqlx_query {
    ($($arg:tt)*) => {
        sqlx::query(&format!($($arg)*))
    }
}

#[macro_export]
macro_rules! sqlx_query_as {
    ($($arg:tt)*) => {
        sqlx::query_as(&format!($($arg)*))
    }
}

#[macro_export]
macro_rules! assert_eq_f64 {
    ($a:expr, $b:expr, $tol:expr, $($arg:tt)*) => {
        if f64::abs($a - $b) > $tol {
            panic!(
                "  left: {}\n right: {}\n  diff: {}\n   tol: {}\n{}",
                $a,
                $b,
                f64::abs($a - $b),
                $tol,
                format!($($arg)*)
            );
        }
    };
}

#[macro_export]
macro_rules! assert_eq_f32 {
    ($a:expr, $b:expr, $tol:expr, $($arg:tt)*) => {
        if f32::abs($a - $b) > $tol {
            panic!(
                "  left: {}\n right: {}\n  diff: {}\n   tol: {}\n{}",
                $a,
                $b,
                f32::abs($a - $b),
                $tol,
                format!($($arg)*)
            );
        }
    };
}

/// A quick and dirty way to convert `&str` to enums.
#[macro_export]
macro_rules! str_enum {
    ($(#[$smashed:meta])* $struct:ident; $($enum:ident),*$(,)?) => {
        str_enum!(
        $(#[$smashed])*
        $struct;
        $(
            ($enum, stringify!($enum))

            ),*

            )
    };
    ($(#[$smashed:meta])* $struct:ident; $(($enum:ident, $str:expr)),*$(,)?) => {
        $(#[$smashed])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $struct {
            $(
                #[doc = $str]
                $enum,
                )*
        }

        impl $struct {
            #[allow(unused)]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$enum => $str,)*
                }
            }

            #[allow(unused)]
            pub const fn all() -> [Self; $(  (1, $struct::$enum).0 + )* 0] {
                [ $($struct::$enum,)* ]
            }

            #[allow(unused)]
            pub const fn all_str() -> [&'static str; $(  (1, $struct::$enum).0 + )* 0] {
                [ $($str,)* ]
            }
        }

        impl TryFrom<&str> for $struct {
            type Error = ();
            fn try_from(value: &str) -> Result<Self, ()> {
                match value {
                    $($str => Ok(Self::$enum),)*
                    _ => Err(()),
                }
            }
        }
    };
}

/// A convenience struct to remove a key from a HashMap<&str, _>, and panic if
/// that key is not found in the table.
#[macro_export]
macro_rules! take {
    ($tbl:expr, $key:expr) => {
        $tbl.remove($key).expect(concat!("Key not found: \"", $key, "\""))
    };
}
