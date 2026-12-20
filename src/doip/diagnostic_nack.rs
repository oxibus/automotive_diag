enum_wrapper!(doip, DiagnosticNackCode, DiagnosticNackCodeByte, display = @"11490527767316528326");
python_test!(
    doip,
    DiagnosticNackCode,
    InvalidSourceAddress,
    UnknownTargetAddress
);

/// Available negative acknowledgement codes for `DiagnosticMessageNack`.
///
/// Negative acknowledgement codes from the result of a sent `DiagnosticMessage`.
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
pub enum DiagnosticNackCode {
    /// Invalid Source Address
    InvalidSourceAddress = 0x02,

    /// Unknown Target Address
    UnknownTargetAddress = 0x03,

    /// Diagnostic Message Too Large
    DiagnosticMessageTooLarge = 0x04,

    /// Out Of Memory
    OutOfMemory = 0x05,

    /// Target Unreachable
    TargetUnreachable = 0x06,

    /// Unknown Network
    UnknownNetwork = 0x07,

    /// Transport Protocol Error
    TransportProtocolError = 0x08,

    /// Target Busy
    ///
    /// Added in ISO 13400-2:2025: the target is a single-client node that is busy with another
    /// request.
    TargetBusy = 0x09,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_boundaries() {
        for (byte, standard) in [(0x01, false), (0x02, true), (0x09, true), (0x0A, false)] {
            assert_eq!(
                matches!(
                    DiagnosticNackCodeByte::from(byte),
                    DiagnosticNackCodeByte::Standard(_)
                ),
                standard,
                "{byte:#04X}"
            );
        }
    }
}
