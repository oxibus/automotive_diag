enum_wrapper!(obd2, ObdStandard, ObdStandardByte, display = @"15316493876571247237");
python_test!(obd2, ObdStandard, Obd2Carb, ObdEpa);

/// OBD Standard for PID 1C
#[allow(non_camel_case_types)]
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
#[allow(clippy::doc_markdown)]
#[non_exhaustive]
pub enum ObdStandard {
    /// OBD-II as defined by the CARB
    Obd2Carb = 1,
    /// OBD as defined by the EPA
    ObdEpa = 2,
    /// OBD and OBD-II
    ObdObd2 = 3,
    /// OBD-I
    Obd1 = 4,
    /// Not OBD Compliant
    NonCompliant = 5,
    /// Europe OBD
    Eobd = 6,
    /// Europe OBD and OBD-II
    EobdObd2 = 7,
    /// Europe OBD and OBD
    EobdObd = 8,
    /// Europe OBD, OBD and OBD-II
    EobdObdObd2 = 9,
    /// Japan OBD
    Jobd = 10,
    /// Japan OBD and OBD-II
    JobdObd2 = 11,
    /// Japan OBD and Europe OBD
    JobdEobd = 12,
    /// Japan OBD, Europe OBD and OBD-II
    JobdEobdObd2 = 13,
    /// Engine Manufacturer Diagnostics
    Emd = 17,
    /// Engine Manufacturer Diagnostics Enhanced
    EmdPlus = 18,
    /// Heavy Duty OBD (Child/Partial)
    HdObdC = 19,
    /// Heavy duty OBD
    HdObd = 20,
    /// World wide harmonized OBD
    WwhObd = 21,
    /// Heavy duty OBD Stage I without NOx control
    HdEobd1 = 23,
    /// Heavy duty OBD Stage I with NOx control
    HdEobd1N = 24,
    /// Heavy duty OBD Stage II without NOx control
    HdEobd2 = 25,
    /// Heavy duty OBD Stage II with NOx control
    HdEobd2N = 26,
    /// Heavy duty ZEV
    HdZev = 27,
    /// Brazil OBD Phase 1
    Obdbr1 = 28,
    /// Brazil OBD Phase 2 and 2+
    Obdbr2 = 29,
    /// Korean OBD
    Kobd = 30,
    /// Indian OBD-I
    Iobd1 = 31,
    /// Indian OBD-II
    Iobd2 = 32,
    /// Heavy duty Euro OBD Stage VI
    HdEobd4 = 33,
    /// OBD, OBD-II and heavy duty OBD
    ObdObd2HdObd = 34,
    /// Brazil OBD Phase 3
    Obdbr3 = 35,
}
