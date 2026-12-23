//! Syscalls Linux necessárias ao núcleo de filesystem.
//!
//! Constantes vêm de `linux/openat2.h` e `fcntl.h`; a semântica está documentada
//! em `openat2(2)` e `rename(2)` (man-pages 6.20).

use std::ffi::{CString, OsStr};
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub const RESOLVE_NO_XDEV: u64 = 0x01;
pub const RESOLVE_NO_MAGICLINKS: u64 = 0x02;
pub const RESOLVE_NO_SYMLINKS: u64 = 0x04;
pub const RESOLVE_BENEATH: u64 = 0x08;
pub const RENAME_NOREPLACE: u32 = 1;

pub const O_PATH: i32 = libc::O_PATH;
pub const O_DIRECTORY: i32 = libc::O_DIRECTORY;
pub const O_CLOEXEC: i32 = libc::O_CLOEXEC;
pub const O_NOFOLLOW: i32 = libc::O_NOFOLLOW;
pub const O_RDONLY: i32 = libc::O_RDONLY;
pub const O_WRONLY: i32 = libc::O_WRONLY;
pub const O_CREAT: i32 = libc::O_CREAT;
pub const O_EXCL: i32 = libc::O_EXCL;
pub const ENOSYS: i32 = libc::ENOSYS;
pub const EINVAL: i32 = libc::EINVAL;
pub const ELOOP: i32 = libc::ELOOP;
pub const EXDEV: i32 = libc::EXDEV;
pub const EEXIST: i32 = libc::EEXIST;
pub const ENOENT: i32 = libc::ENOENT;
pub const EACCES: i32 = libc::EACCES;
pub const ENOSPC: i32 = libc::ENOSPC;

/// Metadados crus de `fstat(2)`/`lstat(2)`, independentes da ABI do libc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawStat {
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime_ns: i64,
    pub ctime_ns: i64,
    pub mode: u32,
    pub nlink: u64,
}

#[repr(C)]
struct OpenHow {
    flags: u64,
    mode: u64,
    resolve: u64,
}

fn cstring(value: &OsStr) -> io::Result<CString> {
    CString::new(value.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL no caminho"))
}

fn timespec_ns(sec: i64, nsec: i64) -> i64 {
    sec.saturating_mul(1_000_000_000).saturating_add(nsec)
}

// Os tipos dos campos de `libc::stat` variam por arquitetura e libc; os casts
// normalizam para a largura do domínio e são intencionais.
#[allow(clippy::unnecessary_cast)]
fn stat_from_libc(st: &libc::stat) -> RawStat {
    RawStat {
        dev: st.st_dev as u64,
        ino: st.st_ino as u64,
        size: st.st_size as u64,
        mtime_ns: timespec_ns(st.st_mtime as i64, st.st_mtime_nsec as i64),
        ctime_ns: timespec_ns(st.st_ctime as i64, st.st_ctime_nsec as i64),
        mode: st.st_mode as u32,
        nlink: st.st_nlink as u64,
    }
}

/// Abre um diretório-raiz com `O_PATH|O_DIRECTORY|O_CLOEXEC`.
pub fn open_root(path: &Path) -> io::Result<OwnedFd> {
    let c = cstring(path.as_os_str())?;
    // SAFETY: `c` é uma string C válida e terminada em NUL; `open` retorna um fd
    // novo ou -1, e nenhum ponteiro é retido após a chamada.
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` é um descritor recém-criado e de propriedade exclusiva desta função.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// `openat(2)` relativo a um descritor de diretório já validado.
pub fn openat(dirfd: BorrowedFd<'_>, name: &OsStr, flags: i32, mode: u32) -> io::Result<OwnedFd> {
    let c = cstring(name)?;
    // SAFETY: `dirfd` é válido enquanto `BorrowedFd` existir; `c` é C string válida;
    // a chamada não retém ponteiros.
    let fd = unsafe { libc::openat(dirfd.as_raw_fd(), c.as_ptr(), flags, mode) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fd recém-criado e de propriedade exclusiva.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// `openat2(2)` com flags de resolução restritivas.
pub fn openat2(
    dirfd: BorrowedFd<'_>,
    path: &OsStr,
    flags: u64,
    resolve: u64,
) -> io::Result<OwnedFd> {
    let c = cstring(path)?;
    let how = OpenHow {
        flags,
        mode: 0,
        resolve,
    };
    // SAFETY: `how` está totalmente inicializado e vive durante a chamada; `c` é
    // C string válida; o kernel copia `open_how` antes de retornar.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            dirfd.as_raw_fd(),
            c.as_ptr(),
            &how as *const OpenHow,
            std::mem::size_of::<OpenHow>(),
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fd recém-criado e de propriedade exclusiva.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as RawFd) })
}

/// `fstat(2)` de um descritor aberto.
pub fn fstat(fd: BorrowedFd<'_>) -> io::Result<RawStat> {
    // SAFETY: `libc::stat` é um tipo POD; zero-inicializá-lo é válido e `fstat`
    // preenche a estrutura quando retorna 0.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `fd` é válido e `st` aponta para memória de tamanho e alinhamento corretos.
    let rc = unsafe { libc::fstat(fd.as_raw_fd(), &mut st) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(stat_from_libc(&st))
}

/// `fstatat(..., AT_SYMLINK_NOFOLLOW)`: nunca segue o symlink final.
pub fn lstatat(dirfd: BorrowedFd<'_>, name: &OsStr) -> io::Result<RawStat> {
    let c = cstring(name)?;
    // SAFETY: mesma justificativa de `fstat`, com `AT_SYMLINK_NOFOLLOW` para não
    // resolver o componente final.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `dirfd` e `c` válidos; `st` corretamente dimensionado.
    let rc = unsafe {
        libc::fstatat(
            dirfd.as_raw_fd(),
            c.as_ptr(),
            &mut st,
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(stat_from_libc(&st))
}

/// `renameat2(2)` com `RENAME_NOREPLACE`: falha com `EEXIST` em vez de substituir.
pub fn renameat2_noreplace(
    old_dir: BorrowedFd<'_>,
    old_name: &OsStr,
    new_dir: BorrowedFd<'_>,
    new_name: &OsStr,
) -> io::Result<()> {
    let old_c = cstring(old_name)?;
    let new_c = cstring(new_name)?;
    // SAFETY: ambos os descritores estão vivos; as duas C strings são válidas e
    // terminadas em NUL; a chamada não retém ponteiros após retornar.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            old_dir.as_raw_fd(),
            old_c.as_ptr(),
            new_dir.as_raw_fd(),
            new_c.as_ptr(),
            RENAME_NOREPLACE,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// `unlinkat(2)` relativo a um descritor válido.
pub fn unlinkat(dirfd: BorrowedFd<'_>, name: &OsStr, flags: i32) -> io::Result<()> {
    let c = cstring(name)?;
    // SAFETY: descritor e C string válidos; sem retenção de ponteiros.
    let rc = unsafe { libc::unlinkat(dirfd.as_raw_fd(), c.as_ptr(), flags) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// `fsync(2)` de um descritor (arquivo ou diretório aberto para leitura).
pub fn fsync(fd: BorrowedFd<'_>) -> io::Result<()> {
    // SAFETY: fd válido; fsync não retém estado além do próprio descritor.
    let rc = unsafe { libc::fsync(fd.as_raw_fd()) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// `mkdirat(2)` com modo restritivo.
pub fn mkdirat(dirfd: BorrowedFd<'_>, name: &OsStr, mode: u32) -> io::Result<()> {
    let c = cstring(name)?;
    // SAFETY: descritor e C string válidos.
    let rc = unsafe { libc::mkdirat(dirfd.as_raw_fd(), c.as_ptr(), mode) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Número maior do `dev_t` no encoding glibc do Linux.
#[must_use]
pub fn major(dev: u64) -> u64 {
    ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff)
}

/// Número menor do `dev_t` no encoding glibc do Linux.
#[must_use]
pub fn minor(dev: u64) -> u64 {
    (dev & 0xff) | ((dev >> 12) & !0xff)
}
