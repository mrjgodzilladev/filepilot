#![deny(unsafe_code)]
//! Harness experimental M0. Não é biblioteca de produto: opera apenas em
//! fixtures temporárias e existe para provar invariantes de segurança.

pub mod executor;
pub mod fixture;
pub mod probe;

pub use executor::{ExecReport, HarnessError, execute_session, plan_move, plan_undo};
pub use fixture::{Fixture, assert_fixture_path};
pub use probe::RealProbe;
