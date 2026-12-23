use std::path::{Path, PathBuf};

use crate::error::FsError;

/// Classificação conservadora do tipo de montagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountKind {
    Local,
    Network,
    Fuse,
    Removable,
    Unknown,
}

impl MountKind {
    /// Política do MVP: somente montagens locais são elegíveis para mutação sem
    /// confirmação extra. Removíveis exigem confirmação; rede/FUSE/desconhecido
    /// são bloqueados por padrão.
    #[must_use]
    pub fn mutation_policy(self) -> MutationPolicy {
        match self {
            Self::Local => MutationPolicy::Allowed,
            Self::Removable => MutationPolicy::RequiresExplicitConfirmation,
            Self::Network | Self::Fuse | Self::Unknown => MutationPolicy::Blocked,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationPolicy {
    Allowed,
    RequiresExplicitConfirmation,
    Blocked,
}

#[derive(Debug, Clone)]
pub struct VolumeInfo {
    pub dev: u64,
    pub fs_type: String,
    pub mount_point: PathBuf,
    pub source: String,
    pub kind: MountKind,
}

#[derive(Debug, Clone)]
struct MountEntry {
    major: u32,
    minor: u32,
    mount_point: PathBuf,
    fs_type: String,
    source: String,
}

fn unescape_mountinfo(value: &str) -> PathBuf {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && bytes[i + 1..=i + 3]
                .iter()
                .all(|b| (b'0'..=b'7').contains(b))
        {
            let v = (bytes[i + 1] - b'0') * 64 + (bytes[i + 2] - b'0') * 8 + (bytes[i + 3] - b'0');
            out.push(v);
            i += 4;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        PathBuf::from(std::ffi::OsStr::from_bytes(&out))
    }
    #[cfg(not(unix))]
    {
        PathBuf::from(String::from_utf8_lossy(&out).into_owned())
    }
}

fn parse_mountinfo(text: &str) -> Vec<MountEntry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let Some((pre, post)) = line.split_once(" - ") else {
            continue;
        };
        let pre_fields: Vec<&str> = pre.split_whitespace().collect();
        let post_fields: Vec<&str> = post.split_whitespace().collect();
        if pre_fields.len() < 5 || post_fields.len() < 2 {
            continue;
        }
        let Some((maj, min)) = pre_fields[2].split_once(':') else {
            continue;
        };
        let (Ok(major), Ok(minor)) = (maj.parse(), min.parse()) else {
            continue;
        };
        entries.push(MountEntry {
            major,
            minor,
            mount_point: unescape_mountinfo(pre_fields[4]),
            fs_type: post_fields[0].to_string(),
            source: post_fields[1].to_string(),
        });
    }
    entries
}

fn is_removable(dev: u64) -> bool {
    let path = format!(
        "/sys/dev/block/{}:{}/removable",
        fp_sys::major(dev),
        fp_sys::minor(dev)
    );
    std::fs::read_to_string(path).is_ok_and(|s| s.trim() == "1")
}

fn classify_kind(fs_type: &str, dev: u64) -> MountKind {
    const NETWORK: &[&str] = &[
        "nfs",
        "nfs4",
        "cifs",
        "smb3",
        "smbfs",
        "sshfs",
        "9p",
        "ceph",
        "glusterfs",
        "afs",
        "davfs",
        "fuse.sshfs",
    ];
    if NETWORK.contains(&fs_type) {
        return MountKind::Network;
    }
    if fs_type.starts_with("fuse") {
        return MountKind::Fuse;
    }
    if is_removable(dev) {
        return MountKind::Removable;
    }
    const LOCAL: &[&str] = &[
        "btrfs", "ext2", "ext3", "ext4", "xfs", "zfs", "tmpfs", "ramfs", "vfat", "exfat", "ntfs",
        "ntfs3", "overlay", "f2fs", "jfs", "reiserfs", "bcachefs",
    ];
    if LOCAL.contains(&fs_type) {
        return MountKind::Local;
    }
    MountKind::Unknown
}

/// Classifica o volume que contém `path` (o caminho precisa existir).
pub fn classify_path(path: &Path) -> Result<VolumeInfo, FsError> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;

        let meta = std::fs::metadata(path)?;
        let canonical = std::fs::canonicalize(path)?;
        classify_dev(meta.dev(), Some(&canonical))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Err(FsError::UnsupportedPlatform)
    }
}

/// Classifica um `dev_t` conhecido, opcionalmente usando um caminho para escolher
/// a montagem mais específica quando o mesmo dispositivo aparece várias vezes.
pub fn classify_dev(dev: u64, path_hint: Option<&Path>) -> Result<VolumeInfo, FsError> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/self/mountinfo")?;
        let entries = parse_mountinfo(&text);
        let (maj, min) = (fp_sys::major(dev), fp_sys::minor(dev));
        let candidates: Vec<&MountEntry> = entries
            .iter()
            .filter(|e| u64::from(e.major) == maj && u64::from(e.minor) == min)
            .collect();
        if candidates.is_empty() {
            return Err(FsError::VolumeUnknown(format!("{maj}:{min}")));
        }
        let chosen = match path_hint {
            Some(hint) => candidates
                .iter()
                .filter(|e| hint.starts_with(&e.mount_point))
                .max_by_key(|e| e.mount_point.as_os_str().len())
                .copied()
                .unwrap_or(candidates[0]),
            None => candidates[candidates.len() - 1],
        };
        Ok(VolumeInfo {
            dev,
            fs_type: chosen.fs_type.clone(),
            mount_point: chosen.mount_point.clone(),
            source: chosen.source.clone(),
            kind: classify_kind(&chosen.fs_type, dev),
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (dev, path_hint);
        Err(FsError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parseia_linha_com_escape() {
        let line = "36 35 98:0 /mnt1 /mnt/with\\040space rw,noatime master:1 - ext4 /dev/root rw,errors=continue\n";
        let entries = parse_mountinfo(line);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].fs_type, "ext4");
        assert_eq!(entries[0].mount_point, PathBuf::from("/mnt/with space"));
        assert_eq!((entries[0].major, entries[0].minor), (98, 0));
    }

    #[test]
    fn classifica_diretorio_de_teste_como_local_ou_removivel() {
        let dir = tempfile_dir();
        let info = classify_path(&dir).unwrap();
        assert!(!info.fs_type.is_empty());
        assert!(matches!(info.kind, MountKind::Local | MountKind::Removable));
        assert_ne!(info.kind.mutation_policy(), MutationPolicy::Blocked);
    }

    fn tempfile_dir() -> PathBuf {
        // /tmp existe em qualquer Linux de teste.
        PathBuf::from("/tmp")
    }

    #[test]
    fn rede_e_bloqueada() {
        assert_eq!(
            MountKind::Network.mutation_policy(),
            MutationPolicy::Blocked
        );
        assert_eq!(MountKind::Fuse.mutation_policy(), MutationPolicy::Blocked);
        assert_eq!(
            MountKind::Unknown.mutation_policy(),
            MutationPolicy::Blocked
        );
        assert_eq!(MountKind::Local.mutation_policy(), MutationPolicy::Allowed);
    }
}
