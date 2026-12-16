use core::fmt::Debug;

/// A wrapper around a byte, which can be either an ISO-standardized value for a specific enum
/// or an implementation-specific/invalid `Extended` value wrapping original byte.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ByteWrapper<T> {
    Standard(T),
    Extended(u8),
}

impl<T: Debug> Debug for ByteWrapper<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // For standard values, delegate to the Debug implementation of the inner type.
            Self::Standard(v) => Debug::fmt(v, f),
            Self::Extended(v) => write!(f, "Extended({v:#04X})"),
        }
    }
}

#[cfg(feature = "defmt")]
impl<T: defmt::Format> defmt::Format for ByteWrapper<T> {
    fn format(&self, fmt: defmt::Formatter) {
        match self {
            // Delegate standard values to the inner type. Derived `Format::format` is `unreachable!()`,
            // so it must not be called directly: `write!` uses the hidden tag/data methods instead.
            Self::Standard(v) => defmt::write!(fmt, "{}", v),
            Self::Extended(v) => defmt::write!(fmt, "Extended({:#04X})", v),
        }
    }
}

impl<T: Into<u8>> From<ByteWrapper<T>> for u8 {
    fn from(value: ByteWrapper<T>) -> Self {
        match value {
            ByteWrapper::Standard(v) => v.into(),
            ByteWrapper::Extended(v) => v,
        }
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx, T> bin_proto::BitEncode<E, Ctx> for ByteWrapper<T>
where
    E: bin_proto::Endianness,
    T: Into<u8> + Copy,
{
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        <u8 as bin_proto::BitEncode<E, _>>::encode(&(*self).into(), write, ctx, ())
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx, T> bin_proto::BitDecode<E, Ctx> for ByteWrapper<T>
where
    E: bin_proto::Endianness,
    u8: TryInto<T>,
{
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        let byte = <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ())?;
        Ok(match byte.try_into() {
            Ok(v) => Self::Standard(v),
            Err(_) => Self::Extended(byte),
        })
    }
}

/// A wrapper around a 16-bit word, which can be either an ISO-standardized value for a specific enum
/// or an implementation-specific/invalid `Extended` value wrapping original `u16`.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WordWrapper<T> {
    Standard(T),
    Extended(u16),
}

impl<T: Debug> Debug for WordWrapper<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // For standard values, delegate to the Debug implementation of the inner type.
            Self::Standard(v) => Debug::fmt(v, f),
            Self::Extended(v) => write!(f, "Extended({v:#06X})"),
        }
    }
}

#[cfg(feature = "defmt")]
impl<T: defmt::Format> defmt::Format for WordWrapper<T> {
    fn format(&self, fmt: defmt::Formatter) {
        match self {
            // Derived `Format::format` is `unreachable!()`: delegate via `write!` like defmt itself does.
            Self::Standard(v) => defmt::write!(fmt, "{}", v),
            Self::Extended(v) => defmt::write!(fmt, "Extended({:#06X})", v),
        }
    }
}

impl<T: Into<u16>> From<WordWrapper<T>> for u16 {
    fn from(value: WordWrapper<T>) -> Self {
        match value {
            WordWrapper::Standard(v) => v.into(),
            WordWrapper::Extended(v) => v,
        }
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx, T> bin_proto::BitEncode<E, Ctx> for WordWrapper<T>
where
    E: bin_proto::Endianness,
    T: Into<u16> + Copy,
{
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        <u16 as bin_proto::BitEncode<E, _>>::encode(&(*self).into(), write, ctx, ())
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx, T> bin_proto::BitDecode<E, Ctx> for WordWrapper<T>
where
    E: bin_proto::Endianness,
    u16: TryInto<T>,
{
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        let word = <u16 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ())?;
        Ok(match word.try_into() {
            Ok(v) => Self::Standard(v),
            Err(_) => Self::Extended(word),
        })
    }
}

/// For a byte enum, generate `TryFrom<u8> -> $enum_name`, `From<$enum_name> -> u8`, and `ByteWrapper` alias with conversions
macro_rules! enum_wrapper {
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt) => {
        $crate::utils::enum_impls!($ns, $enum_name, u8);
        $crate::utils::enum_byte_wrapper!($ns, $enum_name, $enum_wrapper);
        $crate::utils::bin_proto_wrapper_test!($ns, $enum_name, $enum_wrapper);
    };
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt, display = $($arg:tt)*) => {
        $crate::utils::enum_wrapper!($ns, $enum_name, $enum_wrapper);
        $crate::utils::assert_display_hash!($enum_name, $($arg)*);
    };
}

/// Define a fieldless enum whose wire values are wider than needed to tell its variants apart,
/// e.g. a handful of `u16` constants such as `0xF190`.
///
/// Rust always stores the discriminant value itself, so `#[repr(u16)] enum E { A = 0xF190 }`
/// takes 2 bytes. This macro instead declares the variants without explicit discriminants,
/// so the enum (and `Option` of it) is stored as a variant index in a single byte, and maps
/// to and from the wire value with generated `match` statements:
///
/// * `const fn to_repr(self) -> $repr` and `const fn from_repr($repr) -> Option<Self>`
///   (same signature as `strum::FromRepr`), plus `From<Self> for $repr` and `TryFrom<$repr>`.
/// * `bin-proto`: the derived `BitEncode` / `BitDecode` use the wire values.
/// * `pyo3`: `__int__` and `==` / `!=` (against the enum or an `int`) use the wire values.
///   The enum must be a `pyclass` *without* the `eq` / `eq_int` options.
///
/// `value as $repr` returns the variant index, not the wire value; use `to_repr()` instead.
/// Variants must be listed in increasing value order, so that the derived `Ord` matches
/// the numeric order (checked by the generated tests).
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! compact_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident: $repr:ty {
            $( $(#[$var_meta:meta])* $variant:ident = $value:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[cfg_attr(feature = "bin-proto", bin_proto(discriminant_type = $repr))]
        $vis enum $name {
            $(
                $(#[$var_meta])*
                #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = $value))]
                $variant,
            )+
        }

        impl $name {
            #[doc = concat!("Returns the `", stringify!($repr), "` wire value of this variant.")]
            #[must_use]
            pub const fn to_repr(self) -> $repr {
                match self {
                    $( Self::$variant => $value, )+
                }
            }

            #[doc = concat!("Returns the variant with the given `", stringify!($repr), "` wire value, if any.")]
            #[must_use]
            pub const fn from_repr(value: $repr) -> Option<Self> {
                // A duplicate value fails to compile here (`unreachable_patterns` is denied).
                #[deny(unreachable_patterns)]
                match value {
                    $( $value => Some(Self::$variant), )+
                    _ => None,
                }
            }
        }

        impl TryFrom<$repr> for $name {
            type Error = &'static str;
            fn try_from(value: $repr) -> Result<Self, Self::Error> {
                Self::from_repr(value).ok_or(concat!("bad ", stringify!($name)))
            }
        }

        impl From<$name> for $repr {
            fn from(value: $name) -> Self {
                value.to_repr()
            }
        }

        #[cfg(feature = "pyo3")]
        #[pyo3::pymethods]
        impl $name {
            fn __int__(&self) -> $repr {
                self.to_repr()
            }

            fn __richcmp__(
                &self,
                other: &pyo3::Bound<'_, pyo3::PyAny>,
                op: pyo3::pyclass::CompareOp,
            ) -> pyo3::PyResult<pyo3::Py<pyo3::PyAny>> {
                use pyo3::types::PyAnyMethods as _;
                use pyo3::IntoPyObjectExt as _;

                let py = other.py();
                let other = match other.extract::<$repr>() {
                    Ok(v) => v,
                    Err(_) => match other.extract::<pyo3::PyRef<'_, Self>>() {
                        Ok(v) => v.to_repr(),
                        Err(_) => return Ok(py.NotImplemented()),
                    },
                };
                match op {
                    pyo3::pyclass::CompareOp::Eq => (self.to_repr() == other).into_py_any(py),
                    pyo3::pyclass::CompareOp::Ne => (self.to_repr() != other).into_py_any(py),
                    _ => Ok(py.NotImplemented()),
                }
            }
        }

        #[cfg(test)]
        mod compact_enum_tests {
            use super::$name;

            #[test]
            fn test_compact_size() {
                assert_eq!(1, size_of::<$name>());
                assert_eq!(1, size_of::<Option<$name>>());
            }

            #[test]
            fn test_ord_matches_repr() {
                let values = [$( $name::$variant ),+];
                for pair in values.windows(2) {
                    assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
                    assert!(pair[0].to_repr() < pair[1].to_repr(), "{:?} < {:?}", pair[0], pair[1]);
                }
            }

            #[test]
            #[cfg(feature = "bin-proto")]
            fn test_bin_proto_uses_repr() {
                use bin_proto::{BigEndian, BitDecodeExt as _, BitEncodeExt as _};

                for value in [$( $name::$variant ),+] {
                    let mut buf = [0; size_of::<$repr>()];
                    assert_eq!(Ok(buf.len()), usize::try_from(value.encode_bytes_buf::<BigEndian>(&mut buf).unwrap()));
                    assert_eq!(value.to_repr().to_be_bytes(), buf, "{value:?}");
                    assert_eq!(value, $name::decode_all_bytes::<BigEndian>(&buf).unwrap());
                }
                for raw in <$repr>::MIN..=<$repr>::MAX {
                    let decoded = $name::decode_all_bytes::<BigEndian>(&raw.to_be_bytes()).ok();
                    assert_eq!($name::from_repr(raw), decoded, "{raw:#06X}");
                }
            }

            #[test]
            #[cfg(feature = "pyo3")]
            fn test_py_uses_repr() {
                use pyo3::{Py, Python};

                Python::initialize();
                Python::attach(|py| {
                    for value in [$( $name::$variant ),+] {
                        let a = Py::new(py, value).unwrap();
                        let v = value.to_repr();
                        #[allow(clippy::as_conversions)] // deliberately the variant index, to check it is not used
                        let index = value as $repr;
                        pyo3::py_run!(py, a v index, r"
assert int(a) == v
assert a == v and v == a
assert not (a != v)
assert v == index or a != index
try:
    hash(a)
    raise AssertionError('must not be hashable')
except TypeError:
    pass
");
                    }
                });
            }
        }
    };
}

/// Generate `const fn to_repr()`, `TryFrom<$typ>` and `From<$enum_name>` implementations
/// for a given `#[repr($typ)]` enum
macro_rules! enum_impls {
    ($ns:tt, $enum_name:tt, $typ:ty) => {
        impl $crate::$ns::$enum_name {
            #[doc = concat!("Returns the `", stringify!($typ), "` wire value of this variant.")]
            #[must_use]
            #[allow(clippy::as_conversions)] // the only allowed `as`: a `#[repr($typ)]` enum to its own repr
            pub const fn to_repr(self) -> $typ {
                self as $typ
            }
        }

        impl TryFrom<$typ> for $crate::$ns::$enum_name {
            type Error = &'static str;
            fn try_from(value: $typ) -> Result<Self, Self::Error> {
                $crate::$ns::$enum_name::from_repr(value)
                    .ok_or(concat!("bad ", stringify!($enum_name)))
            }
        }

        impl From<$crate::$ns::$enum_name> for $typ {
            fn from(value: $crate::$ns::$enum_name) -> Self {
                value.to_repr()
            }
        }

        $crate::utils::enum_impls!(@tests $ns, $enum_name, $typ);
    };

    (@tests $ns:tt, $enum_name:tt, $typ:ty) => {
        #[cfg(test)]
        mod enum_impls_tests {
            #[test]
            fn test_try_from() {
                for value in <$typ>::MIN..=<$typ>::MAX {
                    if let Ok(v) = $crate::$ns::$enum_name::try_from(value) {
                        let enc: $typ = v.into();
                        assert_eq!(value, enc, "{value:#04X} → {v:?} → {enc:#04X}");
                        assert_eq!(
                            $crate::$ns::$enum_name::from_repr(value).unwrap(),
                            v,
                            "{value:#04X} → {v:?}"
                        );
                    }
                }
            }

            #[test]
            #[cfg(feature = "iter")]
            fn test_iter() {
                use ::strum::IntoEnumIterator as _;

                assert_ne!(0, $crate::$ns::$enum_name::iter().count());
                for value in $crate::$ns::$enum_name::iter() {
                    let enc: $typ = value.into();
                    assert_eq!(value, $crate::$ns::$enum_name::try_from(enc).unwrap());
                }
            }
        }
    };
}

/// Generate `ByteWrapper` alias and conversions for a given enum
macro_rules! enum_byte_wrapper {
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt) => {
        #[doc = concat!("Store a single byte, either as a `Standard(", stringify!($enum_name), ")`, or as an `Extended(u8)`.")]
        pub type $enum_wrapper = $crate::ByteWrapper<$enum_name>;

        impl From<$crate::$ns::$enum_name> for $crate::$ns::$enum_wrapper {
            fn from(value: $crate::$ns::$enum_name) -> Self {
                Self::Standard(value)
            }
        }

        // Implementing it as part of the macro because from_repr is not part of a trait
        // https://github.com/Peternator7/strum/issues/251
        impl From<u8> for $crate::ByteWrapper<$crate::$ns::$enum_name> {
            fn from(value: u8) -> Self {
                match $crate::$ns::$enum_name::from_repr(value) {
                    Some(v) => $crate::ByteWrapper::Standard(v),
                    None => $crate::ByteWrapper::Extended(value),
                }
            }
        }

        #[cfg(test)]
        mod enum_byte_wrapper_tests {
            #[test]
            #[allow(non_snake_case)]
            fn test_from() {
                for value in 0x00_u8..=0xFF {
                    let v = $crate::$ns::$enum_wrapper::from(value);
                    let enc: u8 = v.into();
                    assert_eq!(value, enc, "Wrapped {value:#04X} → {v:?} → {enc:#04X}");
                }
            }
        }
    };
}

/// Generates a python wrapper test
macro_rules! python_test {
    ($ns:ident, $enum_name:ident, $val1:ident) => {
        $crate::utils::python_test!($ns, $enum_name, $val1, $val1 =>
            format!(r"
assert a == enm.{}
assert a == b
assert int(a) == int(b)
assert repr(a) == repr(b)
", stringify!($val1)));
    };

    ($ns:ident, $enum_name:ident, $val1:ident, $val2:ident) => {
        $crate::utils::python_test!($ns, $enum_name, $val1, $val2 =>
            format!(r"
assert a == enm.{}
assert b == enm.{}
assert a != b
assert int(a) != int(b)
assert repr(a) != repr(b)
assert a == int(a)
assert a != int(b)
assert a != None
assert a != 'a'
try:
    a < b
    raise AssertionError('ordering must not be supported')
except TypeError:
    pass
", stringify!($val1), stringify!($val2)));
    };

    ($ns:ident, $enum_name:ident, $val1:ident, $val2:ident => $code:expr) => {
        #[cfg(all(test, feature = "pyo3"))]
        mod enum_python_tests {
            use pyo3::{Py, Python};

            #[test]
            fn test_py() {
                Python::initialize();
                Python::attach(|py| {
                    let a = Py::new(py, $crate::$ns::$enum_name::$val1).unwrap();
                    let b = Py::new(py, $crate::$ns::$enum_name::$val2).unwrap();
                    let enm = py.get_type::<$crate::$ns::$enum_name>();
                    pyo3::py_run!(py, a b enm, &$code)
                })
            }

            /// The generated `__int__` / `__repr__` slots must report a borrow error
            /// (not crash) while the object is mutably borrowed from Rust.
            #[test]
            fn test_py_borrowed() {
                use pyo3::exceptions::PyRuntimeError;
                use pyo3::types::PyAnyMethods as _;

                Python::initialize();
                Python::attach(|py| {
                    let a = Py::new(py, $crate::$ns::$enum_name::$val1).unwrap();
                    let a = a.bind(py);
                    let guard = a.borrow_mut();
                    for method in ["__int__", "__repr__"] {
                        let err = a.as_any().call_method0(method).unwrap_err();
                        assert!(err.is_instance_of::<PyRuntimeError>(py), "{method}: {err}");
                    }
                    drop(guard);
                    assert!(a.as_any().call_method0("__int__").is_ok());
                    assert!(a.as_any().call_method0("__repr__").is_ok());
                });
            }
        }
    };
}

/// Compute the combined value of all `Display` representations of all enum variants for hashing purposes.
#[cfg(all(test, feature = "std", feature = "iter", feature = "display"))]
pub(crate) fn calc_display_hash<T: strum::IntoEnumIterator + std::fmt::Display>() -> u64 {
    use std::hash::Hasher as _;

    let mut hasher = xxhash_rust::xxh3::Xxh3::new();
    for val in T::iter() {
        hasher.write(format!("{val}").as_bytes());
    }
    hasher.finish()
}

/// Assert that the display hash of an enum matches the expected value.
macro_rules! assert_display_hash {
    ($enm:ty, $($arg:tt)*) => {
        #[cfg(all(test, feature = "std", feature = "iter", feature = "display"))]
        mod display_hash_tests {
            use super::*;
            use insta::assert_debug_snapshot;
            use crate::utils::calc_display_hash;

            #[test]
            fn test_display_hash() {
                assert_debug_snapshot!(calc_display_hash::<$enm>(), $($arg)*);
            }
        }
    };
}

/// Generate a `bin-proto` roundtrip test for a given enum wrapper
macro_rules! bin_proto_wrapper_test {
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt) => {
        #[cfg(all(test, feature = "bin-proto"))]
        mod bin_proto_tests {
            #[test]
            fn test_encode() {
                for byte in 0x00u8..=0xFF {
                    let mut buf = [0; 1];
                    assert_eq!(
                        1,
                        bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                            &$crate::$ns::$enum_wrapper::from(byte),
                            &mut buf,
                        )
                        .unwrap()
                    );
                    assert_eq!(byte, buf[0]);
                }
            }

            #[test]
            fn test_decode() {
                for byte in 0x00u8..=0xFF {
                    assert_eq!(
                        $crate::$ns::$enum_wrapper::from(byte),
                        <$crate::$ns::$enum_wrapper as bin_proto::BitDecodeExt>::decode_all_bytes::<
                            bin_proto::BigEndian,
                        >(&[byte])
                        .unwrap()
                    );
                }
            }
        }
    };
}

/// Generate `WordWrapper` alias and conversions for a given `u16` enum
#[cfg(feature = "doip")]
macro_rules! enum_word_wrapper {
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt) => {
        #[doc = concat!("Store a 16-bit word, either as a `Standard(", stringify!($enum_name), ")`, or as an `Extended(u16)`.")]
        pub type $enum_wrapper = $crate::WordWrapper<$enum_name>;

        impl From<$crate::$ns::$enum_name> for $crate::$ns::$enum_wrapper {
            fn from(value: $crate::$ns::$enum_name) -> Self {
                Self::Standard(value)
            }
        }

        // Implementing it as part of the macro because from_repr is not part of a trait
        // https://github.com/Peternator7/strum/issues/251
        impl From<u16> for $crate::WordWrapper<$crate::$ns::$enum_name> {
            fn from(value: u16) -> Self {
                match $crate::$ns::$enum_name::from_repr(value) {
                    Some(v) => $crate::WordWrapper::Standard(v),
                    None => $crate::WordWrapper::Extended(value),
                }
            }
        }

        #[cfg(test)]
        mod enum_word_wrapper_tests {
            #[test]
            fn test_from() {
                for value in 0x0000_u16..=0xFFFF {
                    let v = $crate::$ns::$enum_wrapper::from(value);
                    let enc: u16 = v.into();
                    assert_eq!(value, enc, "Wrapped {value:#06X} → {v:?} → {enc:#06X}");
                    if let $crate::WordWrapper::Standard(std_val) = v {
                        assert_eq!(v, $crate::$ns::$enum_wrapper::from(std_val));
                    }
                }
            }
        }
    };
}

/// Generate a `bin-proto` roundtrip test for a given `u16` enum wrapper
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! bin_proto_word_wrapper_test {
    ($ns:tt, $enum_name:tt, $enum_wrapper:tt) => {
        #[cfg(all(test, feature = "bin-proto"))]
        mod bin_proto_word_tests {
            #[test]
            fn test_encode() {
                for word in 0x0000u16..=0xFFFF {
                    let mut buf = [0; 2];
                    assert_eq!(
                        2,
                        bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                            &$crate::$ns::$enum_wrapper::from(word),
                            &mut buf,
                        )
                        .unwrap()
                    );
                    assert_eq!(word.to_be_bytes(), buf, "{word:#06X}");
                }
            }

            #[test]
            fn test_decode() {
                for word in 0x0000u16..=0xFFFF {
                    assert_eq!(
                        $crate::$ns::$enum_wrapper::from(word),
                        <$crate::$ns::$enum_wrapper as bin_proto::BitDecodeExt>::decode_all_bytes::<
                            bin_proto::BigEndian,
                        >(&word.to_be_bytes())
                        .unwrap(),
                        "{word:#06X}"
                    );
                }
            }
        }
    };
}

pub(crate) use assert_display_hash;
#[cfg(any(feature = "uds", feature = "doip"))]
pub(crate) use bin_proto_word_wrapper_test;
pub(crate) use bin_proto_wrapper_test;
#[cfg(any(feature = "uds", feature = "doip"))]
pub(crate) use compact_enum;
pub(crate) use enum_byte_wrapper;
pub(crate) use enum_impls;
#[cfg(feature = "doip")]
pub(crate) use enum_word_wrapper;
pub(crate) use enum_wrapper;
pub(crate) use python_test;

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::{ByteWrapper, WordWrapper};

    #[test]
    fn test_word_wrapper_debug() {
        assert_eq!(format!("{:?}", WordWrapper::<u16>::Standard(5)), "5");
        assert_eq!(
            format!("{:?}", WordWrapper::<u16>::Extended(0xABCD)),
            "Extended(0xABCD)"
        );
        assert_eq!(
            format!("{:?}", WordWrapper::<u16>::Extended(0x0005)),
            "Extended(0x0005)"
        );
    }

    #[test]
    fn test_byte_wrapper_debug() {
        assert_eq!(format!("{:?}", ByteWrapper::<u8>::Standard(5)), "5");
        assert_eq!(
            format!("{:?}", ByteWrapper::<u8>::Extended(0xAB)),
            "Extended(0xAB)"
        );
        assert_eq!(
            format!("{:?}", ByteWrapper::<u8>::Extended(0x05)),
            "Extended(0x05)"
        );
    }
}

#[cfg(all(test, feature = "defmt"))]
mod defmt_tests {
    use super::{ByteWrapper, WordWrapper};

    #[test]
    fn word_extended_format() {
        let base = idx();
        let _ = defmt::export::fetch_bytes();
        defmt::Format::format(
            &WordWrapper::<u16>::Extended(0xABCD),
            defmt::export::make_formatter(),
        );
        let [a, b] = base.to_le_bytes();
        let [c, d] = (base + 1).to_le_bytes();
        // "Extended({:#06X})" index, "{=u16}" index, raw little-endian word
        assert_eq!(
            defmt::export::fetch_bytes().as_slice(),
            &[a, b, c, d, 0xCD, 0xAB]
        );
    }

    fn idx() -> u16 {
        defmt::export::fetch_string_index()
    }

    #[test]
    fn word_standard_delegates() {
        let base = idx();
        let _ = defmt::export::fetch_bytes();
        defmt::Format::format(
            &WordWrapper::<u16>::Standard(0x1234),
            defmt::export::make_formatter(),
        );
        let [a, b] = base.to_le_bytes();
        let [c, d] = (base + 1).to_le_bytes();
        // "{}" index, "{=u16}" tag index, raw little-endian word
        assert_eq!(
            defmt::export::fetch_bytes().as_slice(),
            &[a, b, c, d, 0x34, 0x12]
        );
    }

    #[test]
    fn extended_format() {
        let base = idx();
        let _ = defmt::export::fetch_bytes();
        defmt::Format::format(
            &ByteWrapper::<u8>::Extended(0xAB),
            defmt::export::make_formatter(),
        );
        let [a, b] = base.to_le_bytes();
        let [c, d] = (base + 1).to_le_bytes();
        // "Extended({:#04X})" index, "{=u8}" index, raw byte
        assert_eq!(defmt::export::fetch_bytes().as_slice(), &[a, b, c, d, 0xAB]);
    }

    #[test]
    fn standard_delegates() {
        let _ = defmt::export::fetch_bytes();
        let base = idx();
        defmt::Format::format(&5u8, defmt::export::make_formatter());
        let direct = defmt::export::fetch_bytes();
        let [a, b] = base.to_le_bytes();
        assert_eq!(direct.as_slice(), &[a, b, 5]);

        let base = idx();
        defmt::Format::format(
            &ByteWrapper::<u8>::Standard(5),
            defmt::export::make_formatter(),
        );
        let wrapped = defmt::export::fetch_bytes();
        let [a, b] = base.to_le_bytes();
        let [c, d] = (base + 1).to_le_bytes();
        // "{}" index, "{=u8}" tag index, raw byte
        assert_eq!(wrapped.as_slice(), &[a, b, c, d, 5]);
    }

    /// A derived `Format::format` is `defmt::unreachable!()`, and only works via `write!`/`export::fmt`.
    /// See <https://github.com/knurling-rs/defmt/issues/963#issuecomment-7708488499>
    #[test]
    #[cfg(feature = "uds")]
    fn standard_derived_delegates() {
        use crate::uds::UdsCommand::ECUReset;

        let _ = defmt::export::fetch_bytes();
        defmt::export::fmt(&ECUReset);
        let direct = defmt::export::fetch_bytes();

        let base = idx();
        defmt::Format::format(
            &ByteWrapper::Standard(ECUReset),
            defmt::export::make_formatter(),
        );
        let wrapped = defmt::export::fetch_bytes();
        let [a, b] = base.to_le_bytes();
        // "{}" index, then the same tag index + variant data as formatting `ECUReset` directly
        assert_eq!(wrapped[..2], [a, b]);
        assert_eq!(wrapped[4..], direct[2..]);
    }
}
