use crate::utils::{
    assert_display_hash, bin_proto_wrapper_test, enum_impls, python_test, range_enum,
};

enum_impls!(doip, ActivationCode, u8);
assert_display_hash!(ActivationCode, @"2282232336611129619");
bin_proto_wrapper_test!(doip, ActivationCode, ActivationCodeByte);

range_enum! {
    /// Any routing activation response code byte: either an [`ActivationCode`], or a value of one of its reserved or manufacturer specific ranges.
    pub enum ActivationCodeByte(u8) {
        /// A value defined by [`ActivationCode`]
        Standard(ActivationCode),
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range
        else IsoSaeReserved(IsoSaeReservedActivationCode),
        /// Vehicle manufacturer specific: `0xE0..=0xFE`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificActivationCode) = 0xE0..=0xFE,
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
    DeniedTcpSocketsFull = 0x01,

    /// Denied TCP Socket Already Connected
    DeniedTcpSocketAlreadyConnected = 0x02,

    /// Denied Source Is Already Active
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
