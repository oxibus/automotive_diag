//! Format identifier bytes of ISO 14229-1 (memory addressing and data transfer services).

/// `addressAndLengthFormatIdentifier` (ALFID).
///
/// Used by `ReadMemoryByAddress` (0x23), `WriteMemoryByAddress` (0x3D), `RequestDownload` (0x34),
/// `RequestUpload` (0x35) and `DynamicallyDefineDataIdentifier` (0x2C, `defineByMemoryAddress`).
///
/// The high nibble is the length in bytes of the `memorySize` parameter, the low nibble is the
/// length in bytes of the `memoryAddress` parameter. Every byte value can be decoded.
/// ISO 14229-1 does not define the permitted lengths itself (they are ECU specific); a length of
/// zero is representable here, but is not meaningful for a request that needs that parameter.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "u8", into = "u8")
)]
pub struct AddressAndLengthFormatIdentifier(u8);

impl AddressAndLengthFormatIdentifier {
    /// Create from the memory address length and memory size length, both in bytes.
    /// Returns `None` if either does not fit in a nibble (greater than 15).
    #[must_use]
    pub const fn new(address_len: u8, size_len: u8) -> Option<Self> {
        if address_len > 0x0F || size_len > 0x0F {
            None
        } else {
            Some(Self((size_len << 4) | address_len))
        }
    }

    /// Length in bytes of the `memoryAddress` parameter (low nibble).
    #[must_use]
    pub const fn address_len(self) -> u8 {
        self.0 & 0x0F
    }

    /// Length in bytes of the `memorySize` parameter (high nibble).
    #[must_use]
    pub const fn size_len(self) -> u8 {
        self.0 >> 4
    }
}

impl From<u8> for AddressAndLengthFormatIdentifier {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<AddressAndLengthFormatIdentifier> for u8 {
    fn from(value: AddressAndLengthFormatIdentifier) -> Self {
        value.0
    }
}

/// `lengthFormatIdentifier`, sent in the positive response of `RequestDownload` (0x34),
/// `RequestUpload` (0x35) and `RequestFileTransfer` (0x38).
///
/// The high nibble is the length in bytes of the `maxNumberOfBlockLength` parameter that follows.
/// The low nibble is reserved by ISO 14229-1 and must be 0; it is preserved when decoding so that
/// every byte round-trips, and can be inspected with [`Self::reserved`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "u8", into = "u8")
)]
pub struct LengthFormatIdentifier(u8);

impl LengthFormatIdentifier {
    /// Create from the length in bytes of `maxNumberOfBlockLength`, with the reserved nibble set to 0.
    /// Returns `None` if the length does not fit in a nibble (greater than 15).
    #[must_use]
    pub const fn new(max_block_len_len: u8) -> Option<Self> {
        if max_block_len_len > 0x0F {
            None
        } else {
            Some(Self(max_block_len_len << 4))
        }
    }

    /// Length in bytes of the `maxNumberOfBlockLength` parameter (high nibble).
    #[must_use]
    pub const fn max_block_len_len(self) -> u8 {
        self.0 >> 4
    }

    /// The reserved low nibble, which must be 0 in a conforming message.
    #[must_use]
    pub const fn reserved(self) -> u8 {
        self.0 & 0x0F
    }
}

impl From<u8> for LengthFormatIdentifier {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<LengthFormatIdentifier> for u8 {
    fn from(value: LengthFormatIdentifier) -> Self {
        value.0
    }
}

/// `dataFormatIdentifier`, used by `RequestDownload` (0x34), `RequestUpload` (0x35) and
/// `RequestFileTransfer` (0x38).
///
/// The high nibble is the `compressionMethod`, the low nibble is the `encryptingMethod`.
/// The value 0 in a nibble means "no compression" / "no encryption"; all other values are
/// vehicle manufacturer specific. Every byte value can be decoded.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "bin-proto",
    derive(bin_proto::BitEncode, bin_proto::BitDecode)
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "u8", into = "u8")
)]
pub struct DataFormatIdentifier(u8);

impl DataFormatIdentifier {
    /// No compression and no encryption (0x00).
    pub const NONE: Self = Self(0x00);

    /// Create from the compression and encryption method nibbles.
    /// Returns `None` if either is greater than 15.
    #[must_use]
    pub const fn new(compression: u8, encryption: u8) -> Option<Self> {
        if compression > 0x0F || encryption > 0x0F {
            None
        } else {
            Some(Self((compression << 4) | encryption))
        }
    }

    /// `compressionMethod` (high nibble), 0 means no compression.
    #[must_use]
    pub const fn compression(self) -> u8 {
        self.0 >> 4
    }

    /// `encryptingMethod` (low nibble), 0 means no encryption.
    #[must_use]
    pub const fn encryption(self) -> u8 {
        self.0 & 0x0F
    }
}

impl From<u8> for DataFormatIdentifier {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<DataFormatIdentifier> for u8 {
    fn from(value: DataFormatIdentifier) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_all_bytes() {
        for b in 0..=u8::MAX {
            assert_eq!(u8::from(AddressAndLengthFormatIdentifier::from(b)), b);
            assert_eq!(u8::from(LengthFormatIdentifier::from(b)), b);
            assert_eq!(u8::from(DataFormatIdentifier::from(b)), b);
        }
    }

    #[test]
    #[cfg(feature = "serde")]
    fn serde_as_raw_byte() {
        let a = AddressAndLengthFormatIdentifier::from(0x24);
        assert_eq!(serde_json::to_string(&a).unwrap(), "36");
        assert_eq!(
            serde_json::from_str::<AddressAndLengthFormatIdentifier>("36").unwrap(),
            a
        );
        assert_eq!(
            serde_json::to_string(&LengthFormatIdentifier::from(0x20)).unwrap(),
            "32"
        );
        assert_eq!(
            serde_json::to_string(&DataFormatIdentifier::NONE).unwrap(),
            "0"
        );
    }

    #[test]
    #[cfg(feature = "bin-proto")]
    fn bin_proto_round_trip() {
        use bin_proto::{BigEndian, BitDecodeExt as _, BitEncodeExt as _};
        for b in 0..=u8::MAX {
            let mut buf = [0; 1];
            assert_eq!(
                AddressAndLengthFormatIdentifier::from(b)
                    .encode_bytes_buf::<BigEndian>(&mut buf)
                    .unwrap(),
                1
            );
            assert_eq!(buf[0], b);
            assert_eq!(
                LengthFormatIdentifier::decode_all_bytes::<BigEndian>(&[b]).unwrap(),
                LengthFormatIdentifier::from(b)
            );
            assert_eq!(
                DataFormatIdentifier::decode_all_bytes::<BigEndian>(&[b]).unwrap(),
                DataFormatIdentifier::from(b)
            );
        }
    }

    #[test]
    fn alfid() {
        let a = AddressAndLengthFormatIdentifier::new(4, 2).unwrap();
        assert_eq!(u8::from(a), 0x24);
        assert_eq!((a.address_len(), a.size_len()), (4, 2));
        let a = AddressAndLengthFormatIdentifier::from(0x13);
        assert_eq!((a.address_len(), a.size_len()), (3, 1));
        assert!(AddressAndLengthFormatIdentifier::new(15, 15).is_some());
        assert!(AddressAndLengthFormatIdentifier::new(16, 0).is_none());
        assert!(AddressAndLengthFormatIdentifier::new(0, 16).is_none());
        for b in 0..=u8::MAX {
            let a = AddressAndLengthFormatIdentifier::from(b);
            assert_eq!(
                AddressAndLengthFormatIdentifier::new(a.address_len(), a.size_len()),
                Some(a)
            );
        }
    }

    #[test]
    fn lfid() {
        let l = LengthFormatIdentifier::new(2).unwrap();
        assert_eq!(u8::from(l), 0x20);
        assert_eq!((l.max_block_len_len(), l.reserved()), (2, 0));
        let l = LengthFormatIdentifier::from(0x4F);
        assert_eq!((l.max_block_len_len(), l.reserved()), (4, 0xF));
        assert!(LengthFormatIdentifier::new(15).is_some());
        assert!(LengthFormatIdentifier::new(16).is_none());
    }

    #[test]
    fn dfid() {
        assert_eq!(u8::from(DataFormatIdentifier::NONE), 0);
        let d = DataFormatIdentifier::new(1, 2).unwrap();
        assert_eq!(u8::from(d), 0x12);
        assert_eq!((d.compression(), d.encryption()), (1, 2));
        assert_eq!(
            DataFormatIdentifier::new(0, 0),
            Some(DataFormatIdentifier::NONE)
        );
        assert!(DataFormatIdentifier::new(16, 0).is_none());
        assert!(DataFormatIdentifier::new(0, 16).is_none());
        for b in 0..=u8::MAX {
            let d = DataFormatIdentifier::from(b);
            assert_eq!(
                DataFormatIdentifier::new(d.compression(), d.encryption()),
                Some(d)
            );
        }
    }
}
