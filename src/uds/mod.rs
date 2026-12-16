//! Module for [Unified Diagnostic Services](https://en.wikipedia.org/wiki/Unified_Diagnostic_Services) - ISO-14229-1

mod access_timing;
mod authentication;
mod authentication_return;
mod comm_control;
mod comm_level;
mod commands;
mod data_definition_type;
mod data_identifier;
mod dtc_format;
mod dtc_group;
mod dtc_setting_type;
mod dtc_status;
mod edition;
mod errors;
mod file_transfer_mode;
mod format_identifiers;
mod input_output_control_parameter;
mod link_control_mode_identifier;
mod link_control_type;
mod periodic_transmission_mode;
mod read_dtc_information;
mod reset_types;
mod response_on_event;
mod routine;
mod scaling_byte;
mod scaling_byte_ext;
mod scaling_formula_identifier;
mod security_access;
mod session_types;
mod sub_function;

pub use access_timing::*;
pub use authentication::*;
pub use authentication_return::*;
pub use comm_control::*;
pub use comm_level::*;
pub use commands::*;
pub use data_definition_type::*;
pub use data_identifier::*;
pub use dtc_format::*;
pub use dtc_group::*;
pub use dtc_setting_type::*;
pub use dtc_status::*;
pub use edition::*;
pub use file_transfer_mode::*;
pub use format_identifiers::*;
pub use input_output_control_parameter::*;
pub use link_control_mode_identifier::*;
pub use link_control_type::*;
pub use periodic_transmission_mode::*;
pub use reset_types::*;
pub use response_on_event::*;
pub use routine::*;
pub use scaling_byte::*;
pub use scaling_byte_ext::*;
pub use scaling_formula_identifier::*;
pub use security_access::*;
pub use session_types::*;
pub use sub_function::*;

// Each edition has its own `UdsCommand`, `DtcSubFunction` and `UdsError` types (with their `*Byte`
// types), as the editions define different values. All other types do not differ
// between the editions that define them.

/// Types of ISO 14229-1:2006
pub mod iso2006 {
    pub use super::commands::iso2006::*;
    pub use super::errors::iso2006::*;
    pub use super::read_dtc_information::iso2006::*;
}

/// Types of ISO 14229-1:2013
pub mod iso2013 {
    pub use super::commands::iso2013::*;
    pub use super::errors::iso2013::*;
    pub use super::read_dtc_information::iso2013::*;
}

/// Types of ISO 14229-1:2020
pub mod iso2020 {
    pub use super::commands::iso2020::*;
    pub use super::errors::iso2020::*;
    pub use super::read_dtc_information::iso2020::*;
}
