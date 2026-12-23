//! Durabilidade de diretórios: `fsync` só funciona em descritor aberto para
//! leitura, não em `O_PATH`.

use std::os::fd::OwnedFd;

use crate::error::FsError;

/// `fsync` do diretório referenciado por `dir_fd` (aberto como `O_PATH`).
pub fn fsync_dir(dir_fd: &OwnedFd) -> Result<(), FsError> {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsFd;

        let readable = fp_sys::linux::openat(
            dir_fd.as_fd(),
            std::ffi::OsStr::new("."),
            fp_sys::linux::O_RDONLY | fp_sys::linux::O_DIRECTORY | fp_sys::linux::O_CLOEXEC,
            0,
        )?;
        fp_sys::linux::fsync(readable.as_fd())?;
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = dir_fd;
        Err(FsError::UnsupportedPlatform)
    }
}
