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
edition_display_hash!(UdsCommand, @"[811191024465987100, 4134038233489193952, 3198588361737831520]");

edition_enum! {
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
    pub enum UdsCommand {
        /// Selects the diagnostic session of the server(s).
        ///
        /// See also [`crate::uds::UdsSessionType`].
        DiagnosticSessionControl = 0x10,
        /// Makes the server(s) reset.
        ///
        /// See also [`crate::uds::ResetType`].
        ECUReset = 0x11,
        /// Unlocks protected functionality of the server(s) via seed and key.
        ///
        /// See also [`crate::uds::SecurityOperation`].
        SecurityAccess = 0x27,
        /// Switches message reception and transmission on or off in the server(s).
        ///
        /// See also [`crate::uds::CommunicationLevel`].
        CommunicationControl = 0x28,
        /// Keep-alive that tells the server(s) the client is still there.
        TesterPresent = 0x3E,
        /// Carries diagnostic data over an additional security layer.
        SecuredDataTransmission = 0x84,
        /// Turns DTC status updates on or off in the server.
        ///
        /// See also [`crate::uds::DtcSettingType`].
        ControlDTCSetting = 0x85,
        /// Configures or controls event-triggered responses in the server.
        ResponseOnEvent = 0x86,
        /// Changes the baud rate of the communication link.
        ///
        /// See also [`crate::uds::LinkControlType`].
        LinkControl = 0x87,
        /// Reads the data record behind a dataIdentifier.
        ReadDataByIdentifier = 0x22,
        /// Reads a range of server memory.
        ReadMemoryByAddress = 0x23,
        /// Reads how the record behind a dataIdentifier is scaled.
        ReadScalingDataByIdentifier = 0x24,
        /// Has the server send selected data periodically.
        ///
        /// See also [`crate::uds::PeriodicTransmissionMode`].
        ReadDataByPeriodicIdentifier = 0x2A,
        /// Builds data identifiers at runtime, which `ReadDataByIdentifier` can then read.
        ///
        /// See also [`UdsCommand::ReadDataByIdentifier`] and [`crate::uds::DataDefinitionType`].
        DynamicallyDefineDataIdentifier = 0x2C,
        /// Writes the data record behind a dataIdentifier.
        WriteDataByIdentifier = 0x2E,
        /// Writes to a range of server memory.
        WriteMemoryByAddress = 0x3D,
        /// Erases stored diagnostic data from the server, such as DTCs and captured data.
        ClearDiagnosticInformation = 0x14,
        /// Queries stored diagnostic data from the server, such as DTCs and captured data.
        ///
        /// See also [`DtcSubFunction`].
        ReadDTCInformation = 0x19,
        /// Overrides or controls a server-specific input or output.
        ///
        /// See also [`crate::uds::InputOutputControlParameter`].
        InputOutputControlByIdentifier = 0x2F,
        /// Starts or stops a server routine, or fetches its results.
        ///
        /// See also [`crate::uds::RoutineControlType`].
        RoutineControl = 0x31,
        /// Initiates a data transfer from client to server.
        RequestDownload = 0x34,
        /// Initiates a data transfer from server to client.
        RequestUpload = 0x35,
        /// Moves the data blocks of a download or upload.
        TransferData = 0x36,
        /// Ends a data transfer.
        RequestTransferExit = 0x37,
    }

    until2013 {
        /// Reads or changes the server timing parameters.
        ///
        /// Defined in ISO 14229-1:2006 and ISO 14229-1:2013, removed from the 2020 edition.
        ///
        /// See also [`crate::uds::TimingParameterAccessType`].
        AccessTimingParameter = 0x83,
    }
    since2013 {
        /// Initiates a file operation between client and server.
        ///
        /// See also [`crate::uds::FileTransferMode`].
        RequestFileTransfer = 0x38,
    }
    since2020 {
        /// The client requests to access the server(s) with a specific access mode.
        ///
        /// See also [`crate::uds::AuthenticationSubFunction`].
        Authentication = 0x29,
    }
    macros {
        enum_wrapper!(UdsCommand, UdsCommandByte);
        python_test!(UdsCommand, DiagnosticSessionControl, ECUReset);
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
        ///
        /// See ISO 14229-1:2020 clauses 10 to 15 for the request definition of each service.
        #[must_use]
        pub const fn has_sub_function(self) -> bool {
            // By wire value, as each edition defines a different set of services
            matches!(
                self.to_repr(),
                0x10 | 0x11 | 0x19 | 0x27 | 0x28 | 0x29 | 0x2C | 0x31 | 0x3E | 0x83 | 0x85 | 0x86 | 0x87
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::uds::{iso2006, iso2013, iso2020};

    #[cfg(feature = "serde")]
    #[derive(serde::Serialize, serde::Deserialize)]
    struct TestStruct {
        command: iso2020::UdsCommand,
        command_byte: iso2020::UdsCommandByte,
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serde() {
        use iso2020::{UdsCommand, UdsCommandByte};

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
    fn editions() {
        use iso2013::UdsCommand::{AccessTimingParameter, RequestFileTransfer};
        use iso2020::UdsCommand::Authentication;

        assert_eq!(AccessTimingParameter.to_repr(), 0x83);
        assert_eq!(
            iso2013::UdsCommandByte::from(0x83),
            iso2013::UdsCommandByte::Standard(AccessTimingParameter)
        );
        assert!(iso2006::UdsCommand::from_repr(0x83).is_some());
        assert_eq!(
            iso2020::UdsCommandByte::from(0x83),
            iso2020::UdsCommandByte::Extended(0x83)
        );

        assert_eq!(RequestFileTransfer.to_repr(), 0x38);
        assert!(iso2006::UdsCommand::from_repr(0x38).is_none());
        assert!(iso2013::UdsCommand::from_repr(0x38).is_some());
        assert!(iso2020::UdsCommand::from_repr(0x38).is_some());

        assert_eq!(Authentication.to_repr(), 0x29);
        assert!(iso2013::UdsCommand::from_repr(0x29).is_none());

        // The negative response SID is not a service.
        assert!(iso2020::UdsCommand::try_from(NEGATIVE_RESPONSE_SID).is_err());
    }

    #[test]
    fn const_values() {
        assert_eq!(NEGATIVE_RESPONSE_SID, 0x7F);
        assert_eq!(POSITIVE_RESPONSE_SID_OFFSET, 0x40);
        assert_eq!(SUPPRESS_POS_RSP_MSG_INDICATION_BIT, 0x80);
    }

    #[test]
    fn from_positive_response_sid_round_trip() {
        use iso2013::UdsCommand;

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
        use iso2020::UdsCommand;

        assert_eq!(
            UdsCommand::DiagnosticSessionControl.positive_response_sid(),
            0x50
        );
        assert_eq!(
            UdsCommand::ReadDataByIdentifier.positive_response_sid(),
            0x62
        );
        assert_eq!(UdsCommand::LinkControl.positive_response_sid(), 0xC7);
        assert_eq!(UdsCommand::Authentication.positive_response_sid(), 0x69);
    }

    /// Checks `has_sub_function` against an exhaustive `match` by name, so a new service fails
    /// to compile until it is added here. 2013 covers all services of 2006.
    macro_rules! check_sub_function {
        ($ed:ident, $only:ident) => {{
            use $ed::UdsCommand as C;
            for cmd in (0x00_u8..=0xFF).filter_map(C::from_repr) {
                let expected = match cmd {
                    C::DiagnosticSessionControl
                    | C::ECUReset
                    | C::SecurityAccess
                    | C::CommunicationControl
                    | C::TesterPresent
                    | C::$only
                    | C::ControlDTCSetting
                    | C::ResponseOnEvent
                    | C::LinkControl
                    | C::DynamicallyDefineDataIdentifier
                    | C::ReadDTCInformation
                    | C::RoutineControl => true,
                    C::SecuredDataTransmission
                    | C::ReadDataByIdentifier
                    | C::ReadMemoryByAddress
                    | C::ReadScalingDataByIdentifier
                    | C::ReadDataByPeriodicIdentifier
                    | C::WriteDataByIdentifier
                    | C::WriteMemoryByAddress
                    | C::ClearDiagnosticInformation
                    | C::InputOutputControlByIdentifier
                    | C::RequestDownload
                    | C::RequestUpload
                    | C::TransferData
                    | C::RequestTransferExit
                    | C::RequestFileTransfer => false,
                };
                assert_eq!(cmd.has_sub_function(), expected, "{cmd:?}");
            }
        }};
    }

    #[test]
    fn has_sub_function() {
        check_sub_function!(iso2013, AccessTimingParameter);
        check_sub_function!(iso2020, Authentication);
    }
}
