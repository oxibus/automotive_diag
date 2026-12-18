//! Record numbers used by [`ReportDTCInformation`](crate::uds2020::UdsServiceRequest::ReadDtcInformation)
//! (ISO 14229-1:2020 11.3, `DTCSnapshotRecordNumber`, `DTCStoredDataRecordNumber`,
//! `DTCExtDataRecordNumber` and their `UserDef` variants).
//!
//! Each `*Byte` type maps every `u8` to exactly one variant.

/// Generate the single-purpose standard enum of a record number: the values with a name.
macro_rules! record_number_std {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$var_meta:meta])* $variant:ident = $value:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[repr(u8)]
        #[derive(strum::FromRepr, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
        #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitEncode))]
        #[cfg_attr(feature = "bin-proto", derive(bin_proto::BitDecode))]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[cfg_attr(feature = "iter", derive(strum::EnumIter))]
        #[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, eq_int, from_py_object))]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[non_exhaustive]
        pub enum $name {
            $( $(#[$var_meta])* $variant = $value, )+
        }
    };
}

mod snapshot {
    record_number_std! {
        /// The named value of a `DTCSnapshotRecordNumber` / `DTCStoredDataRecordNumber`
        /// (see [`DtcRecordNumberByte`]).
        pub enum DtcRecordNumber {
            /// All records: `0xFF`
            AllRecords = 0xFF,
        }
    }
    enum_impls!(uds, DtcRecordNumber, u8);
    bin_proto_wrapper_test!(uds, DtcRecordNumber, DtcRecordNumberByte);

    range_enum! {
        /// Any `DTCSnapshotRecordNumber` or `DTCStoredDataRecordNumber` byte (ISO 14229-1:2020 11.3.5
        /// and 11.3.6; both share the same layout).
        ///
        /// For the user defined DTC memory, see [`UserDefDtcSnapshotRecordNumberByte`](crate::uds::UserDefDtcSnapshotRecordNumberByte).
        pub enum DtcRecordNumberByte(u8) {
            /// A value defined by [`DtcRecordNumber`]
            Standard(DtcRecordNumber),
            /// Vehicle manufacturer specific records: `0x01..=0xFE`
            VehicleManufacturerSpecific(VehicleManufacturerSpecificDtcRecordNumber) = 0x01..=0xFE,
            /// Reserved for legislative purposes: `0x00`
            else Legislative(LegislativeDtcRecordNumber),
        }
    }
}
pub use snapshot::*;

mod user_def_snapshot {
    record_number_std! {
        /// The named value of a `UserDefDTCSnapshotRecordNumber`
        /// (see [`UserDefDtcSnapshotRecordNumberByte`]).
        pub enum UserDefDtcSnapshotRecordNumber {
            /// All user defined snapshot records: `0xFF`
            AllRecords = 0xFF,
        }
    }
    enum_impls!(uds, UserDefDtcSnapshotRecordNumber, u8);
    bin_proto_wrapper_test!(
        uds,
        UserDefDtcSnapshotRecordNumber,
        UserDefDtcSnapshotRecordNumberByte
    );

    range_enum! {
        /// Any `UserDefDTCSnapshotRecordNumber` byte (ISO 14229-1:2020 11.3.5, user defined DTC memory).
        pub enum UserDefDtcSnapshotRecordNumberByte(u8) {
            /// A value defined by [`UserDefDtcSnapshotRecordNumber`]
            Standard(UserDefDtcSnapshotRecordNumber),
            /// Vehicle manufacturer specific records: `0x00..=0xFE`
            else VehicleManufacturerSpecific(VehicleManufacturerSpecificUserDefSnapshotRecordNumber),
        }
    }
}
pub use user_def_snapshot::*;

mod ext_data {
    record_number_std! {
        /// The named values of a `DTCExtDataRecordNumber` (see [`DtcExtDataRecordNumberByte`]).
        pub enum DtcExtDataRecordNumber {
            /// All regulated emissions OBD DTC extended data records: `0xFE`
            AllRegulatedEmissionsObd = 0xFE,
            /// All DTC extended data records: `0xFF`
            AllRecords = 0xFF,
        }
    }
    enum_impls!(uds, DtcExtDataRecordNumber, u8);
    bin_proto_wrapper_test!(uds, DtcExtDataRecordNumber, DtcExtDataRecordNumberByte);

    range_enum! {
        /// Any `DTCExtDataRecordNumber` byte (ISO 14229-1:2020 11.3.7, `DTCExtDataRecordNumber`
        /// definition). For the user defined DTC memory, see [`UserDefDtcExtDataRecordNumberByte`](crate::uds::UserDefDtcExtDataRecordNumberByte).
        pub enum DtcExtDataRecordNumberByte(u8) {
            /// A value defined by [`DtcExtDataRecordNumber`]
            Standard(DtcExtDataRecordNumber),
            /// Vehicle manufacturer specific records: `0x01..=0x8F`
            VehicleManufacturerSpecific(VehicleManufacturerSpecificDtcExtDataRecordNumber) = 0x01..=0x8F,
            /// Regulated emissions OBD DTC extended data records: `0x90..=0x9F`
            RegulatedEmissionsObd(RegulatedEmissionsObdDtcExtDataRecordNumber) = 0x90..=0x9F,
            /// Regulated (non-emissions) DTC extended data records: `0xA0..=0xEF`
            Regulated(RegulatedDtcExtDataRecordNumber) = 0xA0..=0xEF,
            /// Reserved by ISO/SAE: `0x00` and `0xF0..=0xFD`
            else IsoSaeReserved(IsoSaeReservedDtcExtDataRecordNumber),
        }
    }
}
pub use ext_data::*;

mod user_def_ext_data {
    record_number_std! {
        /// The named value of a `UserDefDTCExtDataRecordNumber`
        /// (see [`UserDefDtcExtDataRecordNumberByte`]).
        pub enum UserDefDtcExtDataRecordNumber {
            /// All user defined DTC extended data records: `0xFF`
            AllRecords = 0xFF,
        }
    }
    enum_impls!(uds, UserDefDtcExtDataRecordNumber, u8);
    bin_proto_wrapper_test!(
        uds,
        UserDefDtcExtDataRecordNumber,
        UserDefDtcExtDataRecordNumberByte
    );

    range_enum! {
        /// Any `UserDefDTCExtDataRecordNumber` byte (ISO 14229-1:2020 11.3.7, user defined DTC memory).
        pub enum UserDefDtcExtDataRecordNumberByte(u8) {
            /// A value defined by [`UserDefDtcExtDataRecordNumber`]
            Standard(UserDefDtcExtDataRecordNumber),
            /// Vehicle manufacturer specific records: `0x01..=0xFE`
            VehicleManufacturerSpecific(VehicleManufacturerSpecificUserDefDtcExtDataRecordNumber) = 0x01..=0xFE,
            /// Reserved by ISO/SAE: `0x00`
            else IsoSaeReserved(IsoSaeReservedUserDefDtcExtDataRecordNumber),
        }
    }
}
pub use user_def_ext_data::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        use DtcExtDataRecordNumberByte as E;
        use DtcRecordNumberByte as R;
        use UserDefDtcExtDataRecordNumberByte as U;
        use UserDefDtcSnapshotRecordNumberByte as S;
        assert!(matches!(E::from(0x00), E::IsoSaeReserved(_)));
        assert!(matches!(E::from(0x01), E::VehicleManufacturerSpecific(_)));
        assert!(matches!(E::from(0x8F), E::VehicleManufacturerSpecific(_)));
        assert!(matches!(E::from(0x90), E::RegulatedEmissionsObd(_)));
        assert!(matches!(E::from(0x9F), E::RegulatedEmissionsObd(_)));
        assert!(matches!(E::from(0xA0), E::Regulated(_)));
        assert!(matches!(E::from(0xEF), E::Regulated(_)));
        assert!(matches!(E::from(0xF0), E::IsoSaeReserved(_)));
        assert!(matches!(E::from(0xFD), E::IsoSaeReserved(_)));
        assert_eq!(
            E::from(0xFE),
            E::Standard(DtcExtDataRecordNumber::AllRegulatedEmissionsObd)
        );
        assert_eq!(
            E::from(0xFF),
            E::Standard(DtcExtDataRecordNumber::AllRecords)
        );

        assert!(matches!(R::from(0x00), R::Legislative(_)));
        assert!(matches!(R::from(0x01), R::VehicleManufacturerSpecific(_)));
        assert!(matches!(R::from(0xFE), R::VehicleManufacturerSpecific(_)));
        assert_eq!(R::from(0xFF), R::Standard(DtcRecordNumber::AllRecords));

        assert!(matches!(S::from(0x00), S::VehicleManufacturerSpecific(_)));
        assert!(matches!(S::from(0xFE), S::VehicleManufacturerSpecific(_)));
        assert!(matches!(S::from(0xFF), S::Standard(_)));

        assert!(matches!(U::from(0x00), U::IsoSaeReserved(_)));
        assert!(matches!(U::from(0x01), U::VehicleManufacturerSpecific(_)));
        assert!(matches!(U::from(0xFE), U::VehicleManufacturerSpecific(_)));
        assert!(matches!(U::from(0xFF), U::Standard(_)));
    }
}
