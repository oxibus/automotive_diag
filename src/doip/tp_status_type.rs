enum_wrapper!(doip, TpStatusType, TpStatusTypeByte, display = @"8151193993227054157");
python_test!(doip, TpStatusType, Tx, Rx);

/// The transport protocol (ISO 14229-2) event reported by a transport protocol status message
/// ([`PayloadType::TransportProtocolStatus`](super::PayloadType::TransportProtocolStatus)), which
/// a `DoIP` gateway sends for a request it forwards to a vehicle sub-network.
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
pub enum TpStatusType {
    /// Transmission confirmation
    Tx = 0x01,

    /// Reception indication
    Rx = 0x02,

    /// Start of message indication
    StartOfMessage = 0x03,
}
