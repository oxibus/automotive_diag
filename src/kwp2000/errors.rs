enum_wrapper!(kwp2000, KwpError, KwpErrorByte);
python_test!(kwp2000, KwpError, GeneralReject, ServiceNotSupported);

/// KWP2000 Error definitions
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum KwpError {
    /// ECU rejected the request for unknown reason
    GeneralReject = 0x10,
    /// ECU Does not support the requested service
    ServiceNotSupported = 0x11,
    /// ECU does not support arguments provided, or message format is incorrect
    SubFunctionNotSupportedInvalidFormat = 0x12,
    /// ECU is too busy to perform the request
    BusyRepeatRequest = 0x21,
    /// ECU prerequisite conditions are not met
    ConditionsNotCorrectRequestSequenceError = 0x22,
    /// Requested results of a routine that is not completed.
    RoutineNotComplete = 0x23,
    /// The request message contains data which is out of range
    RequestOutOfRange = 0x31,
    /// Security access is denied
    SecurityAccessDenied = 0x33,
    /// Invalid key provided to the ECU
    InvalidKey = 0x35,
    /// Exceeded the number of incorrect security access attempts
    ExceedNumberOfAttempts = 0x36,
    /// Time period for requesting a new seed not expired
    RequiredTimeDelayNotExpired = 0x37,
    /// ECU fault prevents data download
    DownloadNotAccepted = 0x40,
    /// Download type is not valid
    ImproperDownloadType = 0x41,
    /// Download address is not valid
    CannotDownloadToSpecifiedAddress = 0x42,
    /// Download byte count is not valid
    CannotDownloadNumberOfBytesRequested = 0x43,
    /// ECU fault prevents data upload
    UploadNotAccepted = 0x50,
    /// Upload type is not valid
    ImproperUploadType = 0x51,
    /// Upload address is not valid
    CannotUploadFromSpecifiedAddress = 0x52,
    /// Upload byte count is not valid
    CannotUploadNumberOfBytesRequested = 0x53,
    /// ECU fault has stopped the transfer of data
    TransferSuspended = 0x71,
    /// ECU aborted the data transfer
    TransferAborted = 0x72,
    /// Block transfer address is not valid
    IllegalAddressInBlockTransfer = 0x74,
    /// Block transfer byte count is not valid
    IllegalByteCountInBlockTransfer = 0x75,
    /// Block transfer type is not valid
    IllegalBlockTransferType = 0x76,
    /// Checksum of the transferred block data does not match
    BlockTransferDataChecksumError = 0x77,
    /// The ECU has accepted the request, but cannot reply right now
    RequestCorrectlyReceivedResponsePending = 0x78,
    /// Byte count of a block transfer does not match the expected count
    IncorrectByteCountDuringBlockTransfer = 0x79,
    /// Requested service is not supported in the current diagnostic session mode
    ///
    /// Some sources name this code `subFunctionNotSupportedInActiveDiagnosticSession`.
    ServiceNotSupportedInActiveSession = 0x80,
    /// Data decompression failed
    DataDecompressionFailed = 0x9A,
    /// Data decryption failed
    DataDecryptionFailed = 0x9B,
    /// Sent by a gateway ECU. The requested ECU behind the gateway is not responding
    EcuNotResponding = 0xA0,
    /// Sent by a gateway ECU. The requested ECU address is unknown
    EcuAddressUnknown = 0xA1,
}
