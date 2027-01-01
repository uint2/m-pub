use super::Decimal;

/// sqlx.
mod decimal_sqlx {
    use super::Decimal;

    use sqlx::encode::IsNull;
    use sqlx::{Database, Decode, Encode, Sqlite};

    impl<'r> Decode<'r, Sqlite> for Decimal {
        fn decode(
            value: <Sqlite as Database>::ValueRef<'r>,
        ) -> Result<Self, sqlx::error::BoxDynError> {
            let value = <&str as Decode<Sqlite>>::decode(value)?;
            if value == "" {
                return Ok(Self::zero());
            }
            Ok(Self::from_str(value))
        }
    }

    impl<'r> Encode<'r, Sqlite> for Decimal
    where
        String: sqlx::Encode<'r, Sqlite>,
    {
        fn encode(
            self,
            buf: &mut <Sqlite as Database>::ArgumentBuffer<'r>,
        ) -> Result<IsNull, sqlx::error::BoxDynError>
        where
            Self: Sized,
        {
            let _ = self.to_string().encode_by_ref(buf)?;
            Ok(IsNull::No)
        }

        fn encode_by_ref(
            &self,
            buf: &mut <Sqlite as Database>::ArgumentBuffer<'r>,
        ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
            let _ = self.to_string().encode_by_ref(buf)?;
            Ok(IsNull::No)
        }
    }

    impl sqlx::Type<Sqlite> for Decimal {
        fn type_info() -> <Sqlite as Database>::TypeInfo {
            <f64 as sqlx::Type<Sqlite>>::type_info()
        }
    }
}

/// serde.
mod decimal_serde {
    use super::Decimal;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    impl Serialize for Decimal {
        fn serialize<S: Serializer>(&self, se: S) -> Result<S::Ok, S::Error> {
            se.serialize_str(self.to_string().as_str())
        }
    }

    impl<'de> Deserialize<'de> for Decimal {
        fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
            let value = String::deserialize(de)?;
            Ok(Self::from_str(&value))
        }
    }
}
