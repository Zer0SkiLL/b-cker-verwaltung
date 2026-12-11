//! Datenkern der Mitgliederverwaltung: Speicherung, Abfragen, Import und Export.

pub mod ahv;
pub mod contact;
pub mod db;
pub mod error;
pub mod export;
pub mod export_full;
pub mod import;
pub mod model;
pub mod query;
pub mod repo;
pub mod storage;
pub mod text;

pub use error::{CoreError, Result};
