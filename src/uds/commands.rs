use crate::utils::{enum_wrapper, python_test};

/// Negative response service identifier (`A_NR_SI`), ISO 14229-1:2020 8.5 and Table 2.
pub const NEGATIVE_RESPONSE_SID: u8 = 0x7F;

/// Offset (SI bit 6) added to a request service identifier to form its positive response
/// identifier, ISO 14229-1:2020 8.4 (Table 2, NOTE).
/// (Periodic responses of `ReadDataByPeriodicIdentifier` are the documented exception.)
pub const POSITIVE_RESPONSE_SID_OFFSET: u8 = 0x40;

/// `suppressPosRspMsgIndicationBit` (bit 7 of the sub-function byte),
/// ISO 14229-1:2020 9.2.2, Table 11.
pub const SUPPRESS_POS_RSP_MSG_INDICATION_BIT: u8 = 0x80;

// The display constant ensures we do not accidentally change doc strings below.
// We treat them as display strings too, so a change to the first line of the doc str is a code change.
// Use `just bless` to update the expected value.
enum_wrapper!(uds, UdsCommand, UdsCommandByte, display = @"613683437310915698");
python_test!(uds, UdsCommand, DiagnosticSessionControl, ECUReset);

/// UDS Command Service IDs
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
pub enum UdsCommand {
    /// The client requests to control a diagnostic session with a server(s).
    ///
    /// See also [`crate::uds::UdsSessionType`].
    DiagnosticSessionControl = 0x10,
    /// The client forces the server(s) to perform a reset.
    ///
    /// See also [`crate::uds::ResetType`].
    ECUReset = 0x11,
    /// The client requests to unlock a secured server(s).
    ///
    /// See also [`crate::uds::SecurityOperation`].
    SecurityAccess = 0x27,
    /// The client controls the setting of communication parameters in the server (e.g. communication baud-rate).
    ///
    /// See also [`crate::uds::CommunicationLevel`].
    CommunicationControl = 0x28,
    /// The client indicates to the server(s) that it is still present.
    TesterPresent = 0x3E,
    /// The client requests to access the server(s) with a specific access mode.
    ///
    /// See also [`crate::uds::AuthenticationSubFunction`].
    Authentication = 0x29,
    /// The client requests to read or modify the timing parameters of the server(s).
    ///
    /// Defined in ISO 14229-1:2006 and ISO 14229-1:2013, removed from the 2020 edition.
    ///
    /// See also [`crate::uds::TimingParameterAccessType`].
    AccessTimingParameter = 0x83,
    /// The client uses this service to perform data transmission with an extended data link security.
    SecuredDataTransmission = 0x84,
    /// The client controls the setting of DTCs in the server.
    ///
    /// See also [`crate::uds::DtcSettingType`].
    ControlDTCSetting = 0x85,
    /// The client requests to set up and/or control an event mechanism in the server.
    ResponseOnEvent = 0x86,
    /// The client requests control of the communication baud-rate.
    ///
    /// See also [`crate::uds::LinkControlType`].
    LinkControl = 0x87,
    /// The client requests to read the current value of a record identified by a provided dataIdentifier.
    ReadDataByIdentifier = 0x22,
    /// The client requests to read the current value of the provided memory range.
    ReadMemoryByAddress = 0x23,
    /// The client requests to read the scaling information of a record identified by a provided dataIdentifier.
    ReadScalingDataByIdentifier = 0x24,
    /// The client requests to schedule data in the server for periodic transmission.
    ///
    /// See also [`crate::uds::PeriodicTransmissionMode`].
    ReadDataByPeriodicIdentifier = 0x2A,
    /// The client requests to dynamically define data identifiers that may subsequently be read by the `ReadDataByIdentifier` service.
    ///
    /// See also [`UdsCommand::ReadDataByIdentifier`] and [`crate::uds::DataDefinitionType`].
    DynamicallyDefineDataIdentifier = 0x2C,
    /// The client requests to write a record specified by a provided dataIdentifier.
    WriteDataByIdentifier = 0x2E,
    /// The client requests to overwrite a provided memory range.
    WriteMemoryByAddress = 0x3D,
    /// Allows the client to clear diagnostic information from the server (including DTCs, captured data, etc.).
    ClearDiagnosticInformation = 0x14,
    /// Allows the client to request diagnostic information from the server (including DTCs, captured data, etc.).
    ///
    /// See also [`crate::uds::DtcSubFunction`].
    ReadDTCInformation = 0x19,
    /// The client requests the control of an input/output specific to the server.
    ///
    /// See also [`crate::uds::InputOutputControlParameter`].
    InputOutputControlByIdentifier = 0x2F,
    /// The client requests to start, stop a routine in the server(s) or requests the routine results.
    ///
    /// See also [`crate::uds::RoutineControlType`].
    RoutineControl = 0x31,
    /// The client requests the negotiation of a data transfer from the client to the server.
    RequestDownload = 0x34,
    /// The client requests the negotiation of a data transfer from the server to the client.
    RequestUpload = 0x35,
    /// The client transmits data to the server (download) or requests data from the server (upload).
    TransferData = 0x36,
    /// The client requests the termination of a data transfer.
    RequestTransferExit = 0x37,
    /// The client requests the negotiation of a file transfer between server and client.
    ///
    /// See also [`crate::uds::FileTransferMode`].
    RequestFileTransfer = 0x38,
}

impl UdsCommand {
    /// Positive response service identifier for this request (`SID | 0x40`),
    /// ISO 14229-1:2020 8.4.
    #[must_use]
    pub const fn positive_response_sid(self) -> u8 {
        self.to_repr() | POSITIVE_RESPONSE_SID_OFFSET
    }

    /// The request service whose positive response service identifier is `sid`, i.e. the reverse
    /// of [`Self::positive_response_sid`]. Returns `None` if `sid` is not a positive response
    /// (bit `0x40` clear, which includes all request SIDs) or does not belong to a known service.
    /// The negative response SID (`0x7F`) also returns `None`.
    #[must_use]
    pub const fn from_positive_response_sid(sid: u8) -> Option<Self> {
        if sid & POSITIVE_RESPONSE_SID_OFFSET == 0 {
            return None;
        }
        Self::from_repr(sid & !POSITIVE_RESPONSE_SID_OFFSET)
    }

    /// Returns `true` if requests of this service carry a `SubFunction` parameter, i.e. bit 7 of
    /// the byte after the SID is the `suppressPosRspMsgIndicationBit` and bits 6..0 hold the
    /// sub-function value (ISO 14229-1:2020 9.2.2, Table 11).
    ///
    /// For services that return `false`, the byte after the SID (if any) is ordinary data and
    /// must not be split into a suppress bit and a value. Examples are the `transmissionMode` of
    /// `ReadDataByPeriodicIdentifier`, the `inputOutputControlParameter` of
    /// `InputOutputControlByIdentifier`, or the first byte of a `dataIdentifier`.
    ///
    /// Notes:
    /// - For `RoutineControl`, the `routineControlType` is the sub-function and the
    ///   `routineIdentifier` that follows is data.
    /// - `ResponseOnEvent` additionally uses bit 6 of the byte as `storageState`.
    /// - `AccessTimingParameter` is not part of the 2020 edition; in earlier editions it had a
    ///   sub-function, so it is reported as `true`.
    ///
    /// See ISO 14229-1:2020 clauses 10 to 15 for the request definition of each service.
    #[must_use]
    pub const fn has_sub_function(self) -> bool {
        match self {
            Self::DiagnosticSessionControl
            | Self::ECUReset
            | Self::SecurityAccess
            | Self::CommunicationControl
            | Self::TesterPresent
            | Self::Authentication
            | Self::AccessTimingParameter
            | Self::ControlDTCSetting
            | Self::ResponseOnEvent
            | Self::LinkControl
            | Self::DynamicallyDefineDataIdentifier
            | Self::ReadDTCInformation
            | Self::RoutineControl => true,
            Self::SecuredDataTransmission
            | Self::ReadDataByIdentifier
            | Self::ReadMemoryByAddress
            | Self::ReadScalingDataByIdentifier
            | Self::ReadDataByPeriodicIdentifier
            | Self::WriteDataByIdentifier
            | Self::WriteMemoryByAddress
            | Self::ClearDiagnosticInformation
            | Self::InputOutputControlByIdentifier
            | Self::RequestDownload
            | Self::RequestUpload
            | Self::TransferData
            | Self::RequestTransferExit
            | Self::RequestFileTransfer => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "serde")]
    #[derive(serde::Serialize, serde::Deserialize)]
    struct TestStruct {
        command: UdsCommand,
        command_byte: UdsCommandByte,
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serde() {
        let test = TestStruct {
            command: UdsCommand::DiagnosticSessionControl,
            command_byte: UdsCommandByte::from(UdsCommand::DiagnosticSessionControl),
        };

        let json = serde_json::to_string(&test).unwrap();
        assert_eq!(
            json,
            r#"{"command":"DiagnosticSessionControl","command_byte":{"Standard":"DiagnosticSessionControl"}}"#
        );

        let deserialized: TestStruct = serde_json::from_str(&json).unwrap();

        assert_eq!(test.command, deserialized.command);
        assert_eq!(test.command_byte, deserialized.command_byte);
    }

    #[test]
    fn test_access_timing_parameter() {
        assert_eq!(u8::from(UdsCommand::AccessTimingParameter), 0x83);
        assert_eq!(
            UdsCommandByte::from(0x83),
            UdsCommandByte::Standard(UdsCommand::AccessTimingParameter)
        );
        // The negative response SID is not a service.
        assert!(UdsCommand::try_from(NEGATIVE_RESPONSE_SID).is_err());
    }

    #[test]
    #[cfg(feature = "iter")]
    fn test_access_timing_parameter_iter() {
        use strum::IntoEnumIterator as _;
        assert!(UdsCommand::iter().any(|c| c == UdsCommand::AccessTimingParameter));
    }

    #[test]
    fn const_values() {
        assert_eq!(NEGATIVE_RESPONSE_SID, 0x7F);
        assert_eq!(POSITIVE_RESPONSE_SID_OFFSET, 0x40);
        assert_eq!(SUPPRESS_POS_RSP_MSG_INDICATION_BIT, 0x80);
    }

    #[test]
    fn from_positive_response_sid_round_trip() {
        for sid in 0x00_u8..=0xFF {
            if let Some(cmd) = UdsCommand::from_repr(sid) {
                assert_eq!(
                    UdsCommand::from_positive_response_sid(cmd.positive_response_sid()),
                    Some(cmd)
                );
                // A request SID is never a positive response SID.
                assert_eq!(UdsCommand::from_positive_response_sid(sid), None);
            }
        }
        assert_eq!(
            UdsCommand::from_positive_response_sid(0x50),
            Some(UdsCommand::DiagnosticSessionControl)
        );
        assert_eq!(
            UdsCommand::from_positive_response_sid(0xC3),
            Some(UdsCommand::AccessTimingParameter)
        );
        assert_eq!(
            UdsCommand::from_positive_response_sid(NEGATIVE_RESPONSE_SID),
            None
        );
    }

    #[test]
    fn positive_response_sid_golden() {
        assert_eq!(
            UdsCommand::DiagnosticSessionControl.positive_response_sid(),
            0x50
        );
        assert_eq!(
            UdsCommand::ReadDataByIdentifier.positive_response_sid(),
            0x62
        );
        assert_eq!(UdsCommand::LinkControl.positive_response_sid(), 0xC7);
    }

    #[test]
    #[cfg(feature = "iter")]
    fn positive_response_sid_all() {
        use strum::IntoEnumIterator as _;

        for cmd in UdsCommand::iter() {
            assert_eq!(cmd.positive_response_sid(), u8::from(cmd) + 0x40, "{cmd:?}");
        }
    }

    #[test]
    fn has_sub_function_table() {
        use UdsCommand as C;
        let table = [
            (C::DiagnosticSessionControl, true),
            (C::ECUReset, true),
            (C::SecurityAccess, true),
            (C::CommunicationControl, true),
            (C::TesterPresent, true),
            (C::Authentication, true),
            (C::AccessTimingParameter, true),
            (C::SecuredDataTransmission, false),
            (C::ControlDTCSetting, true),
            (C::ResponseOnEvent, true),
            (C::LinkControl, true),
            (C::ReadDataByIdentifier, false),
            (C::ReadMemoryByAddress, false),
            (C::ReadScalingDataByIdentifier, false),
            (C::ReadDataByPeriodicIdentifier, false),
            (C::DynamicallyDefineDataIdentifier, true),
            (C::WriteDataByIdentifier, false),
            (C::WriteMemoryByAddress, false),
            (C::ClearDiagnosticInformation, false),
            (C::ReadDTCInformation, true),
            (C::InputOutputControlByIdentifier, false),
            (C::RoutineControl, true),
            (C::RequestDownload, false),
            (C::RequestUpload, false),
            (C::TransferData, false),
            (C::RequestTransferExit, false),
            (C::RequestFileTransfer, false),
        ];
        for (cmd, expected) in table {
            assert_eq!(cmd.has_sub_function(), expected, "{cmd:?}");
        }
        assert_eq!(table.iter().filter(|(_, e)| *e).count(), 13);
    }

    #[test]
    #[cfg(feature = "iter")]
    fn has_sub_function_iter() {
        use strum::IntoEnumIterator as _;

        let mut count = 0;
        for cmd in UdsCommand::iter() {
            let expected = matches!(
                u8::from(cmd),
                0x10 | 0x11
                    | 0x19
                    | 0x27
                    | 0x28
                    | 0x29
                    | 0x2C
                    | 0x31
                    | 0x3E
                    | 0x83
                    | 0x85
                    | 0x86
                    | 0x87
            );
            assert_eq!(cmd.has_sub_function(), expected, "{cmd:?}");
            count += usize::from(cmd.has_sub_function());
        }
        assert_eq!(count, 13);
    }
}
