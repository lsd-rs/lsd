use crate::color::{ColoredString, Colors, Elem};
#[cfg(unix)]
use std::fs::Metadata;
#[cfg(windows)]
use std::path::Path;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Links {
    nlink: Option<u64>,
}

#[cfg(unix)]
impl From<&Metadata> for Links {
    fn from(meta: &Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;

        let nlink = meta.nlink();

        Self { nlink: Some(nlink) }
    }
}

#[cfg(windows)]
impl Links {
    /// Queries the hard link count for the entry at `path`.
    ///
    /// Windows exposes the link count through a file handle rather than the
    /// `Metadata` returned by `stat`-like APIs, so the path is needed too.
    /// `follow_reparse_points` mirrors whether the caller dereferenced a
    /// symlink: when `false`, a symlink's own link count is reported instead
    /// of its target's.
    pub fn from_path(path: &Path, follow_reparse_points: bool) -> Self {
        Self {
            nlink: super::windows_utils::number_of_links(path, follow_reparse_points),
        }
    }
}

impl Links {
    pub fn render(&self, colors: &Colors) -> ColoredString {
        match self.nlink {
            Some(i) => colors.colorize(i.to_string(), &Elem::Links { valid: true }),
            None => colors.colorize('-', &Elem::Links { valid: false }),
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::Links;
    use std::env;
    use std::io;
    use std::path::Path;
    use std::process::{Command, ExitStatus};

    fn cross_platform_touch(path: &Path) -> io::Result<ExitStatus> {
        Command::new("touch").arg(path).status()
    }

    #[test]
    fn test_hardlinks_no_zero() {
        let mut file_path = env::temp_dir();
        file_path.push("inode.tmp");

        let success = cross_platform_touch(&file_path).unwrap().success();
        assert!(success, "failed to exec touch");

        let links = Links::from(&file_path.metadata().unwrap());

        #[cfg(unix)]
        assert!(links.nlink.is_some());
        #[cfg(windows)]
        assert!(links.nlink.is_none());
    }
}

#[cfg(windows)]
#[cfg(test)]
mod windows_tests {
    use super::Links;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_hardlink_count() {
        let dir = tempdir().expect("failed to create temp dir");
        let original = dir.path().join("original.txt");
        let copy = dir.path().join("copy.txt");
        fs::File::create(&original).expect("failed to create file");
        fs::hard_link(&original, &copy).expect("failed to create hard link");

        assert_eq!(Links::from_path(&original, true).nlink, Some(2));
        assert_eq!(Links::from_path(&copy, true).nlink, Some(2));

        fs::remove_file(&copy).expect("failed to remove hard link");
        assert_eq!(Links::from_path(&original, true).nlink, Some(1));
    }

    #[test]
    fn test_directory_link_count() {
        let dir = tempdir().expect("failed to create temp dir");
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).expect("failed to create directory");

        assert_eq!(Links::from_path(&sub, true).nlink, Some(1));
    }
}
