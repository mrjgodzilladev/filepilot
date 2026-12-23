#!/usr/bin/env python3
"""PoC descartável da fase zero: primitivas de filesystem ancorado por descritores.

NÃO É CÓDIGO DE PRODUTO. Vive fora da arquitetura definitiva e serve apenas para
produzir evidência experimental (ver docs/governance/phase-zero/12-relatorio-poc.md).

Alvo: Linux. Usa openat2(RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS|RESOLVE_NO_MAGICLINKS)
quando disponível e renameat2(RENAME_NOREPLACE) para publicação sem sobrescrita.
"""
from __future__ import annotations

import ctypes
import errno
import hashlib
import os
import platform
import stat
from contextlib import contextmanager
from dataclasses import asdict, dataclass

# --- constantes do kernel (linux/openat2.h, fcntl.h) -------------------------
RESOLVE_NO_XDEV = 0x01
RESOLVE_NO_MAGICLINKS = 0x02
RESOLVE_NO_SYMLINKS = 0x04
RESOLVE_BENEATH = 0x08
RENAME_NOREPLACE = 1
SYS_OPENAT2_X86_64 = 437


class PathPolicyError(Exception):
    """Caminho rejeitado pela política (traversal, symlink, tipo especial)."""


class Invalidated(Exception):
    """Identidade do arquivo mudou desde a prévia."""


class Conflict(Exception):
    """Destino passou a existir ou colidiu."""


class JournalFault(Exception):
    """Falha de journal injetada para teste."""


# --- camada de syscalls ------------------------------------------------------
_libc = ctypes.CDLL(None, use_errno=True)
_libc.syscall.restype = ctypes.c_long


class _OpenHow(ctypes.Structure):
    _fields_ = [
        ("flags", ctypes.c_uint64),
        ("mode", ctypes.c_uint64),
        ("resolve", ctypes.c_uint64),
    ]


_HAVE_OPENAT2: bool | None = None


def _openat2(dirfd: int, path: str, flags: int, resolve: int) -> int:
    how = _OpenHow(flags, 0, resolve)
    fd = _libc.syscall(
        ctypes.c_long(SYS_OPENAT2_X86_64),
        ctypes.c_int(dirfd),
        ctypes.c_char_p(os.fsencode(path)),
        ctypes.byref(how),
        ctypes.c_size_t(ctypes.sizeof(how)),
    )
    if fd < 0:
        err = ctypes.get_errno()
        raise OSError(err, os.strerror(err), path)
    return int(fd)


def _walk_open(root_fd: int, parts: list[str]) -> int:
    """Fallback portátil: caminha componente a componente com O_NOFOLLOW."""
    fd = os.dup(root_fd)
    try:
        for part in parts:
            nfd = os.open(part, os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = nfd
        return fd
    except BaseException:
        os.close(fd)
        raise


def split_rel(rel: str) -> list[str]:
    """Divide um caminho relativo e aplica a política MVP: sem '..', sem absoluto."""
    if not isinstance(rel, str) or rel == "" or "\0" in rel:
        raise PathPolicyError("caminho vazio ou com NUL")
    if rel.startswith("/") or (len(rel) > 1 and rel[1] == ":"):
        raise PathPolicyError("caminho absoluto não é permitido")
    parts = [p for p in rel.split("/") if p not in ("", ".")]
    if any(p == ".." for p in parts):
        raise PathPolicyError("travessia com '..' não é permitida no MVP")
    if not parts:
        raise PathPolicyError("caminho sem componente final")
    return parts


def open_parent(root_fd: int, rel: str) -> tuple[int, str]:
    """Abre o diretório-pai de `rel` ancorado em `root_fd`. Retorna (fd, nome final)."""
    global _HAVE_OPENAT2
    parts = split_rel(rel)
    parent = "/".join(parts[:-1]) or "."
    if platform.machine() == "x86_64" and _HAVE_OPENAT2 is not False:
        try:
            fd = _openat2(
                root_fd,
                parent,
                os.O_PATH | os.O_DIRECTORY,
                RESOLVE_BENEATH | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_SYMLINKS,
            )
            _HAVE_OPENAT2 = True
            return fd, parts[-1]
        except OSError as exc:
            if exc.errno in (errno.ENOSYS, errno.EINVAL):
                _HAVE_OPENAT2 = False
            elif exc.errno in (errno.ENOENT, errno.ENOTDIR):
                raise
            else:
                raise PathPolicyError(f"resolução ancorada rejeitou {rel!r}: {exc}") from exc
        else:
            _HAVE_OPENAT2 = True
    return _walk_open(root_fd, parts[:-1]), parts[-1]


@dataclass
class At:
    root_fd: int
    parent_fd: int
    name: str
    rel: str


@contextmanager
def at_path(root: str | os.PathLike, rel: str):
    """Contexto que resolve `rel` sob `root` e fecha os descritores ao final."""
    root_fd = os.open(root, os.O_PATH | os.O_DIRECTORY)
    parent_fd = -1
    try:
        parent_fd, name = open_parent(root_fd, rel)
        yield At(root_fd, parent_fd, name, rel)
    finally:
        if parent_fd >= 0:
            os.close(parent_fd)
        os.close(root_fd)


def lstat_at(at: At) -> os.stat_result:
    return os.stat(at.name, dir_fd=at.parent_fd, follow_symlinks=False)


def exists_at(at: At) -> bool:
    try:
        lstat_at(at)
        return True
    except (FileNotFoundError, NotADirectoryError):
        return False


def fsync_dir(dir_fd: int) -> None:
    fd = os.open(".", os.O_RDONLY | os.O_DIRECTORY, dir_fd=dir_fd)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def hash_fd(fd: int, limit: int | None = None) -> str:
    h = hashlib.sha256()
    os.lseek(fd, 0, os.SEEK_SET)
    remaining = limit
    while True:
        n = 1 << 20 if remaining is None else min(1 << 20, remaining)
        if n == 0:
            break
        chunk = os.read(fd, n)
        if not chunk:
            break
        h.update(chunk)
        if remaining is not None:
            remaining -= len(chunk)
    os.lseek(fd, 0, os.SEEK_SET)
    return h.hexdigest()


@dataclass(frozen=True)
class Ident:
    dev: int
    ino: int
    size: int
    mtime_ns: int
    ctime_ns: int
    mode: int
    nlink: int
    sha256: str | None = None

    @classmethod
    def from_stat(cls, st: os.stat_result, sha256: str | None = None) -> "Ident":
        return cls(st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns, st.st_mode, st.st_nlink, sha256)

    def to_dict(self) -> dict:
        return asdict(self)

    @classmethod
    def from_dict(cls, data: dict) -> "Ident":
        return cls(**data)

    def same_object(self, other: "Ident") -> bool:
        return (self.dev, self.ino, self.size, self.mtime_ns, self.ctime_ns) == (
            other.dev, other.ino, other.size, other.mtime_ns, other.ctime_ns
        )

    def same_content(self, other: "Ident") -> bool:
        return self.size == other.size and self.sha256 is not None and self.sha256 == other.sha256

    @property
    def is_regular(self) -> bool:
        return stat.S_ISREG(self.mode)

    @property
    def is_symlink(self) -> bool:
        return stat.S_ISLNK(self.mode)


def identify_at(at: At, do_hash: bool = True) -> Ident:
    st = lstat_at(at)
    if not stat.S_ISREG(st.st_mode):
        return Ident.from_stat(st)
    sha = None
    if do_hash:
        fd = os.open(at.name, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=at.parent_fd)
        try:
            sha = hash_fd(fd)
        finally:
            os.close(fd)
    return Ident.from_stat(st, sha)


def open_verified_source(at: At, expected: Ident):
    """Abre a origem com O_NOFOLLOW e confere a identidade pelo descritor.

    Retorna (fd, identidade_atual). O chamador é dono do fd.
    """
    st = lstat_at(at)
    if stat.S_ISLNK(st.st_mode):
        raise PathPolicyError("origem é symlink")
    if not stat.S_ISREG(st.st_mode):
        raise PathPolicyError("origem não é arquivo regular")
    fd = os.open(at.name, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=at.parent_fd)
    try:
        fst = os.fstat(fd)
        cur = Ident.from_stat(fst, hash_fd(fd) if expected.sha256 else None)
        if not cur.same_object(expected):
            raise Invalidated("metadados da origem mudaram desde a prévia")
        if expected.sha256 is not None and cur.sha256 != expected.sha256:
            raise Invalidated("conteúdo da origem mudou desde a prévia")
        return fd, cur
    except BaseException:
        os.close(fd)
        raise


def rename_noreplace(old_dir_fd: int, old_name: str, new_dir_fd: int, new_name: str) -> None:
    """renameat2(RENAME_NOREPLACE); fallback link+unlink NÃO atômico (documentado)."""
    if hasattr(_libc, "renameat2"):
        fn = _libc.renameat2
        fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
        fn.restype = ctypes.c_int
        rc = fn(old_dir_fd, os.fsencode(old_name), new_dir_fd, os.fsencode(new_name), RENAME_NOREPLACE)
        if rc != 0:
            err = ctypes.get_errno()
            raise OSError(err, os.strerror(err), old_name)
        return
    # Fallback: cria o novo nome sem sobrescrever e só então remove o antigo.
    os.link(old_name, new_name, src_dir_fd=old_dir_fd, dst_dir_fd=new_dir_fd, follow_symlinks=False)
    os.unlink(old_name, dir_fd=old_dir_fd)
