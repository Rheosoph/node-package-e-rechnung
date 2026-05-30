//! Flow-Like E-Rechnung WASM node package.
//!
//! Registered nodes live in `nodes/`; shared typed invoice schemas live in
//! `models.rs`. File and PDF values are represented with `FlowPath` handles.

pub mod models;
pub mod nodes;

use flow_like_wasm_sdk::*;

wasm_main!();
