use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, TimingParameterAccessType, TimingParameterAccessTypeByte, display = @"11602094785632830351");
python_test!(
    uds,
    TimingParameterAccessType,
    ReadExtendedTimingParameterSet,
    SetTimingParametersToDefaultValues
);

/// [`UdsCommand::AccessTimingParameter`](crate::uds::UdsCommand::AccessTimingParameter) `timingParameterAccessType` sub-function values.
///
/// Defined in ISO 14229-1:2006 and ISO 14229-1:2013, removed from the 2020 edition.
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
pub enum TimingParameterAccessType {
    /// Read the extended timing parameter set
    ReadExtendedTimingParameterSet = 0x01,
    /// Set the timing parameters to their default values
    SetTimingParametersToDefaultValues = 0x02,
    /// Read the currently active timing parameters
    ReadCurrentlyActiveTimingParameters = 0x03,
    /// Set the timing parameters to the given values
    SetTimingParametersToGivenValues = 0x04,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values() {
        use TimingParameterAccessType as T;
        assert_eq!(u8::from(T::ReadExtendedTimingParameterSet), 0x01);
        assert_eq!(u8::from(T::SetTimingParametersToDefaultValues), 0x02);
        assert_eq!(u8::from(T::ReadCurrentlyActiveTimingParameters), 0x03);
        assert_eq!(u8::from(T::SetTimingParametersToGivenValues), 0x04);
        assert_eq!(
            T::try_from(0x03u8),
            Ok(T::ReadCurrentlyActiveTimingParameters)
        );
        assert!(T::try_from(0x00u8).is_err());
        assert!(T::try_from(0x05u8).is_err());
    }
}
