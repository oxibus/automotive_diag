#![cfg_attr(feature = "default", doc = include_str!("../README.md"))]
#![cfg_attr(not(feature = "std"), no_std)]

// It makes no sense to use this crate without at least one of the core features enabled
#[cfg(not(any(
    feature = "doip",
    feature = "kwp2000",
    feature = "obd2",
    feature = "uds",
)))]
compile_error!("At least one of the features `doip`, `kwp2000`, `obd2`, or `uds` must be enabled!");

// Declared first with `#[macro_use]`, so its macros can call each other by name.
#[macro_use]
mod utils;

#[cfg(feature = "doip")]
pub mod doip;
#[cfg(feature = "kwp2000")]
pub mod kwp2000;
#[cfg(feature = "obd2")]
pub mod obd2;
#[cfg(feature = "uds")]
pub mod uds;

// Each UDS edition has its own `UdsServiceRequest`, `UdsServiceResponse`, `DtcSubFunction`,
// `DataIdentifier`, `DataIdentifierWord`, `ResponseOnEventType`, `NegativeResponseCode` and `ServiceIdentifier` types (and `*Byte` and
// range types), as the editions define different values. All other UDS types are in `uds`.

/// [UDS](uds) types of ISO 14229-1:2006
#[cfg(feature = "uds")]
pub mod uds2006 {
    pub use crate::uds::commands::uds2006::*;
    pub use crate::uds::data_identifier::uds2006::*;
    pub use crate::uds::negative_response_code::uds2006::*;
    pub use crate::uds::read_dtc_information::uds2006::*;
    pub use crate::uds::response_on_event::uds2006::*;
    pub use crate::uds::service_identifier::uds2006::*;
}

/// [UDS](uds) types of ISO 14229-1:2013
#[cfg(feature = "uds")]
pub mod uds2013 {
    pub use crate::uds::commands::uds2013::*;
    pub use crate::uds::data_identifier::uds2013::*;
    pub use crate::uds::negative_response_code::uds2013::*;
    pub use crate::uds::read_dtc_information::uds2013::*;
    pub use crate::uds::response_on_event::uds2013::*;
    pub use crate::uds::service_identifier::uds2013::*;
}

/// [UDS](uds) types of ISO 14229-1:2020
#[cfg(feature = "uds")]
pub mod uds2020 {
    pub use crate::uds::commands::uds2020::*;
    pub use crate::uds::data_identifier::uds2020::*;
    pub use crate::uds::negative_response_code::uds2020::*;
    pub use crate::uds::read_dtc_information::uds2020::*;
    pub use crate::uds::response_on_event::uds2020::*;
    pub use crate::uds::service_identifier::uds2020::*;
}

pub use utils::ByteWrapper;

#[cfg(test)]
mod tests {

    #[test]
    #[cfg(feature = "uds")]
    fn spot_test() {
        use crate::uds2020::UdsServiceRequest::EcuReset;
        use crate::uds2020::{UdsServiceRequest, UdsServiceRequestByte};
        use crate::ByteWrapper::{Extended, Standard};

        assert_eq!(UdsServiceRequestByte::from(0x11), Standard(EcuReset));
        assert_eq!(UdsServiceRequest::from_repr(0x11), Some(EcuReset));
        assert_eq!(UdsServiceRequest::try_from(0x11), Ok(EcuReset));
        assert_eq!(EcuReset as u8, 0x11);
        assert_eq!(u8::from(EcuReset), 0x11);
        assert_eq!(u8::from(Standard(EcuReset)), 0x11);
        assert_eq!(UdsServiceRequestByte::from(EcuReset), Standard(EcuReset));

        assert!(UdsServiceRequest::from_repr(0x42).is_none());
        assert!(UdsServiceRequest::try_from(0x42).is_err());
        assert_eq!(UdsServiceRequestByte::from(0x42), Extended(0x42));
    }
}
