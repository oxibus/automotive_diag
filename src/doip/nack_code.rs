enum_wrapper!(doip, NackCode, NackCodeByte, display = @"17825701516380318939");
python_test!(doip, NackCode, IncorrectPatternFormat, UnknownPayloadType);

/// Used in `GenericNack`, `NackCode` provides the possible errors causing the NACK.
///
/// Used to understand the result of a `DoIP` packet.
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
pub enum NackCode {
    /// Incorrect Pattern Format
    IncorrectPatternFormat = 0x00,

    /// Unknown Payload Type
    UnknownPayloadType = 0x01,

    /// Message Too Large
    MessageTooLarge = 0x02,

    /// Out Of Memory
    OutOfMemory = 0x03,

    /// Invalid Payload Length
    InvalidPayloadLength = 0x04,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_boundaries() {
        for (byte, standard) in [(0x04, true), (0x05, false), (0xFF, false)] {
            assert_eq!(
                matches!(NackCodeByte::from(byte), NackCodeByte::Standard(_)),
                standard,
                "{byte:#04X}"
            );
        }
    }
}
