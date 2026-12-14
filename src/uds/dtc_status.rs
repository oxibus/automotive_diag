/// Generate the non-flag impls shared by the byte-sized `bitflags` masks: `From<u8>` /
/// `From<Self> for u8` (all 256 values are representable, bits are retained), `bin-proto`
/// encode/decode, and `defmt::Format`.
macro_rules! byte_mask_impls {
    ($name:ident) => {
        impl From<u8> for $name {
            fn from(value: u8) -> Self {
                Self::from_bits_retain(value)
            }
        }

        impl From<$name> for u8 {
            fn from(value: $name) -> Self {
                value.bits()
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E, Ctx> bin_proto::BitEncode<E, Ctx> for $name
        where
            E: bin_proto::Endianness,
        {
            fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
            where
                W: bin_proto::BitWrite + ?Sized,
            {
                <u8 as bin_proto::BitEncode<E, _>>::encode(&self.bits(), write, ctx, ())
            }
        }

        #[cfg(feature = "bin-proto")]
        impl<E, Ctx> bin_proto::BitDecode<E, Ctx> for $name
        where
            E: bin_proto::Endianness,
        {
            fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
            where
                R: bin_proto::BitRead + ?Sized,
            {
                <u8 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ())
                    .map(Self::from_bits_retain)
            }
        }

        #[cfg(feature = "defmt")]
        impl defmt::Format for $name {
            fn format(&self, f: defmt::Formatter) {
                defmt::write!(f, "{}({=u8})", stringify!($name), self.bits());
            }
        }
    };
}

bitflags::bitflags! {
    /// DTC status byte (`DTCStatusMask` / `statusOfDTC`), ISO 14229-1:2020 Annex D.2.
    #[repr(transparent)]
    #[derive(Debug, Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[cfg_attr(
        feature = "serde",
        derive(serde::Serialize, serde::Deserialize),
        serde(from = "u8", into = "u8")
    )]
    pub struct DtcStatusMask: u8 {
        /// Bit 0: `testFailed`.
        const TEST_FAILED = 0x01;
        /// Bit 1: `testFailedThisOperationCycle`.
        const TEST_FAILED_THIS_OPERATION_CYCLE = 0x02;
        /// Bit 2: `pendingDTC`.
        const PENDING_DTC = 0x04;
        /// Bit 3: `confirmedDTC`.
        const CONFIRMED_DTC = 0x08;
        /// Bit 4: `testNotCompletedSinceLastClear`.
        const TEST_NOT_COMPLETED_SINCE_LAST_CLEAR = 0x10;
        /// Bit 5: `testFailedSinceLastClear`.
        const TEST_FAILED_SINCE_LAST_CLEAR = 0x20;
        /// Bit 6: `testNotCompletedThisOperationCycle`.
        const TEST_NOT_COMPLETED_THIS_OPERATION_CYCLE = 0x40;
        /// Bit 7: `warningIndicatorRequested`.
        const WARNING_INDICATOR_REQUESTED = 0x80;
    }
}

byte_mask_impls!(DtcStatusMask);

bitflags::bitflags! {
    /// `DTCSeverityMask` / `DTCSeverity` byte, ISO 14229-1:2020 Annex D.3
    /// (severity bits 7..5, Table D.12; GTR DTC class bits 4..0, Table D.13).
    #[repr(transparent)]
    #[derive(Debug, Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[cfg_attr(
        feature = "serde",
        derive(serde::Serialize, serde::Deserialize),
        serde(from = "u8", into = "u8")
    )]
    pub struct DtcSeverityMask: u8 {
        /// Bit 5: `maintenanceOnly`.
        const MAINTENANCE_ONLY = 0x20;
        /// Bit 6: `checkAtNextHalt`.
        const CHECK_AT_NEXT_HALT = 0x40;
        /// Bit 7: `checkImmediately`.
        const CHECK_IMMEDIATELY = 0x80;
        /// GTR DTC class 0 (unclassified).
        const DTC_CLASS_0 = 0x01;
        /// GTR DTC class 1 (module B class A).
        const DTC_CLASS_1 = 0x02;
        /// GTR DTC class 2 (class B1).
        const DTC_CLASS_2 = 0x04;
        /// GTR DTC class 3 (class B2).
        const DTC_CLASS_3 = 0x08;
        /// GTR DTC class 4 (class C).
        const DTC_CLASS_4 = 0x10;
    }
}

impl DtcSeverityMask {
    /// Severity bits 7..5.
    pub const SEVERITY_BITS: Self = Self::from_bits_retain(0xE0);
    /// GTR DTC class bits 4..0.
    pub const CLASS_BITS: Self = Self::from_bits_retain(0x1F);
}

byte_mask_impls!(DtcSeverityMask);

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn status_golden_values() {
        assert_eq!(DtcStatusMask::TEST_FAILED.bits(), 0x01);
        assert_eq!(DtcStatusMask::TEST_FAILED_THIS_OPERATION_CYCLE.bits(), 0x02);
        assert_eq!(DtcStatusMask::PENDING_DTC.bits(), 0x04);
        assert_eq!(DtcStatusMask::CONFIRMED_DTC.bits(), 0x08);
        assert_eq!(
            DtcStatusMask::TEST_NOT_COMPLETED_SINCE_LAST_CLEAR.bits(),
            0x10
        );
        assert_eq!(DtcStatusMask::TEST_FAILED_SINCE_LAST_CLEAR.bits(), 0x20);
        assert_eq!(
            DtcStatusMask::TEST_NOT_COMPLETED_THIS_OPERATION_CYCLE.bits(),
            0x40
        );
        assert_eq!(DtcStatusMask::WARNING_INDICATOR_REQUESTED.bits(), 0x80);
        assert_eq!(DtcStatusMask::all().bits(), 0xFF);
        assert_eq!(DtcStatusMask::default(), DtcStatusMask::empty());
    }

    #[test]
    fn severity_golden_values() {
        assert_eq!(DtcSeverityMask::MAINTENANCE_ONLY.bits(), 0x20);
        assert_eq!(DtcSeverityMask::CHECK_AT_NEXT_HALT.bits(), 0x40);
        assert_eq!(DtcSeverityMask::CHECK_IMMEDIATELY.bits(), 0x80);
        assert_eq!(DtcSeverityMask::DTC_CLASS_0.bits(), 0x01);
        assert_eq!(DtcSeverityMask::DTC_CLASS_1.bits(), 0x02);
        assert_eq!(DtcSeverityMask::DTC_CLASS_2.bits(), 0x04);
        assert_eq!(DtcSeverityMask::DTC_CLASS_3.bits(), 0x08);
        assert_eq!(DtcSeverityMask::DTC_CLASS_4.bits(), 0x10);
        assert_eq!(DtcSeverityMask::SEVERITY_BITS.bits(), 0xE0);
        assert_eq!(DtcSeverityMask::CLASS_BITS.bits(), 0x1F);
        assert_eq!(
            DtcSeverityMask::SEVERITY_BITS | DtcSeverityMask::CLASS_BITS,
            DtcSeverityMask::all()
        );
        assert_eq!(DtcSeverityMask::all().bits(), 0xFF);
    }

    #[test]
    fn from_round_trip() {
        for v in 0x00_u8..=0xFF {
            let s = DtcStatusMask::from(v);
            assert_eq!(s, DtcStatusMask::from_bits_retain(v));
            assert_eq!(s.bits(), v);
            assert_eq!(u8::from(s), v);

            let c = DtcSeverityMask::from(v);
            assert_eq!(c, DtcSeverityMask::from_bits_retain(v));
            assert_eq!(c.bits(), v);
            assert_eq!(u8::from(c), v);
        }
    }

    #[test]
    #[cfg(feature = "std")]
    fn debug_format() {
        assert_eq!(
            format!(
                "{:?}",
                DtcStatusMask::TEST_FAILED | DtcStatusMask::CONFIRMED_DTC
            ),
            "DtcStatusMask(TEST_FAILED | CONFIRMED_DTC)"
        );
        assert_eq!(
            format!("{:?}", DtcStatusMask::empty()),
            "DtcStatusMask(0x0)"
        );
        assert_eq!(
            format!(
                "{:?}",
                DtcSeverityMask::CHECK_IMMEDIATELY | DtcSeverityMask::DTC_CLASS_4
            ),
            "DtcSeverityMask(CHECK_IMMEDIATELY | DTC_CLASS_4)"
        );
    }

    #[test]
    #[cfg(feature = "serde")]
    fn serde_json() {
        assert_eq!(
            serde_json::to_string(&DtcStatusMask::from_bits_retain(0x09)).unwrap(),
            "9"
        );
        assert_eq!(
            serde_json::from_str::<DtcStatusMask>("9").unwrap(),
            DtcStatusMask::from_bits_retain(0x09)
        );
        assert_eq!(
            serde_json::to_string(&DtcSeverityMask::from_bits_retain(0xE0)).unwrap(),
            "224"
        );
        for b in 0x00_u8..=0xFF {
            let s = DtcStatusMask::from_bits_retain(b);
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(json, serde_json::to_string(&b).unwrap());
            assert_eq!(serde_json::from_str::<DtcStatusMask>(&json).unwrap(), s);

            let c = DtcSeverityMask::from_bits_retain(b);
            let json = serde_json::to_string(&c).unwrap();
            assert_eq!(json, serde_json::to_string(&b).unwrap());
            assert_eq!(serde_json::from_str::<DtcSeverityMask>(&json).unwrap(), c);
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
                    &DtcStatusMask::from_bits_retain(byte),
                    &mut buf,
                )
                .unwrap()
            );
            assert_eq!(byte, buf[0]);
            assert_eq!(
                DtcStatusMask::from_bits_retain(byte),
                <DtcStatusMask as bin_proto::BitDecodeExt>::decode_all_bytes::<
                    bin_proto::BigEndian,
                >(&[byte])
                .unwrap()
            );

            let mut buf = [0; 1];
            assert_eq!(
                1,
                bin_proto::BitEncodeExt::encode_bytes_buf::<bin_proto::BigEndian>(
                    &DtcSeverityMask::from_bits_retain(byte),
                    &mut buf,
                )
                .unwrap()
            );
            assert_eq!(byte, buf[0]);
            assert_eq!(
                DtcSeverityMask::from_bits_retain(byte),
                <DtcSeverityMask as bin_proto::BitDecodeExt>::decode_all_bytes::<
                    bin_proto::BigEndian,
                >(&[byte])
                .unwrap()
            );
        }
    }

    /// Format `v` with defmt and assert the exact emitted bytes: format-string index, nested
    /// `{=str}` index, name length (u32 LE), name, and the mask byte. Interned indices are
    /// checked relative to `defmt::export::fetch_string_index()` read before formatting.
    /// See <https://github.com/knurling-rs/defmt/issues/963>
    #[cfg(feature = "defmt")]
    fn defmt_layout<T: defmt::Format>(v: &T, name: &[u8], bits: u8) {
        let _ = defmt::export::fetch_bytes();
        let base = defmt::export::fetch_string_index();
        defmt::Format::format(v, defmt::export::make_formatter());
        let got = defmt::export::fetch_bytes();
        // "{}({=u8})" index, str-arg index, u32 LE length, name bytes, mask byte
        assert_eq!(&got[..2], &base.to_le_bytes());
        assert_eq!(&got[2..4], &(base + 1).to_le_bytes());
        assert_eq!(
            &got[4..8],
            &u32::try_from(name.len()).unwrap().to_le_bytes()
        );
        assert_eq!(&got[8..8 + name.len()], name);
        assert_eq!(&got[8 + name.len()..], &[bits]);
    }

    #[test]
    #[cfg(feature = "defmt")]
    fn defmt_format() {
        defmt_layout(
            &DtcStatusMask::from_bits_retain(0x09),
            b"DtcStatusMask",
            0x09,
        );
        defmt_layout(
            &(DtcSeverityMask::CHECK_IMMEDIATELY | DtcSeverityMask::DTC_CLASS_4),
            b"DtcSeverityMask",
            0x90,
        );
    }
}
