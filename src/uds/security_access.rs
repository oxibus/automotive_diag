//! Provides methods for security seed/key access to the ECU in order to unlock functions which
//! are considered secure such as writing or reading to specific memory regions on the ECU
//!
//! [`SecurityOperation`] defines the default seed/key pair (0x01/0x02);
//! [`SecurityOperationByte`] covers every `securityAccessType` value.

enum_impls!(uds, SecurityOperation, u8);
bin_proto_wrapper_test!(uds, SecurityOperation, SecurityOperationByte);

range_enum! {
    /// Any `securityAccessType` byte: either a [`SecurityOperation`], or a value of one of its
    /// reserved or specific ranges (ISO 14229-1:2020 9.4.2, `securityAccessType` parameter
    /// definition).
    ///
    /// Odd values are `requestSeed`, even values are `sendKey`; a `requestSeed` and the following
    /// `sendKey` form one security level, see [`Self::is_request_seed`] and
    /// [`Self::security_level`].
    pub enum SecurityOperationByte(u8) {
        /// A value defined by [`SecurityOperation`]
        Standard(SecurityOperation),
        /// Further ISO-defined security levels: odd `0x03..=0x41` are `requestSeed`,
        /// even `0x04..=0x42` are `sendKey`
        Level(SecurityAccessLevel) = 0x03..=0x42,
        /// Pyrotechnic security (ISO 26021-2): `0x5F` is `requestSeed`, `0x60` is `sendKey`
        Pyrotechnic(PyrotechnicSecurityAccess) = 0x5F..=0x60,
        /// System supplier specific: `0x61..=0x7E`, odd values are `requestSeed`,
        /// even values are `sendKey`
        SystemSupplierSpecific(SystemSupplierSpecificSecurityAccess) = 0x61..=0x7E,
        /// Reserved by ISO/SAE: `0x00`, `0x43..=0x5E`, and `0x7F`.
        ///
        /// Also holds `0x80..=0xFF`, which are not valid sub-function values (bit 7 is the
        /// suppressPosRspMsgIndicationBit; use `SubFunctionByte::value()` first).
        else IsoSaeReserved(IsoSaeReservedSecurityAccess),
    }
}

impl SecurityOperationByte {
    /// Returns `true` for a `requestSeed` value: odd, and not ISO/SAE reserved.
    #[must_use]
    pub const fn is_request_seed(self) -> bool {
        !matches!(self, Self::IsoSaeReserved(_)) && self.get() % 2 == 1
    }

    /// Returns `true` for a `sendKey` value: even, and not ISO/SAE reserved.
    #[must_use]
    pub const fn is_send_key(self) -> bool {
        !matches!(self, Self::IsoSaeReserved(_)) && self.get() % 2 == 0
    }

    /// The security level (1-based index of the `requestSeed`/`sendKey` pair, so that
    /// `0x01`/`0x02` is level 1, `0x03`/`0x04` is level 2), or `None` if ISO/SAE reserved.
    #[must_use]
    pub const fn security_level(self) -> Option<u8> {
        match self {
            Self::IsoSaeReserved(_) => None,
            // (v + 1) / 2 without overflow: all non-reserved values are below 0x7F
            _ => Some(self.get().div_ceil(2)),
        }
    }
}
python_test!(uds, SecurityOperation, RequestSeed, SendKey);

/// Security operation request
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum SecurityOperation {
    /// Asks the ECU for a security seed
    RequestSeed = 0x01,
    /// Sends the computed key to the ECU
    SendKey = 0x02,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification() {
        use SecurityOperationByte as B;
        assert!(matches!(B::from(0x00), B::IsoSaeReserved(_)));
        assert_eq!(B::from(0x01), B::Standard(SecurityOperation::RequestSeed));
        assert_eq!(B::from(0x02), B::Standard(SecurityOperation::SendKey));
        assert!(matches!(B::from(0x03), B::Level(_)));
        assert!(matches!(B::from(0x42), B::Level(_)));
        assert!(matches!(B::from(0x43), B::IsoSaeReserved(_)));
        assert!(matches!(B::from(0x5E), B::IsoSaeReserved(_)));
        assert!(matches!(B::from(0x5F), B::Pyrotechnic(_)));
        assert!(matches!(B::from(0x60), B::Pyrotechnic(_)));
        assert!(matches!(B::from(0x61), B::SystemSupplierSpecific(_)));
        assert!(matches!(B::from(0x7E), B::SystemSupplierSpecific(_)));
        assert!(matches!(B::from(0x7F), B::IsoSaeReserved(_)));
        assert!(matches!(B::from(0xFF), B::IsoSaeReserved(_)));
    }

    #[test]
    fn helpers() {
        for v in 0..=0xFF_u8 {
            let b = SecurityOperationByte::from(v);
            let reserved = matches!(v, 0x00 | 0x43..=0x5E | 0x7F..=0xFF);
            assert_eq!(b.is_request_seed(), !reserved && v % 2 == 1, "{v:#04X}");
            assert_eq!(b.is_send_key(), !reserved && v % 2 == 0, "{v:#04X}");
            assert_eq!(b.security_level().is_none(), reserved, "{v:#04X}");
        }
        let level = |v: u8| SecurityOperationByte::from(v).security_level();
        assert_eq!(level(0x01), Some(1));
        assert_eq!(level(0x02), Some(1));
        assert_eq!(level(0x03), Some(2));
        assert_eq!(level(0x41), Some(0x21));
        assert_eq!(level(0x42), Some(0x21));
        assert_eq!(level(0x5F), Some(0x30));
        assert_eq!(level(0x60), Some(0x30));
        assert_eq!(level(0x7E), Some(0x3F));
    }
}
