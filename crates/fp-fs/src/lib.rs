#![deny(unsafe_code)]
//! Abstrações de filesystem ancoradas por descritores.
//!
//! Nenhuma função aceita um caminho absoluto arbitrário para operar: raízes são
//! abertas uma vez e componentes são resolvidos relativos a descritores válidos.
//! Suporte de produção do MVP: Linux. Outras plataformas retornam
//! [`FsError::UnsupportedPlatform`] até terem adaptador próprio.

pub mod error;
pub mod hash;
pub mod identity;
pub mod rename;
pub mod resolve;
pub mod root;
pub mod sync;
pub mod volume;

pub use error::FsError;
pub use root::RootHandle;
