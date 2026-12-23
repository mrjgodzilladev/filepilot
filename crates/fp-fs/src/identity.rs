use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::{AsFd, OwnedFd};

use fp_domain::{FileFingerprint, FileIdentity};

use crate::error::FsError;
use crate::hash::hash_file;

fn to_identity(raw: fp_sys::RawStat) -> FileIdentity {
    FileIdentity {
        dev: raw.dev,
        ino: raw.ino,
        size: raw.size,
        mtime_ns: raw.mtime_ns,
        ctime_ns: raw.ctime_ns,
        mode: raw.mode,
        nlink: raw.nlink,
    }
}

/// `lstat` do componente final (nunca segue symlink).
pub fn lstat_at(parent: &OwnedFd, name: &OsStr) -> Result<FileIdentity, FsError> {
    #[cfg(target_os = "linux")]
    {
        let raw = fp_sys::linux::lstatat(parent.as_fd(), name)?;
        Ok(to_identity(raw))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (parent, name);
        Err(FsError::UnsupportedPlatform)
    }
}

fn open_regular(parent: &OwnedFd, name: &OsStr) -> Result<File, FsError> {
    #[cfg(target_os = "linux")]
    {
        let fd = fp_sys::linux::openat(
            parent.as_fd(),
            name,
            fp_sys::linux::O_RDONLY | fp_sys::linux::O_NOFOLLOW | fp_sys::linux::O_CLOEXEC,
            0,
        )?;
        Ok(File::from(fd))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (parent, name);
        Err(FsError::UnsupportedPlatform)
    }
}

fn identity_of_file(file: &File) -> Result<FileIdentity, FsError> {
    #[cfg(target_os = "linux")]
    {
        let raw = fp_sys::linux::fstat(file.as_fd())?;
        Ok(to_identity(raw))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = file;
        Err(FsError::UnsupportedPlatform)
    }
}

/// Identidade do objeto aberto (pelo descritor, não pelo caminho).
pub fn identity_of(file: &File) -> Result<FileIdentity, FsError> {
    identity_of_file(file)
}

/// Observa o componente final: identidade do objeto e, opcionalmente, hash do
/// conteúdo calculado **pelo descritor aberto**, não pelo caminho.
pub fn identify_at(parent: &OwnedFd, name: &OsStr, hash: bool) -> Result<FileFingerprint, FsError> {
    let path_identity = lstat_at(parent, name)?;
    if path_identity.is_symlink() {
        return Err(FsError::UnsupportedType("symlink".into()));
    }
    if !path_identity.is_regular() || !hash {
        return Ok(FileFingerprint {
            identity: path_identity,
            content: None,
        });
    }
    let mut file = open_regular(parent, name)?;
    let fd_identity = identity_of_file(&file)?;
    if !fd_identity.same_object(&path_identity) {
        return Err(FsError::IdentityChanged);
    }
    let content = hash_file(&mut file)?;
    Ok(FileFingerprint {
        identity: fd_identity,
        content: Some(content),
    })
}

/// Abre a origem com `O_NOFOLLOW` e confere identidade e conteúdo pelo fd.
pub fn open_verified_source(
    parent: &OwnedFd,
    name: &OsStr,
    expected: &FileFingerprint,
) -> Result<(File, FileFingerprint), FsError> {
    let mut file = open_regular(parent, name)?;
    let identity = identity_of_file(&file)?;
    if !identity.same_object(&expected.identity) {
        return Err(FsError::IdentityChanged);
    }
    let content = if expected.content.is_some() {
        Some(hash_file(&mut file)?)
    } else {
        None
    };
    if let (Some(now), Some(then)) = (&content, &expected.content)
        && (now.hex != then.hex || now.size != then.size)
    {
        return Err(FsError::ContentChanged);
    }
    Ok((file, FileFingerprint { identity, content }))
}

/// Revalida, imediatamente antes de um efeito que opera **por nome**, que o
/// nome ainda aponta para o objeto do descritor aberto.
///
/// Isto **reduz** a janela TOCTOU; não a elimina. Entre esta checagem e a
/// syscall seguinte (por exemplo `renameat2`) o nome ainda pode mudar. Falha
/// fechada com [`FsError::IdentityChanged`].
pub fn revalidate_source(parent: &OwnedFd, name: &OsStr, file: &File) -> Result<(), FsError> {
    let opened = identity_of_file(file)?;
    let named = lstat_at(parent, name)?;
    if !named.same_object(&opened) {
        return Err(FsError::IdentityChanged);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revalida_detecta_troca_de_nome() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("fp-fs-revalida-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), b"A").unwrap();
        let parent = fp_sys::linux::open_root(&dir).unwrap();
        let file = open_regular(&parent, OsStr::new("a.txt")).unwrap();

        revalidate_source(&parent, OsStr::new("a.txt"), &file).unwrap();

        std::fs::rename(dir.join("a.txt"), dir.join("guardado.txt")).unwrap();
        std::fs::write(dir.join("a.txt"), b"B").unwrap();
        let result = revalidate_source(&parent, OsStr::new("a.txt"), &file);
        assert!(matches!(result, Err(FsError::IdentityChanged)));

        drop(file);
        drop(parent);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
