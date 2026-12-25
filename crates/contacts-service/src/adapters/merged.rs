//! What merging keeps on this machine (C6): the pairs marked "not the
//! same" (by UID, `not-duplicates.json`) and every merged card as it was,
//! for 30 days (`merged/<unix time>-<n>.vcf`, one file per merge).

use std::collections::HashSet;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

/// How long the originals stay.
const KEEP_SECS: u64 = 30 * 24 * 3600;

/// Pairs of card keys, the smaller first.
pub type Pairs = HashSet<(String, String)>;

fn file(dir: &Path) -> std::path::PathBuf {
    dir.join("not-duplicates.json")
}

pub fn dismissed(dir: &Path) -> Pairs {
    std::fs::read(file(dir))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn create(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
}

pub fn save_dismissed(dir: &Path, pairs: &Pairs) -> std::io::Result<()> {
    let tmp = dir.join("not-duplicates.json.tmp");
    create(&tmp)?.write_all(&serde_json::to_vec(pairs)?)?;
    std::fs::rename(tmp, file(dir))
}

/// Keeps the cards of one merge as they were; drops the ones past 30 days.
pub fn keep(dir: &Path, now: u64, cards: &[String]) -> std::io::Result<()> {
    let folder = dir.join("merged");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)?;
    prune(dir, now);
    let n = (0..)
        .find(|n| !folder.join(format!("{now}-{n}.vcf")).exists())
        .unwrap_or_default();
    let mut f = create(&folder.join(format!("{now}-{n}.vcf")))?;
    for c in cards {
        f.write_all(c.as_bytes())?;
    }
    f.sync_all()
}

pub fn prune(dir: &Path, now: u64) {
    let Ok(files) = std::fs::read_dir(dir.join("merged")) else {
        return;
    };
    for f in files.flatten() {
        let made = f
            .file_name()
            .to_str()
            .and_then(|n| n.split_once('-'))
            .and_then(|(t, _)| t.parse::<u64>().ok());
        if made.is_some_and(|t| now.saturating_sub(t) > KEEP_SECS) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn originals_stay_thirty_days_and_pairs_are_remembered() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        keep(d, 1000, &["A".into(), "B".into()]).unwrap();
        keep(d, 1000, &["C".into()]).unwrap();
        let read = |n: &str| std::fs::read_to_string(d.join("merged").join(n)).ok();
        assert_eq!(read("1000-0.vcf").as_deref(), Some("AB"));
        assert_eq!(read("1000-1.vcf").as_deref(), Some("C"));
        prune(d, 1000 + KEEP_SECS);
        assert!(read("1000-0.vcf").is_some());
        prune(d, 1001 + KEEP_SECS);
        assert!(read("1000-0.vcf").is_none());

        assert!(dismissed(d).is_empty());
        let pairs = Pairs::from([("a".to_string(), "b".to_string())]);
        save_dismissed(d, &pairs).unwrap();
        assert_eq!(dismissed(d), pairs);
    }
}
