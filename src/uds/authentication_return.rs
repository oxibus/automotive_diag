use crate::utils::{enum_wrapper, python_test};

enum_wrapper!(uds, AuthenticationReturnParameter, AuthenticationReturnParameterByte, display = @"1104119698950816746");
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
/// specific) are not variants and appear as `AuthenticationReturnParameterByte::Extended`.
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
        assert_eq!(u8::from(T::RequestAccepted), 0x00);
        assert_eq!(u8::from(T::GeneralReject), 0x01);
        assert_eq!(u8::from(T::AuthenticationConfigurationApce), 0x02);
        assert_eq!(
            u8::from(T::AuthenticationConfigurationAcrWithAsymmetricCryptography),
            0x03
        );
        assert_eq!(
            u8::from(T::AuthenticationConfigurationAcrWithSymmetricCryptography),
            0x04
        );
        assert_eq!(u8::from(T::DeAuthenticationSuccessful), 0x10);
        assert_eq!(
            u8::from(T::CertificateVerifiedOwnershipVerificationNecessary),
            0x11
        );
        assert_eq!(u8::from(T::OwnershipVerifiedAuthenticationComplete), 0x12);
        assert_eq!(u8::from(T::CertificateVerified), 0x13);
        for v in [0x05u8, 0x14, 0xA0, 0xD0, 0xFF] {
            assert!(T::try_from(v).is_err());
        }
    }
}
