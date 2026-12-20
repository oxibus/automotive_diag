enum_wrapper!(obd2, Obd2Error, Obd2ErrorByte, display = @"9540862391533347310");
python_test!(obd2, Obd2Error, GeneralReject, FormatIncorrect);

/// OBD2 Error definitions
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
pub enum Obd2Error {
    /// ECU general reject
    GeneralReject = 0x10,
    /// Service is not supported
    ServiceNotSupported = 0x11,
    /// Sub-function (e.g. PID) is not supported
    SubFunctionNotSupported = 0x12,
    /// Request message format was incorrect
    FormatIncorrect = 0x13,
    /// Response would be too long for the transport
    ResponseTooLong = 0x14,
    /// Requested data was out of range
    OutOfRange = 0x31,
    /// ECU is busy, repeat the request
    BusyRepeatRequest = 0x21,
    /// ECU is busy, but will respond to the original request shortly
    BusyResponsePending = 0x78,
    /// Conditions are not correct to execute the request
    ConditionsNotCorrect = 0x22,
    /// Out of order request in a sequence of request
    RequestSequenceError = 0x24,
    /// Security access is denied
    SecurityAccessDenied = 0x33,
    /// Invalid security key
    InvalidKey = 0x35,
    /// Exceeded the maximum number of attempts at authentication
    ExceedAttempts = 0x36,
}

/// FIXME: `0x7E` and `0x7F` (UDS "not supported in active session") are not confirmed for OBD-II,
/// so they are only matched here instead of being constants above.
impl Obd2ErrorByte {
    /// Returns true if the error is one of the well-known "not supported" errors
    #[must_use]
    pub fn is_not_supported(self) -> bool {
        matches!(u8::from(self), 0x11 | 0x12 | 0x7E | 0x7F)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_not_supported() {
        for b in [0x11, 0x12, 0x7E, 0x7F] {
            assert!(Obd2ErrorByte::Extended(b).is_not_supported(), "{b:#04X}");
        }
        for e in [
            Obd2Error::ServiceNotSupported,
            Obd2Error::SubFunctionNotSupported,
        ] {
            assert!(Obd2ErrorByte::Standard(e).is_not_supported(), "{e:?}");
        }
        assert!(!Obd2ErrorByte::Standard(Obd2Error::ResponseTooLong).is_not_supported());
        assert!(!Obd2ErrorByte::Extended(0x13).is_not_supported());
        assert!(!Obd2ErrorByte::Standard(Obd2Error::GeneralReject).is_not_supported());
    }
}
