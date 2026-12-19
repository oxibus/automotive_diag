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

/// For a byte enum, generate `TryFrom<u8> -> $enum_name`, `From<$enum_name> -> u8`, and `ByteWrapper` alias with conversions
macro_rules! enum_wrapper {
    ($($ns:ident)::+, $enum_name:tt, $enum_wrapper:tt) => {
        enum_impls!($($ns)::+, $enum_name, u8);
        enum_byte_wrapper!($($ns)::+, $enum_name, $enum_wrapper);
        bin_proto_wrapper_test!($($ns)::+, $enum_name, $enum_wrapper);
    };
    ($($ns:ident)::+, $enum_name:tt, $enum_wrapper:tt, display = $($arg:tt)*) => {
        enum_wrapper!($($ns)::+, $enum_name, $enum_wrapper);
        assert_display_hash!($enum_name, $($arg)*);
    };
}

/// Generate one independent enum per ISO 14229-1 edition from a single definition. Each edition
/// gets the common variants plus the variants of its groups, in an `uds2006`, `uds2013` or
/// `uds2020` sub-module of the calling file, which the top-level `uds2006` etc. re-export.
/// If `since2013` is empty, 2013 defines the same values as 2006, and re-exports its type.
///
/// ```ignore
/// edition_enum! {
///     /// Docs and attributes are copied to each edition
///     #[repr(u8)]
///     pub enum Name {
///         Common = 0x10,
///     }
///     until2013 { Removed = 0x83, }  // 2006 and 2013
///     since2013 { Added = 0x38, }    // 2013 and 2020
///     since2020 { Newest = 0x29, }   // 2020
///     // Optional: a positive response newtype, see `response_newtype!`
///     response NameResponse;
///     // Macros called in each edition module, with `udsNNNN` prepended to their arguments
///     macros { enum_wrapper!(Name, NameByte); }
///     // Any other items are repeated in each edition module
///     impl Name {}
/// }
/// ```
#[cfg(feature = "uds")]
macro_rules! edition_enum {
    (
        @define $ed:ident [$(#[$meta:meta])*] $name:ident $body:tt
        $(response $resp:ident;)?
        macros { $($mac:ident!($($args:tt)*);)* }
        $($item:item)*
    ) => {
        pub(crate) mod $ed {
            #[allow(clippy::wildcard_imports, unused_imports)]
            use super::*;
            // Doc links resolve to the other types of the same edition, e.g. `UdsServiceRequest`.
            #[cfg(doc)]
            #[allow(clippy::wildcard_imports)]
            use crate::$ed::*;

            $(#[$meta])* pub enum $name $body
            $( response_newtype!($name, $resp $body); )?
            $( $mac!($ed, $($args)*); )*
            $($item)*
        }
    };

    // 2013 defines the same values as 2006
    (
        $(#[$meta:meta])* pub enum $name:ident { $($common:tt)* }
        until2013 { $($until2013:tt)* }
        since2013 {}
        since2020 { $($since2020:tt)* }
        $($rest:tt)*
    ) => {
        edition_enum!(@define uds2006 [$(#[$meta])*] $name { $($common)* $($until2013)* } $($rest)*);
        pub(crate) mod uds2013 {
            pub use super::uds2006::*;
        }
        edition_enum!(@define uds2020 [$(#[$meta])*] $name { $($common)* $($since2020)* } $($rest)*);
    };

    (
        $(#[$meta:meta])* pub enum $name:ident { $($common:tt)* }
        until2013 { $($until2013:tt)* }
        since2013 { $($since2013:tt)* }
        since2020 { $($since2020:tt)* }
        $($rest:tt)*
    ) => {
        edition_enum!(@define uds2006 [$(#[$meta])*] $name { $($common)* $($until2013)* } $($rest)*);
        edition_enum!(@define uds2013 [$(#[$meta])*] $name { $($common)* $($until2013)* $($since2013)* } $($rest)*);
        edition_enum!(@define uds2020 [$(#[$meta])*] $name { $($common)* $($since2013)* $($since2020)* } $($rest)*);
    };
}

/// Assert the display hashes of the editions of an [`edition_enum!`], like [`assert_display_hash!`].
#[cfg(feature = "uds")]
macro_rules! edition_display_hash {
    ($name:ident, $($arg:tt)*) => {
        #[cfg(all(test, feature = "std", feature = "iter", feature = "display"))]
        mod display_hash_tests {
            use crate::utils::calc_display_hash;

            #[test]
            fn test_display_hash() {
                let hashes = [
                    calc_display_hash::<super::uds2006::$name>(),
                    calc_display_hash::<super::uds2013::$name>(),
                    calc_display_hash::<super::uds2020::$name>(),
                ];
                insta::assert_snapshot!(format!("{hashes:?}"), $($arg)*);
            }
        }
    };
}

/// Generate the positive response type of a request service enum, called by [`edition_enum!`].
/// It is a newtype of the request, so conversions are free and `Debug`, `Display` etc. reuse the
/// request's code, and its wire value is the request's with bit `0x40` set (ISO 14229-1:2020 8.4).
#[cfg(feature = "uds")]
macro_rules! response_newtype {
    ($req:ident, $resp:ident { $( $(#[$var_meta:meta])* $variant:ident = $value:literal, )+ }) => {
        #[doc = concat!("Positive response service identifiers (`SID | 0x40`) of [`", stringify!($req), "`], ISO 14229-1:2020 8.4.")]
        ///
        /// One constant per service, usable in `match` patterns. Such a `match` needs a `_` arm;
        /// match on [`Self::request`] instead to have the compiler check that all services are handled.
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
        #[cfg_attr(feature = "pyo3", pyo3::pyclass(from_py_object))]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(transparent))]
        pub struct $resp($req);

        newtype_impls!($resp(u8), $req { $( $(#[$var_meta])* $variant ),+ });

        impl $req {
            /// The positive response service identifier of this request.
            #[must_use]
            pub const fn response(self) -> $resp {
                $resp(self)
            }
        }

        impl $resp {
            /// The request service of this positive response.
            #[must_use]
            pub const fn request(self) -> $req {
                self.0
            }

            /// Returns the `u8` wire value, i.e. the request SID with bit `0x40` set.
            #[must_use]
            pub const fn to_repr(self) -> u8 {
                self.0.to_repr() | $crate::uds::POSITIVE_RESPONSE_SID_OFFSET
            }

            /// Returns the response with the given `u8` wire value, if any. Request SIDs (bit `0x40`
            /// clear) and the negative response SID `0x7F` return `None`.
            #[must_use]
            pub const fn from_repr(value: u8) -> Option<Self> {
                if value & $crate::uds::POSITIVE_RESPONSE_SID_OFFSET == 0 {
                    return None;
                }
                match $req::from_repr(value & !$crate::uds::POSITIVE_RESPONSE_SID_OFFSET) {
                    Some(req) => Some(Self(req)),
                    None => None,
                }
            }
        }

        impl TryFrom<u8> for $resp {
            type Error = &'static str;
            fn try_from(value: u8) -> Result<Self, Self::Error> {
                Self::from_repr(value).ok_or(concat!("bad ", stringify!($resp)))
            }
        }

        impl From<$resp> for u8 {
            fn from(value: $resp) -> Self {
                value.to_repr()
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for $resp {
            fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
            where
                W: bin_proto::BitWrite + ?Sized,
            {
                <u8 as bin_proto::BitEncode<E, _>>::encode(&self.to_repr(), write, ctx, ())
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for $resp {
            fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
            where
                R: bin_proto::BitRead + ?Sized,
            {
                let value = <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ())?;
                Self::from_repr(value).ok_or(bin_proto::Error::msg(concat!("bad ", stringify!($resp))))
            }
        }
    };
}

/// Implement a public newtype over a fieldless enum, with one constant per variant (usable in
/// `match` patterns, which need a `_` arm), `Debug`, and the optional `defmt`, `display`, `iter`
/// and `pyo3` support, all delegating to the inner enum. The newtype must have
/// `const fn to_repr(self) -> $repr` and derive the rest.
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! newtype_impls {
    ($name:ident($repr:ty), $inner:ty { $( $(#[$var_meta:meta])* $variant:ident ),+ }) => {
        // One constant per variant. With `pyo3` they are also Python class attributes, which
        // must be declared in the (single) `#[pymethods]` block below.
        #[cfg(not(feature = "pyo3"))]
        #[allow(non_upper_case_globals)]
        impl $name {
            $( $(#[$var_meta])* pub const $variant: Self = Self(<$inner>::$variant); )+
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Debug::fmt(&self.0, f)
            }
        }

        #[cfg(feature = "display")]
        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(&self.0, f)
            }
        }

        #[cfg(feature = "defmt")]
        impl defmt::Format for $name {
            fn format(&self, fmt: defmt::Formatter) {
                // Derived `Format::format` is `unreachable!()`: delegate via `write!` like defmt itself does.
                defmt::write!(fmt, "{}", self.0);
            }

            // Forward the derived encoding hooks, so the wire data is the same 3 bytes as a derived
            // enum rather than an extra `"{}"` level (9 bytes). These hidden hooks are what
            // `#[derive(defmt::Format)]` emits in every user crate, so they are stable within defmt 1.x.
            fn _format_tag() -> defmt::Str {
                <$inner as defmt::Format>::_format_tag()
            }

            fn _format_data(&self) {
                <$inner as defmt::Format>::_format_data(&self.0);
            }
        }

        #[cfg(feature = "iter")]
        impl strum::IntoEnumIterator for $name {
            type Iterator = core::iter::Copied<core::slice::Iter<'static, Self>>;
            fn iter() -> Self::Iterator {
                const ALL: &[$name] = &[$( $name::$variant ),+];
                ALL.iter().copied()
            }
        }

        #[cfg(feature = "pyo3")]
        #[pyo3::pymethods]
        #[allow(non_upper_case_globals)]
        impl $name {
            $( $(#[$var_meta])* #[classattr] pub const $variant: Self = Self(<$inner>::$variant); )+

            fn __int__(&self) -> $repr {
                self.to_repr()
            }

            fn __repr__(&self) -> String {
                format!(concat!(stringify!($name), ".{:?}"), self.0)
            }

            /// `==` / `!=` against the same type or an `int`; ordering is not supported.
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
                    Err(_) => match other.extract::<Self>() {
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

        #[cfg(all(test, any(feature = "bin-proto", feature = "pyo3")))]
        mod newtype_tests {
            use super::$name;

            const ALL: &[$name] = &[$( $name::$variant ),+];

            #[test]
            #[cfg(feature = "bin-proto")]
            fn test_bin_proto_uses_repr() {
                use bin_proto::{BigEndian, BitDecodeExt as _, BitEncodeExt as _};

                for &value in ALL {
                    let mut buf = [0; size_of::<$repr>()];
                    let len = value.encode_bytes_buf::<BigEndian>(&mut buf).unwrap();
                    assert_eq!(Ok(buf.len()), usize::try_from(len));
                    assert_eq!(value.to_repr().to_be_bytes(), buf, "{value:?}");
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
                    let enm = py.get_type::<$name>();
                    for &value in ALL {
                        let a = Py::new(py, value).unwrap();
                        let v = value.to_repr();
                        let name = format!("{value:?}");
                        pyo3::py_run!(py, a v enm name, r"
assert int(a) == v
assert a == v and v == a
assert not (a != v)
assert a == getattr(enm, name)
assert repr(a) == enm.__name__ + '.' + name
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

/// Define a public newtype over a private fieldless enum whose wire values are wider than needed
/// to tell its variants apart, e.g. a few dozen `u16` constants such as `0xF190`.
///
/// Rust always stores an enum's discriminant value itself, so `#[repr(u16)] enum E { A = 0xF190 }`
/// takes 2 bytes. Here the private enum has no explicit discriminants, so the type (and `Option`
/// of it) is a single byte, and the wire values are mapped with generated `match` statements.
/// Wrapping it in a struct makes `value as u16` a compile error instead of silently returning
/// the variant index.
///
/// ```text
/// compact_enum! {
///     /// Docs of the public type
///     pub struct DataIdentifier(u16) {
///         /// Docs of the variant (also used by `Display`)
///         Vin = 0xF190,
///     }
/// }
/// ```
///
/// Generates:
/// * one associated constant per variant (`DataIdentifier::Vin`), usable in `match` patterns.
///   Like a `#[non_exhaustive]` enum, matching outside this crate needs a `_` arm.
/// * `const fn to_repr(self)` / `const fn from_repr(value) -> Option<Self>`, `From` / `TryFrom`
/// * `Debug`, `Copy`, `Clone`, `Eq`, `Ord` (in declaration order, which must be increasing value
///   order; checked by the tests), and the optional `bin-proto` (wire values), `defmt`, `display`
///   (variant docs), `iter`, `pyo3` and `serde` (variant names) support
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! compact_enum {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident($repr:ty) {
            $( $(#[$var_meta:meta])* $variant:ident = $value:literal, )+
        }
    ) => {
        /// Private variant list of the public newtype, which owns all the derives. It has the same
        /// name as the public type (e.g. for `serde` messages), so it lives in a private module.
        mod compact_enum_kind {
        #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
        #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode, bin_proto::BitDecode))]
        #[cfg_attr(feature = "bin-proto", bin_proto(discriminant_type = $repr))]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[cfg_attr(feature = "display", derive(displaydoc::Display))]
        #[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub(super) enum $name {
            $(
                $(#[$var_meta])*
                #[cfg_attr(feature = "bin-proto", bin_proto(discriminant = $value))]
                $variant,
            )+
        }
        }

        $(#[$meta])*
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
        #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode, bin_proto::BitDecode))]
        #[cfg_attr(feature = "pyo3", pyo3::pyclass(from_py_object))]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(transparent))]
        $vis struct $name(compact_enum_kind::$name);

        newtype_impls!($name($repr), compact_enum_kind::$name { $( $(#[$var_meta])* $variant ),+ });

        impl $name {
            #[doc = concat!("Returns the `", stringify!($repr), "` wire value.")]
            #[must_use]
            pub const fn to_repr(self) -> $repr {
                match self.0 {
                    $( compact_enum_kind::$name::$variant => $value, )+
                }
            }

            #[doc = concat!("Returns the value with the given `", stringify!($repr), "` wire value, if any.")]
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

        #[cfg(test)]
        mod compact_enum_tests {
            use super::$name;

            const ALL: &[$name] = &[$( $name::$variant ),+];

            #[test]
            fn test_compact_size() {
                assert_eq!(1, size_of::<$name>());
                assert_eq!(1, size_of::<Option<$name>>());
            }

            #[test]
            fn test_ord_matches_repr() {
                for pair in ALL.windows(2) {
                    assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
                    assert!(pair[0].to_repr() < pair[1].to_repr(), "{:?} < {:?}", pair[0], pair[1]);
                }
            }
        }
    };
}

/// Generate `const fn to_repr()`, `TryFrom<$typ>` and `From<$enum_name>` implementations
/// for a given `#[repr($typ)]` enum
macro_rules! enum_impls {
    ($($ns:ident)::+, $enum_name:tt, $typ:ty) => {
        impl $crate::$($ns)::+::$enum_name {
            #[doc = concat!("Returns the `", stringify!($typ), "` wire value of this variant.")]
            #[must_use]
            #[allow(clippy::as_conversions)] // the only allowed `as`: a `#[repr($typ)]` enum to its own repr
            pub const fn to_repr(self) -> $typ {
                self as $typ
            }
        }

        impl TryFrom<$typ> for $crate::$($ns)::+::$enum_name {
            type Error = &'static str;
            fn try_from(value: $typ) -> Result<Self, Self::Error> {
                $crate::$($ns)::+::$enum_name::from_repr(value)
                    .ok_or(concat!("bad ", stringify!($enum_name)))
            }
        }

        impl From<$crate::$($ns)::+::$enum_name> for $typ {
            fn from(value: $crate::$($ns)::+::$enum_name) -> Self {
                value.to_repr()
            }
        }

        enum_impls!(@tests $($ns)::+, $enum_name, $typ);
    };

    (@tests $($ns:ident)::+, $enum_name:tt, $typ:ty) => {
        #[cfg(test)]
        mod enum_impls_tests {
            #[test]
            fn test_try_from() {
                for value in <$typ>::MIN..=<$typ>::MAX {
                    if let Ok(v) = $crate::$($ns)::+::$enum_name::try_from(value) {
                        let enc: $typ = v.into();
                        assert_eq!(value, enc, "{value:#04X} → {v:?} → {enc:#04X}");
                        assert_eq!(
                            $crate::$($ns)::+::$enum_name::from_repr(value).unwrap(),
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

                assert_ne!(0, $crate::$($ns)::+::$enum_name::iter().count());
                for value in $crate::$($ns)::+::$enum_name::iter() {
                    let enc: $typ = value.into();
                    assert_eq!(value, $crate::$($ns)::+::$enum_name::try_from(enc).unwrap());
                }
            }
        }
    };
}

/// Generate `ByteWrapper` alias and conversions for a given enum
macro_rules! enum_byte_wrapper {
    ($($ns:ident)::+, $enum_name:tt, $enum_wrapper:tt) => {
        #[doc = concat!("Store a single byte, either as a `Standard(", stringify!($enum_name), ")`, or as an `Extended(u8)`.")]
        pub type $enum_wrapper = $crate::ByteWrapper<$enum_name>;

        impl From<$crate::$($ns)::+::$enum_name> for $crate::$($ns)::+::$enum_wrapper {
            fn from(value: $crate::$($ns)::+::$enum_name) -> Self {
                Self::Standard(value)
            }
        }

        // Implementing it as part of the macro because from_repr is not part of a trait
        // https://github.com/Peternator7/strum/issues/251
        impl From<u8> for $crate::ByteWrapper<$crate::$($ns)::+::$enum_name> {
            fn from(value: u8) -> Self {
                match $crate::$($ns)::+::$enum_name::from_repr(value) {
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
                    let v = $crate::$($ns)::+::$enum_wrapper::from(value);
                    let enc: u8 = v.into();
                    assert_eq!(value, enc, "Wrapped {value:#04X} → {v:?} → {enc:#04X}");
                }
            }
        }
    };
}

/// Generates a python wrapper test
macro_rules! python_test {
    ($($ns:ident)::+, $enum_name:ident, $val1:ident) => {
        python_test!($($ns)::+, $enum_name, $val1, $val1 =>
            format!(r"
assert a == enm.{}
assert a == b
assert int(a) == int(b)
assert repr(a) == repr(b)
", stringify!($val1)));
    };

    ($($ns:ident)::+, $enum_name:ident, $val1:ident, $val2:ident) => {
        python_test!($($ns)::+, $enum_name, $val1, $val2 =>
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

    ($($ns:ident)::+, $enum_name:ident, $val1:ident, $val2:ident => $code:expr) => {
        #[cfg(all(test, feature = "pyo3"))]
        mod enum_python_tests {
            use pyo3::{Py, Python};

            #[test]
            fn test_py() {
                Python::initialize();
                Python::attach(|py| {
                    let a = Py::new(py, $crate::$($ns)::+::$enum_name::$val1).unwrap();
                    let b = Py::new(py, $crate::$($ns)::+::$enum_name::$val2).unwrap();
                    let enm = py.get_type::<$crate::$($ns)::+::$enum_name>();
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
                    let a = Py::new(py, $crate::$($ns)::+::$enum_name::$val1).unwrap();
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
    ($($ns:ident)::+, $enum_name:tt, $enum_wrapper:tt) => {
        #[cfg(all(test, feature = "bin-proto"))]
        mod bin_proto_tests {
            #[test]
            fn test_encode() {
                for byte in 0x00u8..=0xFF {
                    let mut buf = [0; 1];
                    assert_eq!(
                        1,
                        bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                            &$crate::$($ns)::+::$enum_wrapper::from(byte),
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
                        $crate::$($ns)::+::$enum_wrapper::from(byte),
                        <$crate::$($ns)::+::$enum_wrapper as bin_proto::BitDecodeExt>::decode_all_bytes::<
                            bin_proto::BigEndian,
                        >(&[byte])
                        .unwrap()
                    );
                }
                assert!(
                    <$crate::$($ns)::+::$enum_wrapper as bin_proto::BitDecodeExt>::decode_all_bytes::<
                        bin_proto::BigEndian,
                    >(&[])
                    .is_err()
                );
            }
        }
    };
}

/// Generate a `bin-proto` roundtrip test for a given `u16` enum wrapper
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! bin_proto_word_wrapper_test {
    ($($ns:ident)::+, $enum_name:tt, $enum_wrapper:tt) => {
        #[cfg(all(test, feature = "bin-proto"))]
        mod bin_proto_word_tests {
            #[test]
            fn test_encode() {
                for word in 0x0000u16..=0xFFFF {
                    let mut buf = [0; 2];
                    assert_eq!(
                        2,
                        bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                            &$crate::$($ns)::+::$enum_wrapper::from(word),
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
                        $crate::$($ns)::+::$enum_wrapper::from(word),
                        <$crate::$($ns)::+::$enum_wrapper as bin_proto::BitDecodeExt>::decode_all_bytes::<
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

/// `defmt` hex output of a range type's raw value. A typed format string per width keeps the
/// encoding compact (no nested `{=?}` level), and `macro_rules!` cannot build one per type.
#[cfg(all(feature = "defmt", any(feature = "uds", feature = "doip")))]
pub(crate) trait DefmtHex {
    fn format_hex(self, fmt: defmt::Formatter);
}

#[cfg(all(feature = "defmt", any(feature = "uds", feature = "doip")))]
impl DefmtHex for u8 {
    fn format_hex(self, fmt: defmt::Formatter) {
        defmt::write!(fmt, "{=u8:#04X}", self);
    }
}

#[cfg(all(feature = "defmt", any(feature = "uds", feature = "doip")))]
impl DefmtHex for u16 {
    fn format_hex(self, fmt: defmt::Formatter) {
        defmt::write!(fmt, "{=u16:#06X}", self);
    }
}

#[cfg(all(feature = "defmt", any(feature = "uds", feature = "doip")))]
impl DefmtHex for u32 {
    fn format_hex(self, fmt: defmt::Formatter) {
        defmt::write!(fmt, "{=u32:#010X}", self);
    }
}

/// Generate a type that, like [`NonZeroU8`](core::num::NonZeroU8), can only hold the `$typ` values
/// matching `$range`. The field is private, so values are always valid.
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! range_type {
    ($(#[$meta:meta])* $name:ident($typ:ty): $range:pat) => {
        range_type!(@impl $(#[$meta])* $name($typ));

        impl $name {
            #[doc = concat!("Returns `Some` if `value` is in `", stringify!($range), "`, or `None` otherwise.")]
            #[must_use]
            pub const fn new(value: $typ) -> Option<Self> {
                match value {
                    $range => Some(Self(value.to_be_bytes())),
                    _ => None,
                }
            }
        }
    };

    (@impl $(#[$meta:meta])* $name:ident($typ:ty)) => {
        $(#[$meta])*
        // Stored as big-endian bytes: alignment 1 keeps enums holding it small (e.g. 3 bytes
        // instead of 4 for a `u16`), and the derived `Ord` still matches the numeric order.
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name([u8; size_of::<$typ>()]);

        impl $name {
            /// Returns the raw value.
            #[must_use]
            pub const fn get(self) -> $typ {
                <$typ>::from_be_bytes(self.0)
            }
        }

        impl From<$name> for $typ {
            fn from(value: $name) -> Self {
                value.get()
            }
        }

        impl TryFrom<$typ> for $name {
            type Error = &'static str;
            fn try_from(value: $typ) -> Result<Self, Self::Error> {
                Self::new(value).ok_or(concat!("bad ", stringify!($name)))
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                let width = 2 + 2 * size_of::<$typ>();
                write!(f, "{}({:#0width$X})", stringify!($name), self.get())
            }
        }

        #[cfg(feature = "defmt")]
        impl defmt::Format for $name {
            fn format(&self, fmt: defmt::Formatter) {
                // Only the value: no runtime strings, and a range enum (deriving `defmt::Format`)
                // prints it as e.g. `VehicleManufacturerSpecific(0x45)`.
                $crate::utils::DefmtHex::format_hex(self.get(), fmt);
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.get().serialize(serializer)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <$typ as serde::Deserialize>::deserialize(deserializer)?;
                Self::new(value).ok_or_else(|| {
                    <D::Error as serde::de::Error>::custom(concat!("bad ", stringify!($name)))
                })
            }
        }
    };
}

/// Generate an enum that maps every `$typ` value to exactly one variant, so that conversions in
/// both directions cannot fail and invalid values cannot be represented:
/// - an optional first `Standard($std)` holds the values defined by the `$std` enum; without it,
///   the enum consists only of the range variants and the `else` variant,
/// - each range variant holds a [`range_type!`] that only accepts values in its range,
/// - the last `else` variant holds all remaining values (typically the ISO/SAE reserved ones).
///
/// ```ignore
/// range_enum! {
///     pub enum Name(u8) {
///         Standard(StdEnum),                  // optional
///         Oem(OemRange) = 0xE0..=0xFF,
///         else Reserved(ReservedRange),
///     }
/// }
/// ```
///
/// Also generates the conversions, `Debug`, `defmt`, `serde`, `bin-proto`, numeric ordering,
/// and an exhaustive test that every value maps to exactly one variant and back.
#[cfg(any(feature = "uds", feature = "doip"))]
macro_rules! range_enum {
    // The variants are collected one at a time: a `$(...),*` repetition followed by `else` would
    // be ambiguous, as both the range and the `else` variants may start with attributes.
    (@munch $head:tt [$($std:tt)*] [$($vars:tt)*]
        $(#[$else_meta:meta])*
        else $else_variant:ident($else_ty:ident) $(,)?
    ) => {
        range_enum!(@impl $head [$($std)*] [$($vars)*] $(#[$else_meta])* else $else_variant($else_ty));
    };

    (@munch $head:tt [$($std:tt)*] [$($vars:tt)*]
        $(#[$var_meta:meta])*
        $variant:ident($var_ty:ident) = $range:pat,
        $($rest:tt)*
    ) => {
        range_enum!(@munch $head [$($std)*] [$($vars)* $(#[$var_meta])* $variant($var_ty) = $range,] $($rest)*);
    };

    // With a `Standard` variant. (An optional `Standard` repetition would be ambiguous with the
    // attributes of the first range variant, so the two forms are separate arms.)
    (
        $(#[$meta:meta])*
        pub enum $name:ident($typ:ty) {
            $(#[$std_meta:meta])*
            Standard($std:ident),
            $($rest:tt)*
        }
    ) => {
        range_enum!(@munch [$(#[$meta])* pub enum $name($typ)] [$(#[$std_meta])* Standard($std)] [] $($rest)*);
    };

    // Without a `Standard` variant: only the range variants and the `else` variant.
    (
        $(#[$meta:meta])*
        pub enum $name:ident($typ:ty) {
            $($rest:tt)*
        }
    ) => {
        range_enum!(@munch [$(#[$meta])* pub enum $name($typ)] [] [] $($rest)*);
    };

    (@impl
        [$(#[$meta:meta])* pub enum $name:ident($typ:ty)]
        [ $( $(#[$std_meta:meta])* Standard($std:ident) )? ]
        [ $( $(#[$var_meta:meta])* $variant:ident($var_ty:ident) = $range:pat, )* ]
        $(#[$else_meta:meta])*
        else $else_variant:ident($else_ty:ident)
    ) => {
        $(
            range_type!(
                #[doc = concat!("A value of the [`", stringify!($name), "::", stringify!($variant), "`] range.")]
                $var_ty($typ): $range
            );

            impl From<$var_ty> for $name {
                fn from(value: $var_ty) -> Self {
                    Self::$variant(value)
                }
            }
        )*

        range_type!(@impl
            #[doc = concat!("A value of the [`", stringify!($name), "::", stringify!($else_variant), "`] range: ")]
            #[doc = "any value that is not covered by any other variant."]
            $else_ty($typ)
        );

        impl $else_ty {
            /// Returns `Some` if `value` is not a standard value and not in any other range.
            #[must_use]
            pub const fn new(value: $typ) -> Option<Self> {
                match $name::from_raw(value) {
                    $name::$else_variant(v) => Some(v),
                    _ => None,
                }
            }
        }

        impl From<$else_ty> for $name {
            fn from(value: $else_ty) -> Self {
                Self::$else_variant(value)
            }
        }

        $(#[$meta])*
        ///
        /// Every value maps to exactly one variant, and converts back to the same value.
        /// Values are ordered by their numeric value. With `serde`, it is (de)serialized as that
        /// raw number, not as a variant name.
        ///
        /// Not `#[non_exhaustive]`: every value already has a variant, so a new standard range would
        /// reclassify values and ship in a breaking release anyway.
        #[derive(Copy, Clone, PartialEq, Eq)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        pub enum $name {
            $(
                $(#[$std_meta])*
                Standard($std),
            )?
            $(
                $(#[$var_meta])*
                $variant($var_ty),
            )*
            $(#[$else_meta])*
            $else_variant($else_ty),
        }

        impl $name {
            /// Convert a raw value. Every value maps to exactly one variant, so unlike the
            /// `new` constructors of the range types, this cannot fail.
            #[must_use]
            pub const fn from_raw(value: $typ) -> Self {
                $(
                    if let Some(v) = $std::from_repr(value) {
                        return Self::Standard(v);
                    }
                )?
                $(
                    if let Some(v) = $var_ty::new(value) {
                        return Self::$variant(v);
                    }
                )*
                Self::$else_variant($else_ty(value.to_be_bytes()))
            }

            /// Returns the raw value.
            #[must_use]
            pub const fn get(self) -> $typ {
                match self {
                    $( Self::Standard(v) => { let _ = stringify!($std); v.to_repr() } )?
                    Self::$else_variant(v) => v.get(),
                    $( Self::$variant(v) => v.get(), )*
                }
            }

            /// The variant name, used by `Debug`
            const fn variant_name(self) -> &'static str {
                match self {
                    $( Self::Standard(_) => { let _ = stringify!($std); "Standard" } )?
                    Self::$else_variant(_) => stringify!($else_variant),
                    $( Self::$variant(_) => stringify!($variant), )*
                }
            }
        }

        impl From<$typ> for $name {
            fn from(value: $typ) -> Self {
                Self::from_raw(value)
            }
        }

        impl From<$name> for $typ {
            fn from(value: $name) -> Self {
                value.get()
            }
        }

        $(
            impl From<$std> for $name {
                fn from(value: $std) -> Self {
                    Self::Standard(value)
                }
            }
        )?

        impl PartialOrd for $name {
            fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for $name {
            fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                self.get().cmp(&other.get())
            }
        }

        // Like `Ord`, based on the raw value (one per variant), so the standard enum needs no `Hash`.
        impl core::hash::Hash for $name {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.get().hash(state);
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                match self {
                    // Like `ByteWrapper`, delegate standard values to the inner type.
                    $( Self::Standard(v) => { let _ = stringify!($std); core::fmt::Debug::fmt(v, f) } )?
                    _ => {
                        let width = 2 + 2 * size_of::<$typ>();
                        write!(f, "{}({:#0width$X})", self.variant_name(), self.get())
                    }
                }
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.get().serialize(serializer)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <$typ as serde::Deserialize>::deserialize(deserializer).map(Self::from_raw)
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for $name {
            fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
            where
                W: bin_proto::BitWrite + ?Sized,
            {
                <$typ as bin_proto::BitEncode<E, _>>::encode(&self.get(), write, ctx, ())
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for $name {
            fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
            where
                R: bin_proto::BitRead + ?Sized,
            {
                <$typ as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self::from_raw)
            }
        }

        #[cfg(test)]
        mod range_enum_tests {
            use super::*;

            /// Every value is a standard value or belongs to exactly one range, and converts
            /// to and from the enum without loss.
            #[test]
            fn partition() {
                for value in <$typ>::MIN..=<$typ>::MAX {
                    let matches = [
                        $( $std::from_repr(value).is_some(), )?
                        $else_ty::new(value).is_some(),
                        $( $var_ty::new(value).is_some(), )*
                    ];
                    let count = matches.iter().filter(|v| **v).count();
                    assert_eq!(1, count, "{value:#X} matches {count} ranges");

                    let wrapped = $name::from(value);
                    assert_eq!(value, wrapped.get(), "{value:#X} → {wrapped:?}");
                    assert_eq!(value, <$typ>::from(wrapped));
                    match wrapped {
                        $( $name::Standard(v) => { let _ = stringify!($std); assert_eq!(wrapped, $name::from(v)) } )?
                        $name::$else_variant(v) => {
                            assert_eq!(Some(v), $else_ty::new(value));
                            assert_eq!(Ok(v), $else_ty::try_from(value));
                            assert_eq!(wrapped, $name::from(v));
                        }
                        $(
                            $name::$variant(v) => {
                                assert_eq!(Some(v), $var_ty::new(value));
                                assert_eq!(Ok(v), $var_ty::try_from(value));
                                assert_eq!(wrapped, $name::from(v));
                            }
                        )*
                    }
                }
            }

            #[test]
            fn ordering() {
                assert!($name::from(<$typ>::MIN) < $name::from(<$typ>::MAX));
            }

            #[test]
            fn variant_names() {
                let mut seen = [""; 2 $( + { let _ = stringify!($variant); 1 } )*];
                let mut idx = 0;
                for value in <$typ>::MIN..=<$typ>::MAX {
                    let wrapped = $name::from(value);
                    $(
                        if matches!(wrapped, $name::Standard(_)) {
                            let _ = stringify!($std);
                            continue;
                        }
                    )?
                    let name = wrapped.variant_name();
                    if !seen[..idx].contains(&name) {
                        seen[idx] = name;
                        idx += 1;
                    }
                }
                assert_eq!(seen.len() - 1, idx, "every range variant must be used: {seen:?}");
                $(
                    assert_eq!("Standard", $name::Standard($std::from_repr(
                        (<$typ>::MIN..=<$typ>::MAX).find(|v| $std::from_repr(*v).is_some()).unwrap()
                    ).unwrap()).variant_name());
                )?
            }

            #[test]
            #[cfg(feature = "std")]
            fn hash() {
                let state = std::hash::RandomState::new();
                for value in <$typ>::MIN..=<$typ>::MAX {
                    use std::hash::BuildHasher as _;
                    assert_eq!(state.hash_one(value), state.hash_one($name::from(value)));
                }
            }

            #[test]
            #[cfg(feature = "std")]
            fn debug() {
                for value in <$typ>::MIN..=<$typ>::MAX {
                    let wrapped = $name::from(value);
                    let text = format!("{wrapped:?}");
                    match wrapped {
                        $( $name::Standard(v) => { let _ = stringify!($std); assert_eq!(format!("{v:?}"), text) } )?
                        _ => assert!(text.starts_with(wrapped.variant_name()), "{text}"),
                    }
                }
            }

            #[test]
            #[cfg(all(feature = "defmt", feature = "std"))]
            fn defmt() {
                // Derived impls can only be formatted via `export::fmt` (tag index + data)
                for value in <$typ>::MIN..=<$typ>::MAX {
                    let wrapped = $name::from(value);
                    let _ = defmt::export::fetch_bytes();
                    defmt::export::fmt(&wrapped);
                    let bytes = defmt::export::fetch_bytes();
                    // Variant names are interned format strings, never sent as runtime strings
                    let name = wrapped.variant_name().as_bytes();
                    assert!(!bytes.windows(name.len()).any(|w| w == name), "{wrapped:?}: {bytes:?}");
                    let is_standard = false $( || { let _ = stringify!($std); matches!(wrapped, $name::Standard(_)) } )?;
                    if !is_standard {
                        // tag + variant index, then the range type as a nested sequence:
                        // sequence tag, format index, value, terminator
                        let n = size_of::<$typ>();
                        assert_eq!(9 + n, bytes.len(), "{wrapped:?}: {bytes:?}");
                        assert_eq!(&value.to_le_bytes()[..], &bytes[7..7 + n], "{wrapped:?}: {bytes:?}");
                    }
                }
            }

            #[test]
            #[cfg(all(feature = "serde", feature = "std"))]
            fn serde() {
                for value in <$typ>::MIN..=<$typ>::MAX {
                    let wrapped = $name::from(value);
                    let json = serde_json::to_string(&wrapped).unwrap();
                    assert_eq!(value.to_string(), json);
                    assert_eq!(wrapped, serde_json::from_str(&json).unwrap());
                    if let $name::$else_variant(v) = wrapped {
                        assert_eq!(v, serde_json::from_str(&json).unwrap());
                    }
                }
                assert!(serde_json::from_str::<$else_ty>("\"x\"").is_err());
            }
        }
    };
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::ByteWrapper;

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
    use super::ByteWrapper;

    fn idx() -> u16 {
        defmt::export::fetch_string_index()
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
        use crate::uds2020::UdsServiceRequest::EcuReset;

        let _ = defmt::export::fetch_bytes();
        defmt::export::fmt(&EcuReset);
        let direct = defmt::export::fetch_bytes();

        let base = idx();
        defmt::Format::format(
            &ByteWrapper::Standard(EcuReset),
            defmt::export::make_formatter(),
        );
        let wrapped = defmt::export::fetch_bytes();
        let [a, b] = base.to_le_bytes();
        // "{}" index, then the same tag index + variant data as formatting `EcuReset` directly
        assert_eq!(wrapped[..2], [a, b]);
        assert_eq!(wrapped[4..], direct[2..]);
    }
}
