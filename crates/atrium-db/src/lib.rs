//! Lapisan database Caecilia Atrium (ADR-014).
//!
//! SQL hanya boleh ada di `src/repo/`.

pub mod connection;
pub mod migrate;
pub mod paths;
pub mod reader;
mod repo;
pub mod writer;

pub use reader::Db;
