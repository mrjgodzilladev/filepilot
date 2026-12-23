use std::ffi::{OsStr, OsString};
use std::os::fd::OwnedFd;
use std::path::PathBuf;

use fp_domain::RelPath;

use crate::error::FsError;
use crate::root::RootHandle;

/// Diretório-pai resolvido + nome final. O fd do pai é a âncora da operação.
#[derive(Debug)]
pub struct ResolvedParent {
    pub parent: OwnedFd,
    pub name: OsString,
}

#[cfg(target_os = "linux")]
fn resolve_linux(root_fd: &OwnedFd, parents: &[&OsStr], rel: &RelPath) -> Result<OwnedFd, FsError> {
    use fp_sys::linux::{
        EINVAL, ELOOP, ENOSYS, EXDEV, O_CLOEXEC, O_DIRECTORY, O_NOFOLLOW, O_PATH, RESOLVE_BENEATH,
        RESOLVE_NO_MAGICLINKS, RESOLVE_NO_SYMLINKS, openat, openat2,
    };
    use std::os::fd::AsFd;

    if parents.is_empty() {
        return root_fd.try_clone().map_err(Into::into);
    }
    let mut parent_path = PathBuf::new();
    for part in parents {
        parent_path.push(part);
    }
    let dir_flags = O_PATH | O_DIRECTORY | O_CLOEXEC;
    let attempt = openat2(
        root_fd.as_fd(),
        parent_path.as_os_str(),
        dir_flags as u64,
        RESOLVE_BENEATH | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_SYMLINKS,
    );
    match attempt {
        Ok(fd) => Ok(fd),
        Err(err) if err.raw_os_error() == Some(ENOSYS) || err.raw_os_error() == Some(EINVAL) => {
            // Kernel ou FS sem openat2: caminhada componente a componente.
            let mut fd = root_fd.try_clone()?;
            for part in parents {
                let next = openat(fd.as_fd(), part, dir_flags | O_NOFOLLOW, 0)?;
                fd = next;
            }
            Ok(fd)
        }
        Err(err) if err.raw_os_error() == Some(ELOOP) || err.raw_os_error() == Some(EXDEV) => {
            // ELOOP/EXDEV: symlink ou escape detectado.
            Err(FsError::PathPolicy(format!(
                "resolução de {rel} violaria a raiz (symlink ou escape)"
            )))
        }
        Err(err) => Err(err.into()),
    }
}

/// Resolve o diretório-pai de `rel` sob `root`, rejeitando `..`, symlinks e
/// escape. O componente final NÃO é resolvido (pode nem existir ainda).
pub fn resolve_parent(root: &RootHandle, rel: &RelPath) -> Result<ResolvedParent, FsError> {
    let components: Vec<&OsStr> = rel
        .as_path()
        .components()
        .map(std::path::Component::as_os_str)
        .collect();
    let Some((name, parents)) = components.split_last() else {
        return Err(FsError::PathPolicy("caminho vazio".into()));
    };
    #[cfg(target_os = "linux")]
    {
        let parent = resolve_linux(root.fd(), parents, rel)?;
        Ok(ResolvedParent {
            parent,
            name: (*name).to_os_string(),
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (root, name, parents);
        Err(FsError::UnsupportedPlatform)
    }
}
