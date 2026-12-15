use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, LinkControlModeIdentifier, LinkControlModeIdentifierByte, display = @"14854938591726017062");
python_test!(uds, LinkControlModeIdentifier, Pc9600Baud, ProgrammingSetup);

/// `linkControlModeIdentifier` values: the fixed baud rates (and programming setup) used with
/// [`LinkControlType::VerifyModeTransitionWithFixedParameter`](crate::uds::LinkControlType::VerifyModeTransitionWithFixedParameter)
/// in a [`UdsCommand::LinkControl`](crate::uds::UdsCommand::LinkControl) request.
///
/// Defined in ISO 14229-1:2020 Annex B.3, Table B.1.
///
/// Values not listed here are covered by
/// [`LinkControlModeIdentifierByte::Extended`](crate::ByteWrapper::Extended):
/// `0x00`, `0x06..=0x0F`, `0x14..=0x1F` and `0x21..=0xFF` are reserved by ISO/SAE.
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
pub enum LinkControlModeIdentifier {
    /// PC baud rate 9.6 kBaud
    Pc9600Baud = 0x01,
    /// PC baud rate 19.2 kBaud
    Pc19200Baud = 0x02,
    /// PC baud rate 38.4 kBaud
    Pc38400Baud = 0x03,
    /// PC baud rate 57.6 kBaud
    Pc57600Baud = 0x04,
    /// PC baud rate 115.2 kBaud
    Pc115200Baud = 0x05,
    /// CAN baud rate 125 kBaud
    Can125000Baud = 0x10,
    /// CAN baud rate 250 kBaud
    Can250000Baud = 0x11,
    /// CAN baud rate 500 kBaud
    Can500000Baud = 0x12,
    /// CAN baud rate 1000 kBaud
    Can1000000Baud = 0x13,
    /// Programming setup (switch to the baud rate used for programming)
    ProgrammingSetup = 0x20,
}
