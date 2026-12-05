//! The Open-EQMS demo application as a library, so that renderers (the command line in
//! `main.rs`, the native desktop renderer in `apps/open-eqms-desktop`) drive the same
//! application and View Models.

pub mod asset_model;
pub mod authorization;
pub mod cli;
pub mod clock;
pub mod crypto;
pub mod eight_d_model;
pub mod event_query_adapter;
pub mod evidence_model;
pub mod fmea_model;
pub mod history;
pub mod ids;
pub mod journal;
pub mod measurement_query_adapter;
pub mod outcome;
pub mod presentation;
pub mod quality_model;
pub mod query_adapter;
pub mod scenario;
pub mod session;
pub mod storage;
pub mod transaction_query_adapter;
pub mod view_model;

#[cfg(test)]
mod tests;
