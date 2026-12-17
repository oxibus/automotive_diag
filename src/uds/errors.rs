#[cfg(doc)]
use crate::uds::SecurityOperation;

edition_enum! {
    /// UDS Error definitions
    #[repr(u8)]
    #[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
    #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
    #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "iter", derive(strum::EnumIter))]
    #[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum UdsError {
        /// ECU rejected the request (No specific error)
        GeneralReject = 0x10,
        /// Service is not supported by the ECU
        ServiceNotSupported = 0x11,
        /// Sub function is not supported by the ECU
        SubFunctionNotSupported = 0x12,
        /// Request message was an invalid length, or the format of the
        /// request was incorrect
        IncorrectMessageLengthOrInvalidFormat = 0x13,
        /// The response message is too long for the transport protocol
        ResponseTooLong = 0x14,
        /// The ECU is too busy to perform this request. Therefore, the request
        /// Should be sent again if this error occurs
        BusyRepeatRequest = 0x21,
        /// The requested action could not be performed due to the prerequisite conditions
        /// not being correct
        ConditionsNotCorrect = 0x22,
        /// The ECU cannot perform the request as the request has been sent in the incorrect order.
        /// For example, if [`SecurityOperation::SendKey`] is used before [`SecurityOperation::RequestSeed`],
        /// then the ECU will respond with this error.
        RequestSequenceError = 0x24,
        /// The ECU cannot perform the request as it has timed out trying to communicate with another
        /// component within the vehicle.
        NoResponseFromSubnetComponent = 0x25,
        /// The ECU cannot perform the requested action as there is currently a DTC
        /// or failure of a component that is preventing the execution of the request.
        FailurePreventsExecutionOfRequestedAction = 0x26,
        /// The request message contains data outside of a valid range
        RequestOutOfRange = 0x31,
        /// The request could not be completed due to security access being denied.
        SecurityAccessDenied = 0x33,
        /// The key sent from [`SecurityOperation::SendKey`] was invalid
        InvalidKey = 0x35,
        /// The client has tried to obtain security access to the ECU too many times with
        /// incorrect keys
        ExceedNumberOfAttempts = 0x36,
        /// The client has tried to request `seed_key`'s too quickly, before the ECU timeout's period
        /// has expired
        RequiredTimeDelayNotExpired = 0x37,
        /// The ECU cannot accept the requested upload/download request due to a fault condition
        UploadDownloadNotAccepted = 0x70,
        /// The ECU has halted data transfer due to a fault condition
        TransferDataSuspended = 0x71,
        /// The ECU has encountered an error during reprogramming (erasing / flashing)
        GeneralProgrammingFailure = 0x72,
        /// The ECU has detected the reprogramming error as the blockSequenceCounter is incorrect.
        WrongBlockSequenceCounter = 0x73,
        /// The ECU has accepted the request, but cannot reply right now.
        ///
        /// The client should keep waiting for the final response, which the ECU sends once the
        /// request has been processed. After sending this code, the ECU always sends that final
        /// response, even if the request set the `suppressPosRspMsgIndicationBit`
        /// (ISO 14229-1:2020 8.7.3).
        RequestCorrectlyReceivedResponsePending = 0x78,
        /// The sub function is not supported in the current diagnostic session mode
        SubFunctionNotSupportedInActiveSession = 0x7E,
        /// The service is not supported in the current diagnostic session mode
        ServiceNotSupportedInActiveSession = 0x7F,
        /// Engine RPM is too high
        RpmTooHigh = 0x81,
        /// Engine RPM is too low
        RpmTooLow = 0x82,
        /// Engine is running
        EngineIsRunning = 0x83,
        /// Engine is not running
        EngineIsNotRunning = 0x84,
        /// Engine has not been running for long enough
        EngineRunTimeTooLow = 0x85,
        /// Engine temperature (coolant) is too high
        TemperatureTooHigh = 0x86,
        /// Engine temperature (coolant) is too low
        TemperatureTooLow = 0x87,
        /// Vehicle speed is too high
        VehicleSpeedTooHigh = 0x88,
        /// Vehicle speed is too low
        VehicleSpeedTooLow = 0x89,
        /// Throttle or pedal value is too high
        ThrottleTooHigh = 0x8A,
        /// Throttle or pedal value is too low
        ThrottleTooLow = 0x8B,
        /// Transmission is not in neutral
        TransmissionRangeNotInNeutral = 0x8C,
        /// Transmission is not in gear
        TransmissionRangeNotInGear = 0x8D,
        /// Brake is not applied
        BrakeSwitchNotClosed = 0x8F,
        /// Shifter lever is not in park
        ShifterLeverNotInPark = 0x90,
        /// Automatic/CVT transmission torque converter clutch is locked
        TorqueConverterClutchLocked = 0x91,
        /// Voltage is too high
        VoltageTooHigh = 0x92,
        /// Voltage is too low
        VoltageTooLow = 0x93,
    }
    until2013 {}
    since2013 {}
    since2020 {
        /// The requested service requires authentication of the client
        ///
        /// Added in ISO 14229-1:2020.
        AuthenticationRequired = 0x34,
        /// The requested service must be transmitted using `SecuredDataTransmission`
        ///
        /// Added in ISO 14229-1:2020.
        SecureDataTransmissionRequired = 0x38,
        /// The requested message is not allowed to be transmitted using `SecuredDataTransmission`
        ///
        /// Added in ISO 14229-1:2020.
        SecureDataTransmissionNotAllowed = 0x39,
        /// Verification of the secured data failed
        ///
        /// Added in ISO 14229-1:2020.
        SecureDataVerificationFailed = 0x3A,
        /// Certificate verification failed: invalid time period
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidTimePeriod = 0x50,
        /// Certificate verification failed: invalid signature
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidSignature = 0x51,
        /// Certificate verification failed: invalid chain of trust
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidChainOfTrust = 0x52,
        /// Certificate verification failed: invalid type
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidType = 0x53,
        /// Certificate verification failed: invalid format
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidFormat = 0x54,
        /// Certificate verification failed: invalid content
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidContent = 0x55,
        /// Certificate verification failed: invalid scope
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidScope = 0x56,
        /// Certificate verification failed: invalid (revoked) certificate
        ///
        /// Added in ISO 14229-1:2020.
        CertificateVerificationFailedInvalidCertificate = 0x57,
        /// Ownership verification failed
        ///
        /// Added in ISO 14229-1:2020.
        OwnershipVerificationFailed = 0x58,
        /// The challenge could not be calculated by the server
        ///
        /// Added in ISO 14229-1:2020.
        ChallengeCalculationFailed = 0x59,
        /// The server could not set the access rights
        ///
        /// Added in ISO 14229-1:2020.
        SettingAccessRightsFailed = 0x5A,
        /// The server could not create or derive a session key
        ///
        /// Added in ISO 14229-1:2020.
        SessionKeyCreationDerivationFailed = 0x5B,
        /// The server could not use the provided configuration data
        ///
        /// Added in ISO 14229-1:2020.
        ConfigurationDataUsageFailed = 0x5C,
        /// De-authentication failed; the server may still be unprotected
        ///
        /// Added in ISO 14229-1:2020.
        DeAuthenticationFailed = 0x5D,
        /// A resource required by the request is temporarily not available
        ///
        /// Added in ISO 14229-1:2020.
        ResourceTemporarilyNotAvailable = 0x94,
    }
    macros {
        enum_impls!(UdsError, u8);
        bin_proto_wrapper_test!(UdsError, UdsErrorByte);
        python_test!(UdsError, GeneralReject, ServiceNotSupported);
    }

    range_enum! {
        /// Any negative response code byte: either a [`UdsError`] defined by ISO 14229-1, or a value of one of its reserved or manufacturer specific ranges.
        pub enum UdsErrorByte(u8) {
            /// A value defined by [`UdsError`]
            Standard(UdsError),
            /// Vehicle manufacturer specific conditions not correct: `0xF0..=0xFE`
            VehicleManufacturerSpecificConditionsNotCorrect(VehicleManufacturerSpecificNrc) = 0xF0..=0xFE,
            /// Reserved by ISO/SAE: all values that are neither defined nor in another range
            else IsoSaeReserved(IsoSaeReservedNrc),
        }
    }

    impl UdsError {
        /// Returns `true` if `nrc` is in the range `0xF0..=0xFE`, which ISO 14229-1 (Table A.1) reserves for
        /// vehicle-manufacturer-specific "conditions not correct" codes.
        ///
        /// Such codes have no ISO-defined meaning and are never represented by a `UdsError` variant;
        /// they appear as [`UdsErrorByte::VehicleManufacturerSpecificConditionsNotCorrect`].
        #[must_use]
        pub const fn is_vehicle_manufacturer_specific(nrc: u8) -> bool {
            matches!(nrc, 0xF0..=0xFE)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::uds::iso2020::{UdsError, UdsErrorByte};
    use crate::uds::{iso2006, iso2013};

    #[test]
    fn new_variant_values() {
        assert_eq!(UdsError::AuthenticationRequired.to_repr(), 0x34);
        assert_eq!(UdsError::SecureDataTransmissionRequired.to_repr(), 0x38);
        assert_eq!(UdsError::SecureDataTransmissionNotAllowed.to_repr(), 0x39);
        assert_eq!(UdsError::SecureDataVerificationFailed.to_repr(), 0x3A);
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidTimePeriod.to_repr(),
            0x50
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidSignature.to_repr(),
            0x51
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidChainOfTrust.to_repr(),
            0x52
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidType.to_repr(),
            0x53
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidFormat.to_repr(),
            0x54
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidContent.to_repr(),
            0x55
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidScope.to_repr(),
            0x56
        );
        assert_eq!(
            UdsError::CertificateVerificationFailedInvalidCertificate.to_repr(),
            0x57
        );
        assert_eq!(UdsError::OwnershipVerificationFailed.to_repr(), 0x58);
        assert_eq!(UdsError::ChallengeCalculationFailed.to_repr(), 0x59);
        assert_eq!(UdsError::SettingAccessRightsFailed.to_repr(), 0x5A);
        assert_eq!(UdsError::SessionKeyCreationDerivationFailed.to_repr(), 0x5B);
        assert_eq!(UdsError::ConfigurationDataUsageFailed.to_repr(), 0x5C);
        assert_eq!(UdsError::DeAuthenticationFailed.to_repr(), 0x5D);
        assert_eq!(UdsError::ResourceTemporarilyNotAvailable.to_repr(), 0x94);
    }

    #[test]
    fn unassigned_codes_are_not_variants() {
        assert!(UdsError::try_from(0x00).is_err());
        assert!(UdsError::try_from(0xF0).is_err());
        assert!(matches!(
            UdsErrorByte::from(0xF0),
            UdsErrorByte::VehicleManufacturerSpecificConditionsNotCorrect(_)
        ));
        for nrc in [0x3B, 0x4F, 0x5E, 0x8E, 0x95] {
            assert!(
                UdsError::try_from(nrc).is_err(),
                "{nrc:#04X} should not be a variant"
            );
        }
    }

    #[test]
    fn vehicle_manufacturer_specific_range() {
        assert!(UdsError::is_vehicle_manufacturer_specific(0xF0));
        assert!(UdsError::is_vehicle_manufacturer_specific(0xF5));
        assert!(UdsError::is_vehicle_manufacturer_specific(0xFE));
        assert!(!UdsError::is_vehicle_manufacturer_specific(0xEF));
        assert!(!UdsError::is_vehicle_manufacturer_specific(0xFF));
        assert!(!UdsError::is_vehicle_manufacturer_specific(0x00));
        assert!(!UdsError::is_vehicle_manufacturer_specific(0x78));
    }

    #[test]
    fn editions() {
        // 2013 defines the same codes as 2006, so it is the same type.
        let _: iso2013::UdsError = iso2006::UdsError::GeneralReject;

        assert!(iso2013::UdsError::from_repr(0x34).is_none());
        assert!(matches!(
            iso2013::UdsErrorByte::from(0x34),
            iso2013::UdsErrorByte::IsoSaeReserved(_)
        ));
        assert_eq!(
            UdsErrorByte::from(0x34),
            UdsErrorByte::Standard(UdsError::AuthenticationRequired)
        );
    }
}
