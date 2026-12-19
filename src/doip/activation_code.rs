enum_impls!(doip, ActivationCode, u8);
assert_display_hash!(ActivationCode, @"2282232336611129619");
bin_proto_wrapper_test!(doip, ActivationCode, ActivationCodeByte);

range_enum! {
    /// Any routing activation response code byte: either an [`ActivationCode`], or a value of one of its reserved or manufacturer specific ranges.
    pub enum ActivationCodeByte(u8) {
        /// A value defined by [`ActivationCode`]
        Standard(ActivationCode),
        /// Vehicle manufacturer specific: `0xE0..=0xFE`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificActivationCode) = 0xE0..=0xFE,
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range
        else IsoSaeReserved(IsoSaeReservedActivationCode),
    }
}
python_test!(
    doip,
    ActivationCode,
    DeniedUnknownSourceAddress,
    DeniedTcpSocketsFull
);

/// Used in Routing Activation Response for results from a Routing Activation
/// Request.
///
/// Used to understand the result of a Routing Activation Request to understand
/// which logical route to take.
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "display", derive(displaydoc::Display))]
#[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ActivationCode {
    /// Denied Unknown Source Address
    DeniedUnknownSourceAddress = 0x00,

    /// Denied TCP Sockets Full
    ///
    /// All TCP sockets of the entity are already registered and active.
    DeniedTcpSocketsFull = 0x01,

    /// Denied TCP Socket Already Connected
    ///
    /// The source address differs from the one already registered on this TCP socket.
    DeniedTcpSocketAlreadyConnected = 0x02,

    /// Denied Source Is Already Active
    ///
    /// The source address is already registered on a different TCP socket.
    DeniedSourceIsAlreadyActive = 0x03,

    /// Denied Missing Authentication
    DeniedMissingAuthentication = 0x04,

    /// Denied Rejected Confirmation
    DeniedRejectedConfirmation = 0x05,

    /// Denied Unsupported Routing `ActivationType`
    DeniedUnsupportedRoutingActivationType = 0x06,

    /// Denied Request Encrypted TLS Connection
    DeniedRequestEncryptedTlsConnection = 0x07,

    /// Successfully Activated
    SuccessfullyActivated = 0x10,

    /// Activated Confirmation Required
    ActivatedConfirmationRequired = 0x11,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_boundaries() {
        for (byte, kind) in [
            (0x0F, "reserved"),
            (0x10, "standard"),
            (0x11, "standard"),
            (0x12, "reserved"),
            (0xDF, "reserved"),
            (0xE0, "oem"),
            (0xFE, "oem"),
            (0xFF, "reserved"),
        ] {
            let actual = match ActivationCodeByte::from_raw(byte) {
                ActivationCodeByte::Standard(_) => "standard",
                ActivationCodeByte::VehicleManufacturerSpecific(_) => "oem",
                ActivationCodeByte::IsoSaeReserved(_) => "reserved",
            };
            assert_eq!(actual, kind, "{byte:#04X}");
        }
    }
}
