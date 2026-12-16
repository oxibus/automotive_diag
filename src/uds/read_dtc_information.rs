#[cfg(doc)]
use crate::uds::UdsCommand;
use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, DtcSubFunction, DtcSubFunctionByte, display = @"17847641857695120944");
python_test!(
    uds,
    DtcSubFunction,
    ReportNumberOfDtcByStatusMask,
    ReportDtcByStatusMask
);

/// [`UdsCommand::ReadDTCInformation`] sub-function definitions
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
#[non_exhaustive]
pub enum DtcSubFunction {
    /// This function takes a 1-byte DTCStatusMask
    ReportNumberOfDtcByStatusMask = 0x01,
    /// This function takes a 1-byte DTCStatusMask
    ReportDtcByStatusMask = 0x02,
    /// This function takes a 1-byte DTCStatusMask
    ReportMirrorMemoryDtcByStatusMask = 0x0F,
    /// This function takes a 1-byte DTCStatusMask
    ReportNumberOfMirrorMemoryDtcByStatusMask = 0x11,
    /// This function takes a 1-byte DTCStatusMask
    ReportNumberOfEmissionsRelatedObdDtcByStatusMask = 0x12,
    /// This function takes a 1-byte DTCStatusMask
    ReportEmissionsRelatedObdDtcByStatusMask = 0x13,

    /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCSnapshotRecordNumber
    ReportDtcSnapshotIdentifier = 0x03,
    /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCSnapshotRecordNumber
    ReportDtcSnapshotRecordByDtcNumber = 0x04,

    /// This function takes a 1-byte DTCSnapshotRecordNumber
    ReportDtcSnapshotRecordByRecordNumber = 0x05,

    /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCExtendedDataRecordNumber
    ReportDtcExtendedDataRecordByDtcNumber = 0x06,
    /// This function takes a 3-byte DTCMaskRecord and a 1-byte DTCExtendedDataRecordNumber
    ReportMirrorMemoryDtcExtendedDataRecordByDtcNumber = 0x10,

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
    /// Report DTC extended data records by record number
    ReportDtcExtendedDataRecordByRecordNumber = 0x16,
    /// Report DTCs in a user-defined memory by status mask
    ReportUserDefMemoryDtcByStatusMask = 0x17,
    /// Report DTC snapshot records in a user-defined memory by DTC number
    ReportUserDefMemoryDtcSnapshotRecordByDtcNumber = 0x18,
    /// Report DTC extended data records in a user-defined memory by DTC number
    ReportUserDefMemoryDtcExtendedDataRecordByDtcNumber = 0x19,
    /// Report DTCs that support a given extended data record
    ///
    /// ISO 14229-1:2020 name: reportDTCExtendedDataRecordIdentification
    /// (also known as reportSupportedDTCExtDataRecord).
    ReportDtcExtendedDataRecordIdentification = 0x1A,
    /// Report WWH-OBD DTCs by mask record
    ReportWwhObdDtcByMaskRecord = 0x42,
    /// Report WWH-OBD DTCs with permanent status
    ReportWwhObdDtcWithPermanentStatus = 0x55,
    /// Report DTC information by DTC readiness group identifier
    ReportDtcInformationByDtcReadinessGroupIdentifier = 0x56,
}

#[cfg(test)]
mod tests {
    use crate::uds::DtcSubFunction;

    #[test]
    fn new_variant_values() {
        assert_eq!(
            u8::from(DtcSubFunction::ReportDtcExtendedDataRecordByRecordNumber),
            0x16
        );
        assert_eq!(
            u8::from(DtcSubFunction::ReportUserDefMemoryDtcByStatusMask),
            0x17
        );
        assert_eq!(
            u8::from(DtcSubFunction::ReportUserDefMemoryDtcSnapshotRecordByDtcNumber),
            0x18
        );
        assert_eq!(
            u8::from(DtcSubFunction::ReportUserDefMemoryDtcExtendedDataRecordByDtcNumber),
            0x19
        );
        assert_eq!(
            u8::from(DtcSubFunction::ReportDtcExtendedDataRecordIdentification),
            0x1A
        );
        assert_eq!(u8::from(DtcSubFunction::ReportWwhObdDtcByMaskRecord), 0x42);
        assert_eq!(
            u8::from(DtcSubFunction::ReportWwhObdDtcWithPermanentStatus),
            0x55
        );
        assert_eq!(
            u8::from(DtcSubFunction::ReportDtcInformationByDtcReadinessGroupIdentifier),
            0x56
        );
    }

    #[test]
    fn unassigned_codes_are_not_variants() {
        assert!(DtcSubFunction::try_from(0x1B).is_err());
        assert!(DtcSubFunction::try_from(0x57).is_err());
    }
}
