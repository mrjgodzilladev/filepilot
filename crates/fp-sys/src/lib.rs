#![allow(unsafe_code)]
//! Adaptadores isolados de syscalls.
//!
//! Este é o **único** crate do workspace autorizado a conter `unsafe`. Cada bloco
//! `unsafe` documenta o contrato de segurança que o torna correto. O restante do
//! workspace usa `#![deny(unsafe_code)]` e consome apenas estas APIs.

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "linux")]
pub use linux::{RawStat, major, minor};
