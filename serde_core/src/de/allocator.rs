use crate::de::{Deserialize, Deserializer, SeqAccess, Visitor};
use crate::lib::*;
use crate::private::size_hint;

/// Deserialize a container using a caller-provided allocator.
///
/// Available on Rust 1.100 and later. The allocator is used for the outer
/// container. Elements are deserialized using their usual [`Deserialize`]
/// implementation.
///
/// ```edition2021
/// use serde::de::DeserializeIn;
/// use std::alloc::System;
///
/// # fn example<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
/// let bytes: Vec<u8, System> = Vec::deserialize_in(deserializer, System)?;
/// # let _ = bytes;
/// # Ok(())
/// # }
/// ```
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub trait DeserializeIn<'de, A: Allocator>: Sized {
    /// Deserialize a value using the given allocator.
    fn deserialize_in<D>(deserializer: D, alloc: A) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>;

    /// Use the allocator's default value with `#[serde(deserialize_with)]`.
    ///
    /// ```edition2021
    /// use serde_derive::Deserialize;
    /// use std::alloc::System;
    ///
    /// #[derive(Deserialize)]
    /// struct Packet {
    ///     #[serde(deserialize_with = "serde::de::DeserializeIn::with_default")]
    ///     bytes: Vec<u8, System>,
    /// }
    /// ```
    fn with_default<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
        A: Default,
    {
        Self::deserialize_in(deserializer, A::default())
    }
}

impl<'de, T, A> DeserializeIn<'de, A> for Vec<T, A>
where
    T: Deserialize<'de>,
    A: Allocator,
{
    fn deserialize_in<D>(deserializer: D, alloc: A) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct VecVisitor<T, A> {
            alloc: A,
            marker: PhantomData<T>,
        }

        impl<'de, T, A> Visitor<'de> for VecVisitor<T, A>
        where
            T: Deserialize<'de>,
            A: Allocator,
        {
            type Value = Vec<T, A>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a sequence")
            }

            fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
            where
                S: SeqAccess<'de>,
            {
                let capacity = size_hint::cautious::<T>(seq.size_hint());
                let mut values = Vec::with_capacity_in(capacity, self.alloc);

                while let Some(value) = tri!(seq.next_element()) {
                    values.push(value);
                }

                Ok(values)
            }
        }

        deserializer.deserialize_seq(VecVisitor {
            alloc,
            marker: PhantomData,
        })
    }
}

impl<'de, T, A> DeserializeIn<'de, A> for Box<T, A>
where
    T: Deserialize<'de>,
    A: Allocator,
{
    fn deserialize_in<D>(deserializer: D, alloc: A) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize(deserializer).map(|value| Box::new_in(value, alloc))
    }
}

impl<'de, T, A> DeserializeIn<'de, A> for Box<[T], A>
where
    T: Deserialize<'de>,
    A: Allocator,
{
    fn deserialize_in<D>(deserializer: D, alloc: A) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::deserialize_in(deserializer, alloc).map(Vec::into_boxed_slice)
    }
}
