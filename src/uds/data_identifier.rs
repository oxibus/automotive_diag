//! UDS data identifiers (DIDs), as defined in ISO 14229-1:2020 Annex C.1.

use core::cmp::Ordering;
use core::fmt;

use crate::utils::{
    assert_display_hash, bin_proto_word_wrapper_test, compact_enum, enum_impls, python_test,
};

enum_impls!(@tests uds, DataIdentifier, u16);
assert_display_hash!(DataIdentifier, @"2364865490780342878");
bin_proto_word_wrapper_test!(uds, DataIdentifier, DataIdentifierWord);
python_test!(uds, DataIdentifier, Vin, UdsVersion);

compact_enum! {
    /// Individually standardized UDS Data Identifiers (DIDs), used by e.g. `ReadDataByIdentifier`
    /// (SID 0x22) and `WriteDataByIdentifier` (SID 0x2E).
    ///
    /// Only the individually defined identifiers of ISO 14229-1:2020 Annex C.1 are listed as variants.
    /// Use [`DataIdentifierWord`] to represent any 16-bit identifier, including the ones that belong
    /// to one of the ranges defined by the standard.
    #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
    #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
    #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "display", derive(displaydoc::Display))]
    #[cfg_attr(feature = "display", ignore_extra_doc_attributes)]
    #[cfg_attr(feature = "iter", derive(strum::EnumIter))]
    #[cfg_attr(feature = "pyo3", pyo3::pyclass(from_py_object))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[non_exhaustive]
    pub enum DataIdentifier: u16 {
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

        /// Regulation X Software Identification Numbers
        RegulationXSoftwareIdentificationNumbers = 0xF18F,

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

        /// Number of EDR Devices
        NumberOfEdrDevices = 0xFA10,

        /// EDR Identification
        EdrIdentification = 0xFA11,

        /// EDR Device Address Information
        EdrDeviceAddressInformation = 0xFA12,

        /// UDS Version
        UdsVersion = 0xFF00,

        /// ISO 15765-2 Transport Layer Segmentation Support
        TransportLayerSegmentationSupport = 0xFF01,
    }
}

/// Generate a data identifier range type, which (like [`NonZeroU16`](core::num::NonZeroU16))
/// can only hold the `u16` values matching the given pattern.
macro_rules! did_range {
    ($(#[$doc:meta])* $variant:ident($name:ident): $range:pat) => {
        $(#[$doc])*
        #[doc = ""]
        #[doc = concat!("Can only hold values in `", stringify!($range), "`.")]
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(try_from = "u16", into = "u16"))]
        pub struct $name(u16);

        impl $name {
            #[doc = concat!("Returns `Some` if `did` is in `", stringify!($range), "`, or `None` otherwise.")]
            #[must_use]
            pub const fn new(did: u16) -> Option<Self> {
                match did {
                    $range => Some(Self(did)),
                    _ => None,
                }
            }

            /// Returns the data identifier value.
            #[must_use]
            pub const fn get(self) -> u16 {
                self.0
            }
        }

        impl From<$name> for u16 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl From<$name> for DataIdentifierWord {
            fn from(value: $name) -> Self {
                Self::$variant(value)
            }
        }

        impl TryFrom<u16> for $name {
            type Error = &'static str;
            fn try_from(did: u16) -> Result<Self, Self::Error> {
                Self::new(did).ok_or(concat!("Data identifier is not in the ", stringify!($name), " range"))
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({:#06X})", stringify!($name), self.0)
            }
        }

        #[cfg(feature = "defmt")]
        impl defmt::Format for $name {
            fn format(&self, fmt: defmt::Formatter) {
                defmt::write!(fmt, "{=str}({=u16:#06X})", stringify!($name), self.0);
            }
        }
    };
}

did_range!(
    /// ISO/SAE reserved data identifier
    IsoSaeReserved(IsoSaeReservedDid): 0x0000..=0x00FF | 0xFF02..=0xFFFF
);
did_range!(
    /// Vehicle manufacturer specific data identifier
    VehicleManufacturerSpecific(VehicleManufacturerSpecificDid):
        0x0100..=0xA5FF | 0xA800..=0xACFF | 0xB000..=0xB1FF | 0xC000..=0xC2FF | 0xCF00..=0xEFFF | 0xF010..=0xF0FF
);
did_range!(
    /// Data identifier reserved for legislative use
    LegislativeUse(LegislativeUseDid):
        0xA600..=0xA7FF | 0xAD00..=0xAFFF | 0xB200..=0xBFFF | 0xC300..=0xCEFF | 0xFB00..=0xFCFF
);
did_range!(
    /// Network configuration data identifier for tractor-trailer applications
    TractorTrailerNetworkConfiguration(TractorTrailerNetworkConfigurationDid): 0xF000..=0xF00F
);
did_range!(
    /// Vehicle manufacturer specific identification option data identifier
    IdentificationVehicleManufacturerSpecific(IdentificationVehicleManufacturerSpecificDid):
        0xF100..=0xF17F | 0xF1A0..=0xF1EF
);
did_range!(
    /// System supplier specific identification option data identifier
    IdentificationSystemSupplierSpecific(IdentificationSystemSupplierSpecificDid): 0xF1F0..=0xF1FF
);
did_range!(
    /// OBD data identifier
    Obd(ObdDid): 0xF400..=0xF5FF | 0xF700..=0xF7FF
);
did_range!(
    /// Airbag deployment data identifier
    AirbagDeployment(AirbagDeploymentDid): 0xFA00..=0xFA0F
);
did_range!(
    /// Event data recorder (EDR) entry data identifier
    EdrEntry(EdrEntryDid): 0xFA13..=0xFA18
);
did_range!(
    /// Safety system data identifier
    SafetySystem(SafetySystemDid): 0xFA19..=0xFAFF
);
did_range!(
    /// System supplier specific data identifier
    SystemSupplierSpecific(SystemSupplierSpecificDid): 0xFD00..=0xFEFF
);

/// Any 16-bit UDS data identifier (DID): either one of the individually standardized
/// [`DataIdentifier`]s, or a value in one of the ranges defined by ISO 14229-1:2020 Annex C.1.
///
/// Every `u16` maps to exactly one variant, and every variant converts back to the same `u16`,
/// so conversions in both directions cannot fail. A variant can only hold values of its own range:
/// ranges that cover a whole high byte (e.g. `0xF2xx`) store the low byte as a `u8`, and the other
/// ranges use a dedicated type which, like [`NonZeroU16`](core::num::NonZeroU16), can only be
/// created from a value within that range.
///
/// Values are ordered by their numeric value.
///
/// ```
/// use automotive_diag::uds::{DataIdentifier, DataIdentifierWord, VehicleManufacturerSpecificDid};
///
/// assert_eq!(DataIdentifierWord::from(0xF190), DataIdentifierWord::Standard(DataIdentifier::Vin));
/// assert_eq!(DataIdentifierWord::from(0xF205), DataIdentifierWord::Periodic(0x05));
/// assert_eq!(u16::from(DataIdentifierWord::Periodic(0x05)), 0xF205);
///
/// let did = VehicleManufacturerSpecificDid::new(0x1234).unwrap();
/// assert_eq!(DataIdentifierWord::from(0x1234), DataIdentifierWord::VehicleManufacturerSpecific(did));
/// assert!(VehicleManufacturerSpecificDid::new(0xF190).is_none());
/// ```
#[derive(Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "u16", into = "u16"))]
#[non_exhaustive]
pub enum DataIdentifierWord {
    /// An individually standardized data identifier
    Standard(DataIdentifier),
    /// ISO/SAE reserved: `0x0000..=0x00FF`, `0xFF02..=0xFFFF`
    IsoSaeReserved(IsoSaeReservedDid),
    /// Vehicle manufacturer specific: `0x0100..=0xA5FF`, `0xA800..=0xACFF`, `0xB000..=0xB1FF`,
    /// `0xC000..=0xC2FF`, `0xCF00..=0xEFFF`, `0xF010..=0xF0FF`
    VehicleManufacturerSpecific(VehicleManufacturerSpecificDid),
    /// Reserved for legislative use: `0xA600..=0xA7FF`, `0xAD00..=0xAFFF`, `0xB200..=0xBFFF`,
    /// `0xC300..=0xCEFF`, `0xFB00..=0xFCFF`
    LegislativeUse(LegislativeUseDid),
    /// Network configuration data for tractor-trailer applications: `0xF000..=0xF00F`
    TractorTrailerNetworkConfiguration(TractorTrailerNetworkConfigurationDid),
    /// Identification option, vehicle manufacturer specific: `0xF100..=0xF17F`, `0xF1A0..=0xF1EF`
    IdentificationVehicleManufacturerSpecific(IdentificationVehicleManufacturerSpecificDid),
    /// Identification option, system supplier specific: `0xF1F0..=0xF1FF`
    IdentificationSystemSupplierSpecific(IdentificationSystemSupplierSpecificDid),
    /// Periodic data identifier `0xF200 | n`, where `n` is the identifier used by
    /// `ReadDataByPeriodicIdentifier` (SID 0x2A)
    Periodic(u8),
    /// Dynamically defined data identifier `0xF300 | n`, see `DynamicallyDefineDataIdentifier` (SID 0x2C)
    DynamicallyDefined(u8),
    /// OBD data identifier: `0xF400..=0xF5FF`, `0xF700..=0xF7FF`
    Obd(ObdDid),
    /// OBD monitor data identifier `0xF600 | n`
    ObdMonitor(u8),
    /// OBD info type data identifier `0xF800 | n`
    ObdInfoType(u8),
    /// Tachograph data identifier `0xF900 | n`
    Tachograph(u8),
    /// Airbag deployment: `0xFA00..=0xFA0F`
    AirbagDeployment(AirbagDeploymentDid),
    /// Event data recorder (EDR) entry: `0xFA13..=0xFA18`
    EdrEntry(EdrEntryDid),
    /// Safety system: `0xFA19..=0xFAFF`
    SafetySystem(SafetySystemDid),
    /// System supplier specific: `0xFD00..=0xFEFF`
    SystemSupplierSpecific(SystemSupplierSpecificDid),
}

impl DataIdentifierWord {
    /// Convert a raw 16-bit data identifier. Every value maps to exactly one variant.
    #[must_use]
    pub const fn new(did: u16) -> Self {
        if let Some(v) = DataIdentifier::from_repr(did) {
            return Self::Standard(v);
        }
        let [high, low] = did.to_be_bytes();
        match high {
            0xF2 => return Self::Periodic(low),
            0xF3 => return Self::DynamicallyDefined(low),
            0xF6 => return Self::ObdMonitor(low),
            0xF8 => return Self::ObdInfoType(low),
            0xF9 => return Self::Tachograph(low),
            _ => {}
        }
        if let Some(v) = VehicleManufacturerSpecificDid::new(did) {
            return Self::VehicleManufacturerSpecific(v);
        }
        if let Some(v) = LegislativeUseDid::new(did) {
            return Self::LegislativeUse(v);
        }
        if let Some(v) = TractorTrailerNetworkConfigurationDid::new(did) {
            return Self::TractorTrailerNetworkConfiguration(v);
        }
        if let Some(v) = IdentificationVehicleManufacturerSpecificDid::new(did) {
            return Self::IdentificationVehicleManufacturerSpecific(v);
        }
        if let Some(v) = IdentificationSystemSupplierSpecificDid::new(did) {
            return Self::IdentificationSystemSupplierSpecific(v);
        }
        if let Some(v) = ObdDid::new(did) {
            return Self::Obd(v);
        }
        if let Some(v) = AirbagDeploymentDid::new(did) {
            return Self::AirbagDeployment(v);
        }
        if let Some(v) = EdrEntryDid::new(did) {
            return Self::EdrEntry(v);
        }
        if let Some(v) = SafetySystemDid::new(did) {
            return Self::SafetySystem(v);
        }
        if let Some(v) = SystemSupplierSpecificDid::new(did) {
            return Self::SystemSupplierSpecific(v);
        }
        // All remaining values are ISO/SAE reserved (verified by the `partition` test).
        // Constructing it directly avoids an unreachable panic path.
        Self::IsoSaeReserved(IsoSaeReservedDid(did))
    }

    /// Returns the raw 16-bit data identifier.
    #[must_use]
    pub const fn get(self) -> u16 {
        match self {
            Self::Standard(v) => v.to_repr(),
            Self::Periodic(low) => u16::from_be_bytes([0xF2, low]),
            Self::DynamicallyDefined(low) => u16::from_be_bytes([0xF3, low]),
            Self::ObdMonitor(low) => u16::from_be_bytes([0xF6, low]),
            Self::ObdInfoType(low) => u16::from_be_bytes([0xF8, low]),
            Self::Tachograph(low) => u16::from_be_bytes([0xF9, low]),
            Self::IsoSaeReserved(v) => v.get(),
            Self::VehicleManufacturerSpecific(v) => v.get(),
            Self::LegislativeUse(v) => v.get(),
            Self::TractorTrailerNetworkConfiguration(v) => v.get(),
            Self::IdentificationVehicleManufacturerSpecific(v) => v.get(),
            Self::IdentificationSystemSupplierSpecific(v) => v.get(),
            Self::Obd(v) => v.get(),
            Self::AirbagDeployment(v) => v.get(),
            Self::EdrEntry(v) => v.get(),
            Self::SafetySystem(v) => v.get(),
            Self::SystemSupplierSpecific(v) => v.get(),
        }
    }

    /// The variant name, used by `Debug` and `defmt::Format`
    const fn name(self) -> &'static str {
        match self {
            Self::Standard(_) => "Standard",
            Self::IsoSaeReserved(_) => "IsoSaeReserved",
            Self::VehicleManufacturerSpecific(_) => "VehicleManufacturerSpecific",
            Self::LegislativeUse(_) => "LegislativeUse",
            Self::TractorTrailerNetworkConfiguration(_) => "TractorTrailerNetworkConfiguration",
            Self::IdentificationVehicleManufacturerSpecific(_) => {
                "IdentificationVehicleManufacturerSpecific"
            }
            Self::IdentificationSystemSupplierSpecific(_) => "IdentificationSystemSupplierSpecific",
            Self::Periodic(_) => "Periodic",
            Self::DynamicallyDefined(_) => "DynamicallyDefined",
            Self::Obd(_) => "Obd",
            Self::ObdMonitor(_) => "ObdMonitor",
            Self::ObdInfoType(_) => "ObdInfoType",
            Self::Tachograph(_) => "Tachograph",
            Self::AirbagDeployment(_) => "AirbagDeployment",
            Self::EdrEntry(_) => "EdrEntry",
            Self::SafetySystem(_) => "SafetySystem",
            Self::SystemSupplierSpecific(_) => "SystemSupplierSpecific",
        }
    }

    /// The `u8` payload of the variants that cover a whole high byte
    const fn low_byte(self) -> Option<u8> {
        match self {
            Self::Periodic(v)
            | Self::DynamicallyDefined(v)
            | Self::ObdMonitor(v)
            | Self::ObdInfoType(v)
            | Self::Tachograph(v) => Some(v),
            _ => None,
        }
    }
}

impl From<u16> for DataIdentifierWord {
    fn from(did: u16) -> Self {
        Self::new(did)
    }
}

impl From<DataIdentifierWord> for u16 {
    fn from(value: DataIdentifierWord) -> Self {
        value.get()
    }
}

impl From<DataIdentifier> for DataIdentifierWord {
    fn from(value: DataIdentifier) -> Self {
        Self::Standard(value)
    }
}

impl PartialOrd for DataIdentifierWord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DataIdentifierWord {
    fn cmp(&self, other: &Self) -> Ordering {
        self.get().cmp(&other.get())
    }
}

impl fmt::Debug for DataIdentifierWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (*self, self.low_byte()) {
            // Like `ByteWrapper`, delegate standard values to the inner type.
            (Self::Standard(v), _) => fmt::Debug::fmt(&v, f),
            (_, Some(low)) => write!(f, "{}({low:#04X})", self.name()),
            (_, None) => write!(f, "{}({:#06X})", self.name(), self.get()),
        }
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for DataIdentifierWord {
    fn format(&self, fmt: defmt::Formatter) {
        match (*self, self.low_byte()) {
            // Derived `Format::format` is `unreachable!()`: delegate via `write!` like defmt itself does.
            (Self::Standard(v), _) => defmt::write!(fmt, "{}", v),
            (_, Some(low)) => defmt::write!(fmt, "{=str}({=u8:#04X})", self.name(), low),
            (_, None) => defmt::write!(fmt, "{=str}({=u16:#06X})", self.name(), self.get()),
        }
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitEncode<E, Ctx> for DataIdentifierWord {
    fn encode<W>(&self, write: &mut W, ctx: &mut Ctx, (): ()) -> bin_proto::Result<()>
    where
        W: bin_proto::BitWrite + ?Sized,
    {
        <u16 as bin_proto::BitEncode<E, _>>::encode(&self.get(), write, ctx, ())
    }
}

#[cfg(feature = "bin-proto")]
impl<E: bin_proto::Endianness, Ctx> bin_proto::BitDecode<E, Ctx> for DataIdentifierWord {
    fn decode<R>(read: &mut R, ctx: &mut Ctx, (): ()) -> bin_proto::Result<Self>
    where
        R: bin_proto::BitRead + ?Sized,
    {
        <u16 as bin_proto::BitDecode<E, _>>::decode(read, ctx, ()).map(Self::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `u16` is a standardized identifier or belongs to exactly one range,
    /// and converts to and from `DataIdentifierWord` without loss.
    #[test]
    fn partition() {
        for did in 0..=u16::MAX {
            let [high, _] = did.to_be_bytes();
            let matches = [
                DataIdentifier::from_repr(did).is_some(),
                matches!(high, 0xF2 | 0xF3 | 0xF6 | 0xF8 | 0xF9),
                IsoSaeReservedDid::new(did).is_some(),
                VehicleManufacturerSpecificDid::new(did).is_some(),
                LegislativeUseDid::new(did).is_some(),
                TractorTrailerNetworkConfigurationDid::new(did).is_some(),
                IdentificationVehicleManufacturerSpecificDid::new(did).is_some(),
                IdentificationSystemSupplierSpecificDid::new(did).is_some(),
                ObdDid::new(did).is_some(),
                AirbagDeploymentDid::new(did).is_some(),
                EdrEntryDid::new(did).is_some(),
                SafetySystemDid::new(did).is_some(),
                SystemSupplierSpecificDid::new(did).is_some(),
            ];
            let count = matches.iter().filter(|v| **v).count();
            assert_eq!(1, count, "{did:#06X} matches {count} ranges");

            let word = DataIdentifierWord::from(did);
            assert_eq!(did, word.get(), "{did:#06X} → {word:?}");
            assert_eq!(did, u16::from(word));
            if let DataIdentifierWord::IsoSaeReserved(v) = word {
                assert_eq!(IsoSaeReservedDid::new(did), Some(v));
            }
        }
    }

    #[test]
    fn spot_values() {
        use DataIdentifierWord as W;
        assert_eq!(W::from(0xF190), W::Standard(DataIdentifier::Vin));
        assert_eq!(
            W::from(DataIdentifier::Vin),
            W::Standard(DataIdentifier::Vin)
        );
        assert_eq!(W::from(0xF205), W::Periodic(0x05));
        assert_eq!(W::from(0xF3FF), W::DynamicallyDefined(0xFF));
        assert_eq!(W::from(0xF601), W::ObdMonitor(0x01));
        assert_eq!(W::from(0xF802), W::ObdInfoType(0x02));
        assert_eq!(W::from(0xF900), W::Tachograph(0x00));
        assert!(matches!(W::from(0x0000), W::IsoSaeReserved(_)));
        assert!(matches!(W::from(0xFFFF), W::IsoSaeReserved(_)));
        assert!(matches!(W::from(0x1234), W::VehicleManufacturerSpecific(_)));
        assert!(matches!(W::from(0xFA13), W::EdrEntry(_)));
        assert!(matches!(W::from(0xFE00), W::SystemSupplierSpecific(_)));
        assert!(W::from(0x0001) < W::from(0xF190));
        assert!(W::Periodic(0xFF) < W::DynamicallyDefined(0x00));
        assert_eq!("Standard", W::Standard(DataIdentifier::Vin).name());
        assert_eq!(None, W::Standard(DataIdentifier::Vin).low_byte());
    }

    #[test]
    fn range_types() {
        let did = VehicleManufacturerSpecificDid::new(0x1234).unwrap();
        assert_eq!(0x1234, did.get());
        assert_eq!(0x1234, u16::from(did));
        assert_eq!(Ok(did), VehicleManufacturerSpecificDid::try_from(0x1234));
        assert_eq!(
            DataIdentifierWord::VehicleManufacturerSpecific(did),
            DataIdentifierWord::from(did)
        );
        assert!(VehicleManufacturerSpecificDid::new(0xF190).is_none());
        assert!(VehicleManufacturerSpecificDid::try_from(0xA600).is_err());
        assert!(EdrEntryDid::new(0xFA12).is_none());
        assert!(EdrEntryDid::new(0xFA19).is_none());
    }

    /// One value per variant, with its `Debug` representation
    #[cfg(feature = "std")]
    const VARIANTS: [(u16, &str); 17] = [
        (0xF190, "Vin"),
        (0x0001, "IsoSaeReserved(0x0001)"),
        (0x1234, "VehicleManufacturerSpecific(0x1234)"),
        (0xA600, "LegislativeUse(0xA600)"),
        (0xF00F, "TractorTrailerNetworkConfiguration(0xF00F)"),
        (0xF1A0, "IdentificationVehicleManufacturerSpecific(0xF1A0)"),
        (0xF1F0, "IdentificationSystemSupplierSpecific(0xF1F0)"),
        (0xF205, "Periodic(0x05)"),
        (0xF3FF, "DynamicallyDefined(0xFF)"),
        (0xF700, "Obd(0xF700)"),
        (0xF601, "ObdMonitor(0x01)"),
        (0xF802, "ObdInfoType(0x02)"),
        (0xF900, "Tachograph(0x00)"),
        (0xFA00, "AirbagDeployment(0xFA00)"),
        (0xFA13, "EdrEntry(0xFA13)"),
        (0xFA19, "SafetySystem(0xFA19)"),
        (0xFE00, "SystemSupplierSpecific(0xFE00)"),
    ];

    #[test]
    #[cfg(feature = "std")]
    fn debug_all_variants() {
        let mut names = std::collections::BTreeSet::new();
        for (did, expected) in VARIANTS {
            let word = DataIdentifierWord::from(did);
            assert_eq!(expected, format!("{word:?}"), "{did:#06X}");
            assert!(names.insert(word.name()), "{did:#06X}: duplicate variant");
        }
    }

    #[test]
    #[cfg(feature = "std")]
    fn debug() {
        let fmt = |did: u16| format!("{:?}", DataIdentifierWord::from(did));
        assert_eq!("Vin", fmt(0xF190));
        assert_eq!("Periodic(0x05)", fmt(0xF205));
        assert_eq!("VehicleManufacturerSpecific(0x1234)", fmt(0x1234));
        assert_eq!("IsoSaeReserved(0x0001)", fmt(0x0001));
        assert_eq!(
            "VehicleManufacturerSpecificDid(0x1234)",
            format!("{:?}", VehicleManufacturerSpecificDid::new(0x1234).unwrap())
        );
    }

    #[cfg(all(feature = "defmt", feature = "std"))]
    fn defmt_bytes<T: defmt::Format>(value: &T) -> Vec<u8> {
        let _ = defmt::export::fetch_bytes();
        defmt::Format::format(value, defmt::export::make_formatter());
        defmt::export::fetch_bytes()
    }

    #[test]
    #[cfg(all(feature = "defmt", feature = "std"))]
    fn defmt() {
        fn contains(haystack: &[u8], needle: &[u8]) -> bool {
            haystack.windows(needle.len()).any(|w| w == needle)
        }

        // Derived impls can only be formatted via `export::fmt` (tag index + data), see
        // https://github.com/knurling-rs/defmt/issues/963#issuecomment-7708488499
        let _ = defmt::export::fetch_bytes();
        defmt::export::fmt(&DataIdentifier::Vin);
        let direct = defmt::export::fetch_bytes();
        // `Standard` values delegate to `DataIdentifier`: "{}" index, then the same tag index + data
        let wrapped = defmt_bytes(&DataIdentifierWord::from(0xF190));
        assert_eq!(3, direct.len());
        assert_eq!(5, wrapped.len());
        assert_eq!(direct[2], wrapped[4]);

        let bytes = defmt_bytes(&DataIdentifierWord::Periodic(0x05));
        assert!(contains(&bytes, b"Periodic"));
        assert_eq!(Some(&0x05), bytes.last());

        let bytes = defmt_bytes(&DataIdentifierWord::from(0x1234));
        assert!(contains(&bytes, b"VehicleManufacturerSpecific"));
        assert!(bytes.ends_with(&[0x34, 0x12]));

        let bytes = defmt_bytes(&VehicleManufacturerSpecificDid::new(0x1234).unwrap());
        assert!(contains(&bytes, b"VehicleManufacturerSpecificDid"));
        assert!(bytes.ends_with(&[0x34, 0x12]));
    }

    #[test]
    #[cfg(all(feature = "serde", feature = "std"))]
    fn serde() {
        let word = DataIdentifierWord::Periodic(0x05);
        assert_eq!("61957", serde_json::to_string(&word).unwrap());
        assert_eq!(word, serde_json::from_str("61957").unwrap());

        let did = VehicleManufacturerSpecificDid::new(0x1234).unwrap();
        assert_eq!("4660", serde_json::to_string(&did).unwrap());
        assert_eq!(did, serde_json::from_str("4660").unwrap());
        assert!(serde_json::from_str::<VehicleManufacturerSpecificDid>("61840").is_err());
    }
}
