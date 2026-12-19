edition_display_hash!(DtcSubFunction, @"[15619698418625473696, 3969689416867583477, 11468016967745805000]");

edition_enum! {
    /// [`UdsServiceRequest::ReadDtcInformation`] sub-function definitions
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
    #[allow(clippy::doc_markdown, clippy::enum_variant_names)]
    pub enum DtcSubFunction {
        /// This function takes a 1-byte DTCStatusMask
        ReportNumberOfDtcByStatusMask = 0x01,
        /// This function takes a 1-byte DTCStatusMask
        ReportDtcByStatusMask = 0x02,

        /// This function takes no additional arguments
        ReportDtcSnapshotIdentifier = 0x03,
        /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCSnapshotRecordNumber
        ReportDtcSnapshotRecordByDtcNumber = 0x04,

        /// This function takes a 1-byte DTCSnapshotRecordNumber
        ReportDtcSnapshotRecordByRecordNumber = 0x05,

        /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCExtendedDataRecordNumber
        ReportDtcExtendedDataRecordByDtcNumber = 0x06,

        /// This function takes a 1-byte DTCSeverityMask and a 1-byte DTCStatusMask
        ReportNumberOfDtcBySeverityMaskRecord = 0x07,
        /// This function takes a 1-byte DTCSeverityMask and a 1-byte DTCStatusMask
        ReportDtcBySeverityMaskRecord = 0x08,

        /// This function takes a 3-byte DTCMaskRecord
        ReportSeverityInformationOfDtc = 0x09,

        /// This function takes no additional arguments
        ReportSupportedDtc = 0x0A,
        /// This function takes no additional arguments
        ReportFirstTestFailedDtc = 0x0B,
        /// This function takes no additional arguments
        ReportFirstConfirmedDtc = 0x0C,
        /// This function takes no additional arguments
        ReportMostRecentTestFailedDtc = 0x0D,
        /// This function takes no additional arguments
        ReportMostRecentConfirmedDtc = 0x0E,
        /// This function takes no additional arguments
        ReportDtcFaultDetectionCounter = 0x14,
        /// This function takes no additional arguments
        ReportDtcWithPermanentStatus = 0x15,
    }
    until2013 {
        /// This function takes a 1-byte DTCStatusMask
        ReportMirrorMemoryDtcByStatusMask = 0x0F,
        /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCExtendedDataRecordNumber
        ReportMirrorMemoryDtcExtendedDataRecordByDtcNumber = 0x10,
        /// This function takes a 1-byte DTCStatusMask
        ReportNumberOfMirrorMemoryDtcByStatusMask = 0x11,
        /// This function takes a 1-byte DTCStatusMask
        ReportNumberOfEmissionsRelatedObdDtcByStatusMask = 0x12,
        /// This function takes a 1-byte DTCStatusMask
        ReportEmissionsRelatedObdDtcByStatusMask = 0x13,
    }
    since2013 {
        /// Report DTC extended data records by record number
        ReportDtcExtendedDataRecordByRecordNumber = 0x16,
        /// Report DTCs in a user-defined memory by status mask
        ReportUserDefMemoryDtcByStatusMask = 0x17,
        /// Report DTC snapshot records in a user-defined memory by DTC number
        ReportUserDefMemoryDtcSnapshotRecordByDtcNumber = 0x18,
        /// Report DTC extended data records in a user-defined memory by DTC number
        ReportUserDefMemoryDtcExtendedDataRecordByDtcNumber = 0x19,
        /// Report WWH-OBD DTCs by mask record
        ReportWwhObdDtcByMaskRecord = 0x42,
        /// Report WWH-OBD DTCs with permanent status
        ReportWwhObdDtcWithPermanentStatus = 0x55,
    }
    since2020 {
        /// Report DTCs that support a given extended data record
        ///
        /// ISO 14229-1:2020 name: reportDTCExtendedDataRecordIdentification
        /// (also known as reportSupportedDTCExtDataRecord).
        ReportDtcExtendedDataRecordIdentification = 0x1A,
        /// Report DTC information by DTC readiness group identifier
        ReportDtcInformationByDtcReadinessGroupIdentifier = 0x56,
    }
    macros {
        enum_wrapper!(DtcSubFunction, DtcSubFunctionByte);
        python_test!(DtcSubFunction, ReportNumberOfDtcByStatusMask, ReportDtcByStatusMask);
    }
}

#[cfg(test)]
mod tests {
    use crate::{uds2006, uds2013, uds2020};

    #[test]
    fn new_variant_values() {
        use uds2020::DtcSubFunction as F;

        assert_eq!(F::ReportDtcExtendedDataRecordByRecordNumber.to_repr(), 0x16);
        assert_eq!(F::ReportUserDefMemoryDtcByStatusMask.to_repr(), 0x17);
        assert_eq!(
            F::ReportUserDefMemoryDtcSnapshotRecordByDtcNumber.to_repr(),
            0x18
        );
        assert_eq!(
            F::ReportUserDefMemoryDtcExtendedDataRecordByDtcNumber.to_repr(),
            0x19
        );
        assert_eq!(F::ReportDtcExtendedDataRecordIdentification.to_repr(), 0x1A);
        assert_eq!(F::ReportWwhObdDtcByMaskRecord.to_repr(), 0x42);
        assert_eq!(F::ReportWwhObdDtcWithPermanentStatus.to_repr(), 0x55);
        assert_eq!(
            F::ReportDtcInformationByDtcReadinessGroupIdentifier.to_repr(),
            0x56
        );
    }

    #[test]
    fn unassigned_codes_are_not_variants() {
        assert!(uds2020::DtcSubFunction::try_from(0x1B).is_err());
        assert!(uds2020::DtcSubFunction::try_from(0x57).is_err());
    }

    #[test]
    fn editions() {
        // Removed in 2020
        assert!(uds2006::DtcSubFunction::from_repr(0x0F).is_some());
        assert!(uds2013::DtcSubFunction::from_repr(0x0F).is_some());
        assert!(uds2020::DtcSubFunction::from_repr(0x0F).is_none());
        // Added in 2013
        assert!(uds2006::DtcSubFunction::from_repr(0x42).is_none());
        assert!(uds2013::DtcSubFunction::from_repr(0x42).is_some());
        // Added in 2020
        assert!(uds2013::DtcSubFunction::from_repr(0x56).is_none());
        assert!(uds2020::DtcSubFunction::from_repr(0x56).is_some());
    }
}
