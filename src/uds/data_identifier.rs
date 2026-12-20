//! UDS data identifiers (DIDs), as defined in ISO 14229-1 Annex C.1.
//!
//! The editions define different identifiers and ranges, so each has its own
//! `DataIdentifier` and `DataIdentifierWord` in `uds2006`, `uds2013` and `uds2020`.

/// Generate the `DataIdentifierWord` of an edition with [`range_enum!`].
macro_rules! data_identifier_word {
    (uds2006,) => {
        range_enum! {
            /// Any 16-bit data identifier: either a [`DataIdentifier`] defined by ISO 14229-1, or a
            /// value of one of its reserved or specific ranges (Annex C.1).
            pub enum DataIdentifierWord(u16) {
                /// A value defined by [`DataIdentifier`]
                Standard(DataIdentifier),
                /// Vehicle manufacturer specific: `0x0100..=0xEFFF`, `0xF010..=0xF0FF`
                VehicleManufacturerSpecific(VehicleManufacturerSpecificDid) = 0x0100..=0xEFFF | 0xF010..=0xF0FF,
        /// Reserved for legislative use: `0xFB00..=0xFCFF`
        LegislativeUse(LegislativeUseDid) = 0xFB00..=0xFCFF,
                /// Network configuration data for tractor-trailer applications: `0xF000..=0xF00F`
                TractorTrailerNetworkConfiguration(TractorTrailerNetworkConfigurationDid) = 0xF000..=0xF00F,
                /// Identification option, vehicle manufacturer specific: `0xF100..=0xF17F`, `0xF1A0..=0xF1EF`
                IdentificationVehicleManufacturerSpecific(IdentificationVehicleManufacturerSpecificDid) = 0xF100..=0xF17F | 0xF1A0..=0xF1EF,
                /// Identification option, system supplier specific: `0xF1F0..=0xF1FF`
                IdentificationSystemSupplierSpecific(IdentificationSystemSupplierSpecificDid) = 0xF1F0..=0xF1FF,
                /// Periodic data identifier `0xF200 | n`, where `n` is the identifier used by
                /// `ReadDataByPeriodicIdentifier` (SID 0x2A)
                Periodic(PeriodicDid) = 0xF200..=0xF2FF,
                /// Dynamically defined data identifier `0xF300 | n`, see `DynamicallyDefineDataIdentifier` (SID 0x2C)
                DynamicallyDefined(DynamicallyDefinedDid) = 0xF300..=0xF3FF,
                /// OBD data identifier: `0xF400..=0xF5FF`
                Obd(ObdDid) = 0xF400..=0xF5FF,
                /// OBD monitor data identifier: `0xF600..=0xF7FF`
                ObdMonitor(ObdMonitorDid) = 0xF600..=0xF7FF,
                /// OBD info type data identifier: `0xF800..=0xF8FF`
                ObdInfoType(ObdInfoTypeDid) = 0xF800..=0xF8FF,
                /// Tachograph data identifier: `0xF900..=0xF9FF`
                Tachograph(TachographDid) = 0xF900..=0xF9FF,
                /// Airbag deployment: `0xFA00..=0xFA0F`
                AirbagDeployment(AirbagDeploymentDid) = 0xFA00..=0xFA0F,
                /// Safety system: `0xFA10..=0xFAFF`
                SafetySystem(SafetySystemDid) = 0xFA10..=0xFAFF,
                /// System supplier specific: `0xFD00..=0xFEFF`
                SystemSupplierSpecific(SystemSupplierSpecificDid) = 0xFD00..=0xFEFF,
                /// Reserved by ISO/SAE: `0x0000..=0x00FF`, `0xF18F`, `0xFF00..=0xFFFF`
                else IsoSaeReserved(IsoSaeReservedDid),
            }
        }
    };
    (uds2013,) => {
        range_enum! {
            /// Any 16-bit data identifier: either a [`DataIdentifier`] defined by ISO 14229-1, or a
            /// value of one of its reserved or specific ranges (Annex C.1).
            pub enum DataIdentifierWord(u16) {
                /// A value defined by [`DataIdentifier`]
                Standard(DataIdentifier),
                /// Vehicle manufacturer specific: `0x0100..=0xA5FF`, `0xA800..=0xACFF`, `0xB000..=0xB1FF`, `0xC000..=0xC2FF`, `0xCF00..=0xEFFF`, `0xF010..=0xF0FF`
                VehicleManufacturerSpecific(VehicleManufacturerSpecificDid) = 0x0100..=0xA5FF | 0xA800..=0xACFF | 0xB000..=0xB1FF | 0xC000..=0xC2FF | 0xCF00..=0xEFFF | 0xF010..=0xF0FF,
        /// Reserved for legislative use: `0xA600..=0xA7FF`, `0xAD00..=0xAFFF`, `0xB200..=0xBFFF`, `0xC300..=0xCEFF`, `0xFB00..=0xFCFF`
        LegislativeUse(LegislativeUseDid) = 0xA600..=0xA7FF | 0xAD00..=0xAFFF | 0xB200..=0xBFFF | 0xC300..=0xCEFF | 0xFB00..=0xFCFF,
                /// Network configuration data for tractor-trailer applications: `0xF000..=0xF00F`
                TractorTrailerNetworkConfiguration(TractorTrailerNetworkConfigurationDid) = 0xF000..=0xF00F,
                /// Identification option, vehicle manufacturer specific: `0xF100..=0xF17F`, `0xF1A0..=0xF1EF`
                IdentificationVehicleManufacturerSpecific(IdentificationVehicleManufacturerSpecificDid) = 0xF100..=0xF17F | 0xF1A0..=0xF1EF,
                /// Identification option, system supplier specific: `0xF1F0..=0xF1FF`
                IdentificationSystemSupplierSpecific(IdentificationSystemSupplierSpecificDid) = 0xF1F0..=0xF1FF,
                /// Periodic data identifier `0xF200 | n`, where `n` is the identifier used by
                /// `ReadDataByPeriodicIdentifier` (SID 0x2A)
                Periodic(PeriodicDid) = 0xF200..=0xF2FF,
                /// Dynamically defined data identifier `0xF300 | n`, see `DynamicallyDefineDataIdentifier` (SID 0x2C)
                DynamicallyDefined(DynamicallyDefinedDid) = 0xF300..=0xF3FF,
                /// OBD data identifier: `0xF400..=0xF5FF`
                Obd(ObdDid) = 0xF400..=0xF5FF,
                /// OBD monitor data identifier: `0xF600..=0xF7FF`
                ObdMonitor(ObdMonitorDid) = 0xF600..=0xF7FF,
                /// OBD info type data identifier: `0xF800..=0xF8FF`
                ObdInfoType(ObdInfoTypeDid) = 0xF800..=0xF8FF,
                /// Tachograph data identifier: `0xF900..=0xF9FF`
                Tachograph(TachographDid) = 0xF900..=0xF9FF,
                /// Airbag deployment: `0xFA00..=0xFA0F`
                AirbagDeployment(AirbagDeploymentDid) = 0xFA00..=0xFA0F,
        /// Event data recorder (EDR) entry: `0xFA13..=0xFA18`
        EdrEntry(EdrEntryDid) = 0xFA13..=0xFA18,
                /// Safety system: `0xFA19..=0xFAFF`
                SafetySystem(SafetySystemDid) = 0xFA19..=0xFAFF,
                /// System supplier specific: `0xFD00..=0xFEFF`
                SystemSupplierSpecific(SystemSupplierSpecificDid) = 0xFD00..=0xFEFF,
                /// Reserved by ISO/SAE: `0x0000..=0x00FF`, `0xF18F`, `0xFF01..=0xFFFF`
                else IsoSaeReserved(IsoSaeReservedDid),
            }
        }
    };
    (uds2020,) => {
        range_enum! {
            /// Any 16-bit data identifier: either a [`DataIdentifier`] defined by ISO 14229-1, or a
            /// value of one of its reserved or specific ranges (Annex C.1).
            pub enum DataIdentifierWord(u16) {
                /// A value defined by [`DataIdentifier`]
                Standard(DataIdentifier),
                /// Vehicle manufacturer specific: `0x0100..=0xA5FF`, `0xA800..=0xACFF`, `0xB000..=0xB1FF`, `0xC000..=0xC2FF`, `0xCF00..=0xEFFF`, `0xF010..=0xF0FF`
                VehicleManufacturerSpecific(VehicleManufacturerSpecificDid) = 0x0100..=0xA5FF | 0xA800..=0xACFF | 0xB000..=0xB1FF | 0xC000..=0xC2FF | 0xCF00..=0xEFFF | 0xF010..=0xF0FF,
        /// Reserved for legislative use: `0xA600..=0xA7FF`, `0xAD00..=0xAFFF`, `0xB200..=0xBFFF`, `0xC300..=0xCEFF`, `0xFB00..=0xFCFF`
        LegislativeUse(LegislativeUseDid) = 0xA600..=0xA7FF | 0xAD00..=0xAFFF | 0xB200..=0xBFFF | 0xC300..=0xCEFF | 0xFB00..=0xFCFF,
                /// Network configuration data for tractor-trailer applications: `0xF000..=0xF00F`
                TractorTrailerNetworkConfiguration(TractorTrailerNetworkConfigurationDid) = 0xF000..=0xF00F,
                /// Identification option, vehicle manufacturer specific: `0xF100..=0xF17F`, `0xF1A0..=0xF1EF`
                IdentificationVehicleManufacturerSpecific(IdentificationVehicleManufacturerSpecificDid) = 0xF100..=0xF17F | 0xF1A0..=0xF1EF,
                /// Identification option, system supplier specific: `0xF1F0..=0xF1FF`
                IdentificationSystemSupplierSpecific(IdentificationSystemSupplierSpecificDid) = 0xF1F0..=0xF1FF,
                /// Periodic data identifier `0xF200 | n`, where `n` is the identifier used by
                /// `ReadDataByPeriodicIdentifier` (SID 0x2A)
                Periodic(PeriodicDid) = 0xF200..=0xF2FF,
                /// Dynamically defined data identifier `0xF300 | n`, see `DynamicallyDefineDataIdentifier` (SID 0x2C)
                DynamicallyDefined(DynamicallyDefinedDid) = 0xF300..=0xF3FF,
                /// OBD data identifier: `0xF400..=0xF5FF`, `0xF700..=0xF7FF`
                Obd(ObdDid) = 0xF400..=0xF5FF | 0xF700..=0xF7FF,
                /// OBD monitor data identifier: `0xF600..=0xF6FF`
                ObdMonitor(ObdMonitorDid) = 0xF600..=0xF6FF,
                /// OBD info type data identifier: `0xF800..=0xF8FF`
                ObdInfoType(ObdInfoTypeDid) = 0xF800..=0xF8FF,
                /// Tachograph data identifier: `0xF900..=0xF9FF`
                Tachograph(TachographDid) = 0xF900..=0xF9FF,
                /// Airbag deployment: `0xFA00..=0xFA0F`
                AirbagDeployment(AirbagDeploymentDid) = 0xFA00..=0xFA0F,
        /// Event data recorder (EDR) entry: `0xFA13..=0xFA18`
        EdrEntry(EdrEntryDid) = 0xFA13..=0xFA18,
                /// Safety system: `0xFA19..=0xFAFF`
                SafetySystem(SafetySystemDid) = 0xFA19..=0xFAFF,
                /// System supplier specific: `0xFD00..=0xFEFF`
                SystemSupplierSpecific(SystemSupplierSpecificDid) = 0xFD00..=0xFEFF,
                /// Reserved by ISO/SAE: `0x0000..=0x00FF`, `0xFF02..=0xFFFF`
                else IsoSaeReserved(IsoSaeReservedDid),
            }
        }
    };

}

/// Generate the tests of the types of an edition.
macro_rules! data_identifier_tests {
    ($ed:ident,) => {
        enum_impls!(@tests $ed, DataIdentifier, u16);
        bin_proto_word_wrapper_test!($ed, DataIdentifier, DataIdentifierWord);
        python_test!($ed, DataIdentifier, Vin, BootSoftwareIdentification);
    };
}

edition_display_hash!(DataIdentifier, @"[18346220820434587262, 14619463755071441384, 10795938331338295689]");

edition_enum! {
    /// Individually standardized UDS Data Identifiers (DIDs), used by e.g. `ReadDataByIdentifier`
    /// (SID 0x22) and `WriteDataByIdentifier` (SID 0x2E).
    ///
    /// Only the individually defined identifiers of ISO 14229-1 Annex C.1 are listed as variants.
    /// Use [`DataIdentifierWord`] to represent any 16-bit identifier, including the ones that belong
    /// to one of the ranges defined by the standard.
    pub struct DataIdentifier(u16) {
            /// Boot Software Identification
            BootSoftwareIdentification = 0xF180,

            /// Application Software Identification
            ApplicationSoftwareIdentification = 0xF181,

            /// Application Data Identification
            ApplicationDataIdentification = 0xF182,

            /// Boot Software Fingerprint
            BootSoftwareFingerprint = 0xF183,

            /// Application Software Fingerprint
            ApplicationSoftwareFingerprint = 0xF184,

            /// Application Data Fingerprint
            ApplicationDataFingerprint = 0xF185,

            /// Active Diagnostic Session
            ActiveDiagnosticSession = 0xF186,

            /// Vehicle Manufacturer Spare Part Number
            VehicleManufacturerSparePartNumber = 0xF187,

            /// Vehicle Manufacturer ECU Software Number
            VehicleManufacturerEcuSoftwareNumber = 0xF188,

            /// Vehicle Manufacturer ECU Software Version Number
            VehicleManufacturerEcuSoftwareVersionNumber = 0xF189,

            /// System Supplier Identifier
            SystemSupplierIdentifier = 0xF18A,

            /// ECU Manufacturing Date
            EcuManufacturingDate = 0xF18B,

            /// ECU Serial Number
            EcuSerialNumber = 0xF18C,

            /// Supported Functional Units
            SupportedFunctionalUnits = 0xF18D,

            /// Vehicle Manufacturer Kit Assembly Part Number
            VehicleManufacturerKitAssemblyPartNumber = 0xF18E,

            /// Vehicle Identification Number (VIN)
            Vin = 0xF190,

            /// Vehicle Manufacturer ECU Hardware Number
            VehicleManufacturerEcuHardwareNumber = 0xF191,

            /// System Supplier ECU Hardware Number
            SystemSupplierEcuHardwareNumber = 0xF192,

            /// System Supplier ECU Hardware Version Number
            SystemSupplierEcuHardwareVersionNumber = 0xF193,

            /// System Supplier ECU Software Number
            SystemSupplierEcuSoftwareNumber = 0xF194,

            /// System Supplier ECU Software Version Number
            SystemSupplierEcuSoftwareVersionNumber = 0xF195,

            /// Exhaust Regulation or Type Approval Number
            ExhaustRegulationOrTypeApprovalNumber = 0xF196,

            /// System Name or Engine Type
            SystemNameOrEngineType = 0xF197,

            /// Repair Shop Code or Tester Serial Number
            RepairShopCodeOrTesterSerialNumber = 0xF198,

            /// Programming Date
            ProgrammingDate = 0xF199,

            /// Calibration Repair Shop Code or Calibration Equipment Serial Number
            CalibrationRepairShopCodeOrCalibrationEquipmentSerialNumber = 0xF19A,

            /// Calibration Date
            CalibrationDate = 0xF19B,

            /// Calibration Equipment Software Number
            CalibrationEquipmentSoftwareNumber = 0xF19C,

            /// ECU Installation Date
            EcuInstallationDate = 0xF19D,

            /// ODX File
            OdxFile = 0xF19E,

            /// Entity
            Entity = 0xF19F,
    }
    until2013 {}
    since2013 {
        /// Number of EDR Devices
        NumberOfEdrDevices = 0xFA10,

        /// EDR Identification
        EdrIdentification = 0xFA11,

        /// EDR Device Address Information
        EdrDeviceAddressInformation = 0xFA12,

        /// UDS Version
        UdsVersion = 0xFF00,
    }
    since2020 {
        /// Regulation X Software Identification Numbers
        RegulationXSoftwareIdentificationNumbers = 0xF18F,

        /// ISO 15765-2 Transport Layer Segmentation Support
        TransportLayerSegmentationSupport = 0xFF01,
    }
    macros {
        data_identifier_word!();
        data_identifier_tests!();
    }
}

#[cfg(test)]
mod tests {
    use crate::{uds2006, uds2013, uds2020};

    #[test]
    fn editions() {
        // Added in 2013
        assert!(uds2006::DataIdentifier::from_repr(0xFF00).is_none());
        assert!(uds2013::DataIdentifier::from_repr(0xFF00).is_some());
        assert!(uds2006::DataIdentifier::from_repr(0xFA10).is_none());
        assert!(uds2013::DataIdentifier::from_repr(0xFA10).is_some());
        // Added in 2020
        assert!(uds2013::DataIdentifier::from_repr(0xF18F).is_none());
        assert!(uds2020::DataIdentifier::from_repr(0xF18F).is_some());
        assert!(uds2013::DataIdentifier::from_repr(0xFF01).is_none());
        assert!(uds2020::DataIdentifier::from_repr(0xFF01).is_some());
        // Declared out of value order, but ordered by value
        assert!(
            uds2020::DataIdentifier::RegulationXSoftwareIdentificationNumbers
                < uds2020::DataIdentifier::Vin
        );
    }

    #[test]
    fn word_ranges() {
        use uds2006::DataIdentifierWord as W06;
        use uds2013::DataIdentifierWord as W13;
        use uds2020::DataIdentifierWord as W20;
        // Legislative use inside the manufacturer range: 2013 and later
        assert!(matches!(
            W06::from(0xA600),
            W06::VehicleManufacturerSpecific(_)
        ));
        assert!(matches!(W13::from(0xA600), W13::LegislativeUse(_)));
        // 0xF7xx is OBD monitor until 2013, OBD in 2020
        assert!(matches!(W13::from(0xF700), W13::ObdMonitor(_)));
        assert!(matches!(W20::from(0xF700), W20::Obd(_)));
        // EDR entries and safety system start: 2006 has no EDR DIDs
        assert!(matches!(W06::from(0xFA13), W06::SafetySystem(_)));
        assert!(matches!(W13::from(0xFA13), W13::EdrEntry(_)));
        // Reserved tails
        assert!(matches!(W06::from(0xFF00), W06::IsoSaeReserved(_)));
        assert!(matches!(W13::from(0xFF01), W13::IsoSaeReserved(_)));
        assert!(matches!(W20::from(0xFF02), W20::IsoSaeReserved(_)));
        assert!(matches!(W13::from(0xF18F), W13::IsoSaeReserved(_)));
        assert!(matches!(W20::from(0xF18F), W20::Standard(_)));
    }
}
