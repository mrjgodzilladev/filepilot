use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};

use crate::error::FsError;
/// Raiz autorizada aberta como descritor. Enquanto vivo, operações relativas são
/// ancoradas nela, não em strings de caminho.
#[derive(Debug)]
pub struct RootHandle {
    path: PathBuf,
    fd: OwnedFd,
}

impl RootHandle {
    pub fn open(path: &Path) -> Result<Self, FsError> {
        #[cfg(target_os = "linux")]
        {
            let fd = fp_sys::linux::open_root(path)?;
            Ok(Self {
                path: path.to_path_buf(),
                fd,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = path;
            Err(FsError::UnsupportedPlatform)
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn fd(&self) -> &OwnedFd {
        &self.fd
    }

    /// Duplica o descritor (e o caminho) para uso em outra thread. As duas
    /// instâncias compartilham o mesmo diretório subjacente.
    pub fn try_clone(&self) -> Result<Self, FsError> {
        Ok(Self {
            path: self.path.clone(),
            fd: self.fd.try_clone()?,
        })
    }

    /// Abre a própria raiz como diretório de leitura (`O_RDONLY|O_DIRECTORY`),
    /// sem seguir symlink.
    pub fn open_self_dir(&self) -> Result<OwnedFd, FsError> {
        #[cfg(target_os = "linux")]
        {
            fp_sys::linux::openat(
                self.fd.as_fd(),
                std::ffi::OsStr::new("."),
                fp_sys::linux::O_RDONLY | fp_sys::linux::O_DIRECTORY | fp_sys::linux::O_CLOEXEC,
                0,
            )
            .map_err(Into::into)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(FsError::UnsupportedPlatform)
        }
    }
}

/// Abre um filho diretório de um descritor de diretório já validado.
pub fn open_dir_child(parent: &OwnedFd, name: &std::ffi::OsStr) -> Result<OwnedFd, FsError> {
    #[cfg(target_os = "linux")]
    {
        fp_sys::linux::openat(
            parent.as_fd(),
            name,
            fp_sys::linux::O_RDONLY
                | fp_sys::linux::O_DIRECTORY
                | fp_sys::linux::O_NOFOLLOW
                | fp_sys::linux::O_CLOEXEC,
            0,
        )
        .map_err(Into::into)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (parent, name);
        Err(FsError::UnsupportedPlatform)
    }
}
