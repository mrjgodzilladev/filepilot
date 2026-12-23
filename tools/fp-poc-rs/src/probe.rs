//! Sonda real de filesystem para o protocolo de recuperação.

use std::path::Path;

use fp_domain::RelPath;
use fp_fs::{FsError, RootHandle, identity::identify_at, resolve::resolve_parent};
use fp_journal::{FsProbe, Observation};

#[derive(Debug, Default, Clone, Copy)]
pub struct RealProbe;

impl FsProbe for RealProbe {
    fn observe(&self, root: &Path, rel: &RelPath) -> Observation {
        let handle = match RootHandle::open(root) {
            Ok(handle) => handle,
            Err(err) => return Observation::failed(format!("raiz: {err}")),
        };
        let resolved = match resolve_parent(&handle, rel) {
            Ok(resolved) => resolved,
            Err(err) => return Observation::failed(format!("resolver: {err}")),
        };
        match identify_at(&resolved.parent, &resolved.name, true) {
            Ok(fingerprint) => Observation::present(fingerprint.identity, fingerprint.content),
            Err(FsError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                Observation::absent()
            }
            Err(err) => Observation::failed(err.to_string()),
        }
    }
}
