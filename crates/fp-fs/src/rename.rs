use std::ffi::OsStr;
use std::os::fd::{AsFd, OwnedFd};

use crate::error::FsError;

/// Publica `old_name` como `new_name` **sem sobrescrever**.
///
/// Usa `renameat2(RENAME_NOREPLACE)`. Se o FS não suportar a flag, falha com
/// [`FsError::RenameNoReplaceUnsupported`]; nunca degrada para `rename(2)` puro,
/// que substituiria o destino.
pub fn rename_noreplace(
    old_parent: &OwnedFd,
    old_name: &OsStr,
    new_parent: &OwnedFd,
    new_name: &OsStr,
) -> Result<(), FsError> {
    #[cfg(target_os = "linux")]
    {
        match fp_sys::linux::renameat2_noreplace(
            old_parent.as_fd(),
            old_name,
            new_parent.as_fd(),
            new_name,
        ) {
            Ok(()) => Ok(()),
            Err(err) if err.raw_os_error() == Some(fp_sys::linux::EINVAL) => {
                Err(FsError::RenameNoReplaceUnsupported)
            }
            Err(err) => Err(err.into()),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (old_parent, old_name, new_parent, new_name);
        Err(FsError::UnsupportedPlatform)
    }
}
