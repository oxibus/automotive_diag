enum_wrapper!(kwp2000, KwpCommand, KwpCommandByte);
python_test!(kwp2000, KwpCommand, StartDiagnosticSession, EcuReset);

/// KWP Command Service IDs.
///
/// Not every ECU implements every service. A positive response uses the request
/// SID plus `0x40` (e.g. `0x80` -> `0xC0`, `0x83` -> `0xC3`).
///
/// Note. This is not an exhaustive list of SIDs; values not listed here are
/// not covered (e.g. `0x84`, `0x87` and above).
#[repr(u8)]
#[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
#[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "iter", derive(strum::EnumIter))]
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum KwpCommand {
    /// Start or change ECU diagnostic session mode.
    StartDiagnosticSession = 0x10,
    /// Reset the ECU.
    EcuReset = 0x11,
    /// Reads freeze frame data stored with a DTC.
    ReadFreezeFrameData = 0x12,
    /// Reads the list of stored DTCs (codes only, without status information).
    ReadDiagnosticTroubleCodes = 0x13,
    /// Clears diagnostic information stored on the ECU.
    ClearDiagnosticInformation = 0x14,
    /// Reads the status of DTCs (by group) stored on the ECU.
    ReadStatusOfDiagnosticTroubleCodes = 0x17,
    /// Reads the DTCs whose status matches a requested status mask.
    ReadDiagnosticTroubleCodesByStatus = 0x18,
    /// Reads ECU identification data.
    ReadEcuIdentification = 0x1A,
    /// Ends the active diagnostic session.
    StopDiagnosticSession = 0x20,
    /// Reads data from the ECU using a local identifier.
    ReadDataByLocalIdentifier = 0x21,
    /// Reads data from the ECU using a common identifier.
    ReadDataByIdentifier = 0x22,
    /// Reads memory from the ECU by address.
    ReadMemoryByAddress = 0x23,
    /// Sets the communication data rates (e.g. baud rate).
    SetDataRates = 0x26,
    /// Security access functions.
    SecurityAccess = 0x27,
    /// Disables normal CAN message transmission from an ECU.
    DisableNormalMessageTransmission = 0x28,
    /// Enables normal CAN message transmission from an ECU.
    EnableNormalMessageTransmission = 0x29,
    /// Defines a local identifier whose content is composed at runtime.
    DynamicallyDefineLocalIdentifier = 0x2C,
    /// Writes data to the ECU using a common identifier.
    WriteDataByIdentifier = 0x2E,
    /// Controls an ECU input/output using a common identifier.
    InputOutputControlByCommonIdentifier = 0x2F,
    /// Controls an ECU input/output using a local identifier.
    InputOutputControlByLocalIdentifier = 0x30,
    /// Starts a ECU routine given a local identifier.
    StartRoutineByLocalIdentifier = 0x31,
    /// Stops a ECU routine given a local identifier.
    StopRoutineByLocalIdentifier = 0x32,
    /// requests results of an executed routine given a local identifier.
    RequestRoutineResultsByLocalIdentifier = 0x33,
    RequestDownload = 0x34,
    RequestUpload = 0x35,
    TransferData = 0x36,
    RequestTransferExit = 0x37,
    /// Starts an ECU routine given its memory address.
    StartRoutineByAddress = 0x38,
    /// Stops an ECU routine given its memory address.
    StopRoutineByAddress = 0x39,
    /// Requests results of an executed routine given its memory address.
    RequestRoutineResultsByAddress = 0x3A,
    WriteDataByLocalIdentifier = 0x3B,
    WriteMemoryByAddress = 0x3D,
    /// Tester present message.
    TesterPresent = 0x3E,
    /// Escape code, used to extend the service ID space. Positive response SID is `0xC0`.
    EscCode = 0x80,
    /// Starts communication with the ECU (e.g. K-line fast/slow init).
    StartCommunication = 0x81,
    /// Stops communication with the ECU.
    StopCommunication = 0x82,
    /// Reads or sets communication timing parameters. Positive response SID is `0xC3`.
    AccessTimingParameters = 0x83,
    ControlDtcSettings = 0x85,
    ResponseOnEvent = 0x86,
}
