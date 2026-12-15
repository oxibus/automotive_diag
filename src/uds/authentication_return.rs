use crate::utils::{
    assert_display_hash, bin_proto_wrapper_test, enum_impls, python_test, range_enum,
};

enum_impls!(uds, AuthenticationReturnParameter, u8);
assert_display_hash!(AuthenticationReturnParameter, @"1104119698950816746");
bin_proto_wrapper_test!(
    uds,
    AuthenticationReturnParameter,
    AuthenticationReturnParameterByte
);

range_enum! {
    /// Any `authenticationReturnParameter` byte: either an [`AuthenticationReturnParameter`], or a value of one of its reserved or specific ranges.
    pub enum AuthenticationReturnParameterByte(u8) {
        /// A value defined by [`AuthenticationReturnParameter`]
        Standard(AuthenticationReturnParameter),
        /// Reserved by ISO/SAE: all values that are neither defined nor in another range
        else IsoSaeReserved(IsoSaeReservedAuthenticationReturn),
        /// Vehicle manufacturer specific: `0xA0..=0xCF`
        VehicleManufacturerSpecific(VehicleManufacturerSpecificAuthenticationReturn) = 0xA0..=0xCF,
        /// System supplier specific: `0xD0..=0xFE`
        SystemSupplierSpecific(SystemSupplierSpecificAuthenticationReturn) = 0xD0..=0xFE,
    }
}
python_test!(
    uds,
    AuthenticationReturnParameter,
    RequestAccepted,
    GeneralReject
);

/// `authenticationReturnParameter` values returned in positive responses of
/// [`UdsCommand::Authentication`](crate::uds::UdsCommand::Authentication).
///
/// Defined in ISO 14229-1:2020 Annex B.5, Table B.5.
///
/// The ranges 0xA0..=0xCF (vehicle manufacturer specific) and 0xD0..=0xFE (system supplier
/// specific) are not variants and appear as `AuthenticationReturnParameterByte::VehicleManufacturerSpecific` and
/// `AuthenticationReturnParameterByte::SystemSupplierSpecific`.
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
pub enum AuthenticationReturnParameter {
    /// Request accepted
    RequestAccepted = 0x00,
    /// General reject
    GeneralReject = 0x01,
    /// Authentication configuration APCE
    ///
    /// APCE = Authentication with PKI Certificate Exchange
    AuthenticationConfigurationApce = 0x02,
    /// Authentication configuration ACR with asymmetric cryptography
    ///
    /// ACR = Authentication with Challenge-Response
    AuthenticationConfigurationAcrWithAsymmetricCryptography = 0x03,
    /// Authentication configuration ACR with symmetric cryptography
    ///
    /// ACR = Authentication with Challenge-Response
    AuthenticationConfigurationAcrWithSymmetricCryptography = 0x04,
    /// De-authentication successful
    DeAuthenticationSuccessful = 0x10,
    /// Certificate verified, ownership verification necessary
    CertificateVerifiedOwnershipVerificationNecessary = 0x11,
    /// Ownership verified, authentication complete
    OwnershipVerifiedAuthenticationComplete = 0x12,
    /// Certificate verified
    CertificateVerified = 0x13,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values() {
        use AuthenticationReturnParameter as T;
        assert_eq!(T::RequestAccepted as u8, 0x00);
        assert_eq!(T::GeneralReject as u8, 0x01);
        assert_eq!(T::AuthenticationConfigurationApce as u8, 0x02);
        assert_eq!(
            T::AuthenticationConfigurationAcrWithAsymmetricCryptography as u8,
            0x03
        );
        assert_eq!(
            T::AuthenticationConfigurationAcrWithSymmetricCryptography as u8,
            0x04
        );
        assert_eq!(T::DeAuthenticationSuccessful as u8, 0x10);
        assert_eq!(
            T::CertificateVerifiedOwnershipVerificationNecessary as u8,
            0x11
        );
        assert_eq!(T::OwnershipVerifiedAuthenticationComplete as u8, 0x12);
        assert_eq!(T::CertificateVerified as u8, 0x13);
        for v in [0x05u8, 0x14, 0xA0, 0xD0, 0xFF] {
            assert!(T::try_from(v).is_err());
        }
    }
}
