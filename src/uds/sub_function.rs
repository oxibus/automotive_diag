use crate::uds::SUPPRESS_POS_RSP_MSG_INDICATION_BIT;

/// Mask selecting the sub-function value (bits 6..0) of a sub-function byte,
/// ISO 14229-1:2020 9.2.2, Table 11.
pub const SUB_FUNCTION_VALUE_MASK: u8 = 0x7F;

/// A raw UDS `SubFunction` byte: bits 6..0 hold the sub-function value and bit 7 is the
/// `suppressPosRspMsgIndicationBit` (ISO 14229-1:2020 9.2.2, Table 11).
///
/// All 256 byte values are representable, so conversion from and to `u8` is lossless.
///
/// This type is only meaningful for services where [`UdsServiceRequest::has_sub_function`] is `true`.
/// `ResponseOnEvent` additionally uses bit 6 of the value as `storageState`, so for that service
/// the value returned by [`SubFunctionByte::value`] still contains that bit.
///
/// [`UdsServiceRequest::has_sub_function`]: crate::uds2020::UdsServiceRequest::has_sub_function
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "u8", into = "u8")
)]
pub struct SubFunctionByte(u8);

impl SubFunctionByte {
    /// Build a byte from a sub-function value (bits 6..0) and the suppress flag.
    ///
    /// Returns `None` if `value` does not fit in 7 bits (greater than `0x7F`).
    #[must_use]
    pub const fn new(value: u8, suppress_pos_rsp_msg: bool) -> Option<Self> {
        if value > SUB_FUNCTION_VALUE_MASK {
            return None;
        }
        Some(Self(value).with_suppress_pos_rsp_msg(suppress_pos_rsp_msg))
    }

    /// Wrap a raw byte as received on the wire.
    #[must_use]
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }

    /// The raw byte, including the suppress bit.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// The sub-function value (bits 6..0), with the suppress bit cleared.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0 & SUB_FUNCTION_VALUE_MASK
    }

    /// Whether the `suppressPosRspMsgIndicationBit` (bit 7) is set.
    #[must_use]
    pub const fn suppress_pos_rsp_msg(self) -> bool {
        self.0 & SUPPRESS_POS_RSP_MSG_INDICATION_BIT != 0
    }

    /// Return a copy with the `suppressPosRspMsgIndicationBit` set or cleared; the value bits
    /// are preserved.
    #[must_use]
    pub const fn with_suppress_pos_rsp_msg(self, suppress_pos_rsp_msg: bool) -> Self {
        if suppress_pos_rsp_msg {
            Self(self.0 | SUPPRESS_POS_RSP_MSG_INDICATION_BIT)
        } else {
            Self(self.0 & SUB_FUNCTION_VALUE_MASK)
        }
    }

    /// Convert the sub-function value (bits 6..0) into a typed enum, or `None` if the value is
    /// not defined by `T`.
    ///
    /// Only meaningful for UDS sub-function enums such as [`crate::uds::UdsSessionType`] or
    /// [`crate::uds::ResetType`]. Do not use it for full-byte parameters whose values may use
    /// bit 7 (e.g. data parameters such as [`crate::uds::ScalingType`], or KWP2000 enums), since
    /// bit 7 is stripped before the conversion.
    #[must_use]
    pub fn value_as<T: TryFrom<u8>>(self) -> Option<T> {
        T::try_from(self.value()).ok()
    }
}

impl From<u8> for SubFunctionByte {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<SubFunctionByte> for u8 {
    fn from(value: SubFunctionByte) -> Self {
        value.0
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx> bin_proto::BitEncode<E, Ctx> for SubFunctionByte
where
    E: bin_proto::Endianness,
{
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        <u8 as bin_proto::BitEncode<E, _>>::encode(&self.0, write, ctx, ())
    }
}

#[cfg(feature = "bin-proto")]
impl<E, Ctx> bin_proto::BitDecode<E, Ctx> for SubFunctionByte
where
    E: bin_proto::Endianness,
{
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self)
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for SubFunctionByte {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "SubFunctionByte({=u8})", self.0);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::uds::UdsSessionType;

    #[test]
    fn from_round_trip() {
        for v in 0x00_u8..=0xFF {
            let s = SubFunctionByte::from(v);
            assert_eq!(s, SubFunctionByte::from_raw(v));
            assert_eq!(s.raw(), v);
            assert_eq!(u8::from(s), v);
        }
    }

    #[test]
    fn value_and_suppress() {
        for v in 0x00_u8..=0xFF {
            let s = SubFunctionByte::from_raw(v);
            assert_eq!(s.value(), v & 0x7F);
            assert_eq!(s.suppress_pos_rsp_msg(), v & 0x80 != 0);
        }
    }

    #[test]
    fn new_all() {
        for value in 0x00_u8..=0xFF {
            for flag in [false, true] {
                let got = SubFunctionByte::new(value, flag);
                if value <= 0x7F {
                    let s = got.unwrap();
                    assert_eq!(s.raw(), value | if flag { 0x80 } else { 0 });
                    assert_eq!(s.value(), value);
                    assert_eq!(s.suppress_pos_rsp_msg(), flag);
                } else {
                    assert_eq!(got, None);
                }
            }
        }
    }

    #[test]
    fn boundaries() {
        assert_eq!(SubFunctionByte::new(0x7F, false).unwrap().raw(), 0x7F);
        assert_eq!(SubFunctionByte::new(0x7F, true).unwrap().raw(), 0xFF);
        assert_eq!(SubFunctionByte::new(0x80, false), None);
        let s = SubFunctionByte::from_raw(0x80);
        assert_eq!(s.value(), 0);
        assert!(s.suppress_pos_rsp_msg());
        let s = SubFunctionByte::from_raw(0xFF);
        assert_eq!(s.value(), 0x7F);
        assert!(s.suppress_pos_rsp_msg());
        assert_eq!(SUB_FUNCTION_VALUE_MASK, 0x7F);
    }

    #[test]
    fn with_suppress() {
        for v in 0x00_u8..=0xFF {
            let s = SubFunctionByte::from_raw(v);
            let set = s.with_suppress_pos_rsp_msg(true);
            let clear = s.with_suppress_pos_rsp_msg(false);
            assert_eq!(set.raw(), v | 0x80);
            assert_eq!(clear.raw(), v & 0x7F);
            assert_eq!(set.value(), s.value());
            assert_eq!(clear.value(), s.value());
        }
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(SubFunctionByte::default().raw(), 0x00);
    }

    #[test]
    fn value_as_enum() {
        assert_eq!(
            SubFunctionByte::from_raw(0x81).value_as::<UdsSessionType>(),
            Some(UdsSessionType::Default)
        );
        assert_eq!(
            SubFunctionByte::from_raw(0x03).value_as::<UdsSessionType>(),
            Some(UdsSessionType::Extended)
        );
        assert_eq!(
            SubFunctionByte::from_raw(0x7F).value_as::<UdsSessionType>(),
            None
        );
    }

    #[test]
    fn const_usage() {
        const B: SubFunctionByte = match SubFunctionByte::new(0x03, true) {
            Some(b) => b,
            None => panic!("value fits in 7 bits"),
        };
        const RAW: u8 = B.raw();
        const VALUE: u8 = B.value();
        const SUPPRESS: bool = B.suppress_pos_rsp_msg();
        const CLEARED: SubFunctionByte = B.with_suppress_pos_rsp_msg(false);
        assert_eq!(RAW, 0x83);
        assert_eq!(VALUE, 0x03);
        const { assert!(SUPPRESS) };
        assert_eq!(CLEARED.raw(), 0x03);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn serde_json() {
        assert_eq!(
            serde_json::to_string(&SubFunctionByte::from_raw(0x09)).unwrap(),
            "9"
        );
        assert_eq!(
            serde_json::to_string(&SubFunctionByte::from_raw(0x81)).unwrap(),
            "129"
        );
        assert_eq!(
            serde_json::from_str::<SubFunctionByte>("129").unwrap(),
            SubFunctionByte::from_raw(0x81)
        );
        for b in 0x00_u8..=0xFF {
            let s = SubFunctionByte::from_raw(b);
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(json, serde_json::to_string(&b).unwrap());
            assert_eq!(serde_json::from_str::<SubFunctionByte>(&json).unwrap(), s);
        }
    }

    #[test]
    #[cfg(feature = "bin-proto")]
    fn bin_proto_round_trip() {
        for byte in 0x00_u8..=0xFF {
            let mut buf = [0; 1];
            assert_eq!(
                1,
                bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                    &SubFunctionByte::from_raw(byte),
                    &mut buf,
                )
                .unwrap()
            );
            assert_eq!(byte, buf[0]);
            assert_eq!(
                SubFunctionByte::from_raw(byte),
                <SubFunctionByte as bin_proto::BitDecodeExt>::decode_all_bytes::<
                    bin_proto::BigEndian,
                >(&[byte])
                .unwrap()
            );
        }
    }

    /// Format with defmt and assert the exact emitted bytes: the interned format-string index
    /// (u16 LE, relative to `fetch_string_index()`) followed by the raw byte.
    #[test]
    #[cfg(feature = "defmt")]
    fn defmt_format() {
        let _ = defmt::export::fetch_bytes();
        let base = defmt::export::fetch_string_index();
        defmt::Format::format(
            &SubFunctionByte::from_raw(0x83),
            defmt::export::make_formatter(),
        );
        let got = defmt::export::fetch_bytes();
        assert_eq!(&got[..2], &base.to_le_bytes());
        assert_eq!(&got[2..], &[0x83]);
    }
}
