//! 3GPP R18 Radio Resource Control (RRC) Core Engine
//! 
//! This library provides a safety-critical implementation of the RRC protocol
//! layer for 5G NR (Release 18), focusing on URLLC and ultra-secure 
//! applications. It is entirely written in safe Rust.

#![no_std] // Ensure we don't depend on the standard library for embedded/safety-critical contexts.
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc; // For heap allocations where necessary (e.g., initialization), but discouraged in hot paths.

pub mod state_machine;
pub mod security;
pub mod asn1_wrapper;
