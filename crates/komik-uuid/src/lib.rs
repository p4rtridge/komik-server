use diesel::{deserialize::FromSqlRow, expression::AsExpression};
use eyre::{Report, Result, WrapErr};
use std::{
    fmt::{self, Debug},
    ops::{Deref, DerefMut},
    str::{self, FromStr},
};
use uuid_simd::{AsciiCase, Out, UuidExt};

#[derive(AsExpression, FromSqlRow)]
#[diesel(sql_type = diesel::sql_types::Uuid)]
#[derive(Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Uuid(pub uuid::Uuid);

impl Uuid {
    #[inline]
    fn as_ascii_bytes(&self) -> [u8; 36] {
        let mut dst = [0; 36];
        let _ = uuid_simd::format_hyphenated(
            self.0.as_bytes(),
            Out::from_mut(&mut dst),
            AsciiCase::Lower,
        );

        dst
    }

    /// # Errors
    /// This function returns `Err` if the slice is not 16 bytes long
    /// or contains invalid data.
    pub fn from_slice(bytes: &[u8]) -> Result<Self> {
        uuid::Uuid::from_slice(bytes)
            .map(Self)
            .wrap_err("Failed to parse UUID from slice")
    }

    #[must_use]
    pub const fn max() -> Self {
        Self(uuid::Uuid::max())
    }

    #[must_use]
    pub const fn nil() -> Self {
        Self(uuid::Uuid::nil())
    }
}

impl Uuid {
    #[must_use]
    pub fn new_v4() -> Self {
        Self(uuid::Uuid::new_v4())
    }

    #[must_use]
    pub fn new_v7(ts: uuid::Timestamp) -> Self {
        Self(uuid::Uuid::new_v7(ts))
    }

    #[must_use]
    pub fn now_v7() -> Self {
        Self(uuid::Uuid::now_v7())
    }
}

impl AsRef<uuid::Uuid> for Uuid {
    fn as_ref(&self) -> &uuid::Uuid {
        &self.0
    }
}

impl Debug for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl Deref for Uuid {
    type Target = uuid::Uuid;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Uuid {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl fmt::Display for Uuid {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = self.as_ascii_bytes();
        let display = unsafe { str::from_utf8_unchecked(&bytes) };

        write!(f, "{display}")
    }
}

impl From<uuid::Uuid> for Uuid {
    fn from(value: uuid::Uuid) -> Self {
        Self(value)
    }
}

impl From<Uuid> for uuid::Uuid {
    fn from(value: Uuid) -> Self {
        value.0
    }
}

impl FromStr for Uuid {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(uuid::Uuid::parse(s)?))
    }
}

mod diesel_impl {
    use crate::Uuid;
    use diesel::{backend::Backend, deserialize::FromSql, pg::Pg, serialize::ToSql, sql_types};

    impl FromSql<sql_types::Uuid, Pg> for Uuid {
        fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> diesel::deserialize::Result<Self> {
            <uuid::Uuid as FromSql<sql_types::Uuid, Pg>>::from_sql(bytes).map(Self)
        }
    }

    impl ToSql<sql_types::Uuid, Pg> for Uuid {
        fn to_sql<'b>(
            &'b self,
            out: &mut diesel::serialize::Output<'b, '_, Pg>,
        ) -> diesel::serialize::Result {
            <uuid::Uuid as ToSql<sql_types::Uuid, Pg>>::to_sql(self, out)
        }
    }
}

mod serde_impl {
    use crate::Uuid;
    use serde::{
        de::{self, Error as _}, Deserialize,
        Serialize,
    };
    use std::{fmt, str};

    macro_rules! next_element {
        ($seq:ident, $self:ident) => {
            match $seq.next_element()? {
                Some(e) => e,
                None => return Err(A::Error::invalid_length(16, &$self)),
            }
        };
    }

    impl<'de> Deserialize<'de> for Uuid {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            fn de_error<E: de::Error>(e: impl fmt::Display) -> E {
                E::custom(format_args!("UUID parsing failed: {e}"))
            }

            struct UuidVisitor;

            impl<'vi> de::Visitor<'vi> for UuidVisitor {
                type Value = Uuid;

                fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(formatter, "a UUID string, bytes, or sequence of bytes")
                }

                fn visit_str<E: de::Error>(self, value: &str) -> Result<Uuid, E> {
                    value.parse().map_err(de_error)
                }

                /// # Errors
                /// This function returns `Err` if the slice is not 16 bytes long
                /// or contains invalid data.
                fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Uuid, E> {
                    uuid::Uuid::from_slice(value).map(Uuid).map_err(de_error)
                }

                fn visit_seq<A>(self, mut seq: A) -> Result<Uuid, A::Error>
                where
                    A: de::SeqAccess<'vi>,
                {
                    let bytes = [
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                        next_element!(seq, self),
                    ];

                    Ok(Uuid(uuid::Uuid::from_bytes(bytes)))
                }
            }

            if deserializer.is_human_readable() {
                deserializer.deserialize_str(UuidVisitor)
            } else {
                deserializer.deserialize_bytes(UuidVisitor)
            }
        }
    }

    impl Serialize for Uuid {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            let bytes = self.as_ascii_bytes();
            serializer.serialize_str(unsafe { str::from_utf8_unchecked(&bytes) })
        }
    }
}
