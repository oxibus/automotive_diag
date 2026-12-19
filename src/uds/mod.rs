//! Module for [Unified Diagnostic Services](https://en.wikipedia.org/wiki/Unified_Diagnostic_Services) - ISO-14229-1

mod access_timing;
mod authentication;
mod authentication_return;
mod comm_control;
mod comm_level;
pub(crate) mod commands;
mod data_definition_type;
mod data_identifier;
mod dtc_format;
mod dtc_group;
mod dtc_record_number;
mod dtc_setting_type;
mod dtc_status;
mod edition;
mod event_window_time;
mod file_transfer_mode;
mod format_identifiers;
mod input_output_control_parameter;
mod link_control_mode_identifier;
mod link_control_type;
pub(crate) mod negative_response_code;
pub(crate) mod read_dtc_information;
mod reset_types;
mod response_on_event;
mod routine;
mod routine_identifier;
mod scaling_byte;
mod scaling_byte_ext;
mod scaling_formula_identifier;
mod security_access;
pub(crate) mod service_identifier;
mod session_types;
mod sub_function;
mod transmission_mode;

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
pub use dtc_record_number::*;
pub use dtc_setting_type::*;
pub use dtc_status::*;
pub use edition::*;
pub use event_window_time::*;
pub use file_transfer_mode::*;
pub use format_identifiers::*;
pub use input_output_control_parameter::*;
pub use link_control_mode_identifier::*;
pub use link_control_type::*;
pub use reset_types::*;
pub use response_on_event::*;
pub use routine::*;
pub use routine_identifier::*;
pub use scaling_byte::*;
pub use scaling_byte_ext::*;
pub use scaling_formula_identifier::*;
pub use security_access::*;
pub use session_types::*;
pub use sub_function::*;
pub use transmission_mode::*;

// Deprecated 0.1.x names, so upgrading users get a hint instead of an unresolved path.
// Remove in the next breaking release.

/// Use [`crate::uds2020::UdsServiceRequest`].
#[deprecated = "renamed to `UdsServiceRequest`, defined per edition in `automotive_diag::{uds2006, uds2013, uds2020}`"]
pub type UdsCommand = crate::uds2020::UdsServiceRequest;

/// Use [`crate::uds2020::UdsServiceRequestByte`].
#[deprecated = "renamed to `UdsServiceRequestByte`, defined per edition in `automotive_diag::{uds2006, uds2013, uds2020}`"]
pub type UdsCommandByte = crate::uds2020::UdsServiceRequestByte;

/// Use [`crate::uds2020::NegativeResponseCode`].
#[deprecated = "renamed to `NegativeResponseCode`, defined per edition in `automotive_diag::{uds2006, uds2013, uds2020}`"]
pub type UdsError = crate::uds2020::NegativeResponseCode;

/// Use [`crate::uds2020::NegativeResponseCodeByte`].
#[deprecated = "renamed to `NegativeResponseCodeByte`, defined per edition in `automotive_diag::{uds2006, uds2013, uds2020}`"]
pub type UdsErrorByte = crate::uds2020::NegativeResponseCodeByte;

/// Use [`TransmissionMode`].
#[deprecated = "renamed to `TransmissionMode`"]
pub type PeriodicTransmissionMode = TransmissionMode;

/// Use [`TransmissionModeByte`].
#[deprecated = "renamed to `TransmissionModeByte`"]
pub type PeriodicTransmissionModeByte = TransmissionModeByte;
