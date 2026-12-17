mod access_control;
mod date;
mod filetype;
pub mod git_file_status;
mod indicator;
mod inode;
mod lines;
mod links;
mod locale;
pub mod name;
pub mod owner;
mod permissions;
mod permissions_or_attributes;
mod size;
mod symlink;

#[cfg(windows)]
mod windows_attributes;
#[cfg(windows)]
mod windows_utils;

pub use self::access_control::AccessControl;
pub use self::date::Date;
pub use self::filetype::FileType;
pub use self::git_file_status::GitFileStatus;
pub use self::indicator::Indicator;
pub use self::inode::INode;
pub use self::lines::Lines;
pub use self::links::Links;
pub use self::name::Name;
pub use self::owner::{Cache as OwnerCache, Owner};
pub use self::permissions::Permissions;
use self::permissions_or_attributes::PermissionsOrAttributes;
pub use self::size::Size;
pub use self::symlink::SymLink;

use crate::flags::{Display, Flags, Layout, PermissionFlag};
use crate::{ExitCode, print_error};

use crate::git::GitCache;
use std::io::{self, Error, ErrorKind};
use std::path::{Component, Path, PathBuf};

#[cfg(windows)]
use self::windows_attributes::get_attributes;
#[derive(Clone, Debug)]
pub struct Meta {
    pub name: Name,
    pub path: PathBuf,
    pub permissions_or_attributes: Option<PermissionsOrAttributes>,
    pub date: Option<Date>,
    pub owner: Option<Owner>,
    pub file_type: FileType,
    pub size: Option<Size>,
    pub symlink: SymLink,
    pub indicator: Indicator,
    pub inode: Option<INode>,
    pub links: Option<Links>,
    pub lines: Option<Lines>,
    pub content: Option<Vec<Meta>>,
    pub access_control: Option<AccessControl>,
    pub git_status: Option<GitFileStatus>,
}

impl Meta {
    fn should_skip_entry(
        display: Display,
        system_protected: bool,
        is_hidden: bool,
        is_system: bool,
    ) -> bool {
        match display {
            // show hidden files, and system protected files only when enabled
            Display::All | Display::AlmostAll => is_system && !system_protected,
            // ignore hidden and system protected files
            Display::VisibleOnly => is_hidden || (is_system && !system_protected),
            Display::SystemProtected | Display::DirectoryOnly => false,
        }
    }

    pub fn recurse_into(
        &self,
        depth: usize,
        flags: &Flags,
        cache: Option<&GitCache>,
    ) -> io::Result<(Option<Vec<Meta>>, ExitCode)> {
        if depth == 0 {
            return Ok((None, ExitCode::OK));
        }

        if flags.display == Display::DirectoryOnly && flags.layout != Layout::Tree {
            return Ok((None, ExitCode::OK));
        }

        match self.file_type {
            FileType::Directory { .. } => (),
            FileType::SymLink { is_dir: true } => {
                if flags.blocks.0.len() > 1 {
                    return Ok((None, ExitCode::OK));
                }
            }
            _ => return Ok((None, ExitCode::OK)),
        }

        let entries = match self.path.read_dir() {
            Ok(entries) => entries,
            Err(err) => {
                print_error!("{}: {}.", self.path.display(), err);
                return Ok((None, ExitCode::MinorIssue));
            }
        };

        let mut content: Vec<Meta> = Vec::new();

        if matches!(flags.display, Display::All | Display::SystemProtected)
            && flags.layout != Layout::Tree
        {
            let mut current_meta = self.clone();
            ".".clone_into(&mut current_meta.name.name);

            let mut parent_meta = Self::from_path(
                &self.path.join(Component::ParentDir),
                flags.dereference.0,
                flags.permission,
            )?;
            "..".clone_into(&mut parent_meta.name.name);

            current_meta.git_status = cache.and_then(|cache| cache.get(&current_meta.path, true));
            parent_meta.git_status = cache.and_then(|cache| cache.get(&parent_meta.path, true));

            content.push(current_meta);
            content.push(parent_meta);
        }

        let mut exit_code = ExitCode::OK;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            let name = path
                .file_name()
                .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "invalid file name"))?;

            if flags.ignore_globs.0.is_match(name) {
                continue;
            }

            #[cfg(windows)]
            let is_hidden =
                name.to_string_lossy().starts_with('.') || windows_utils::is_path_hidden(&path);
            #[cfg(not(windows))]
            let is_hidden = name.to_string_lossy().starts_with('.');

            #[cfg(windows)]
            let is_system = windows_utils::is_path_system(&path);
            #[cfg(not(windows))]
            let is_system = false;

            if Self::should_skip_entry(flags.display, flags.system_protected, is_hidden, is_system)
            {
                continue;
            }

            let mut entry_meta = match Self::from_path(&path, flags.dereference.0, flags.permission)
            {
                Ok(res) => res,
                Err(err) => {
                    print_error!("{}: {}.", path.display(), err);
                    exit_code.set_if_greater(ExitCode::MinorIssue);
                    continue;
                }
            };

            // skip files for --tree -d
            if flags.layout == Layout::Tree
                && flags.display == Display::DirectoryOnly
                && !entry.file_type()?.is_dir()
            {
                continue;
            }

            // check dereferencing
            if flags.dereference.0 || !matches!(entry_meta.file_type, FileType::SymLink { .. }) {
                match entry_meta.recurse_into(depth - 1, flags, cache) {
                    Ok((content, rec_exit_code)) => {
                        entry_meta.content = content;
                        exit_code.set_if_greater(rec_exit_code);
                    }
                    Err(err) => {
                        print_error!("{}: {}.", path.display(), err);
                        exit_code.set_if_greater(ExitCode::MinorIssue);
                        continue;
                    }
                };
            }

            let is_directory = entry.file_type()?.is_dir();
            entry_meta.git_status =
                cache.and_then(|cache| cache.get(&entry_meta.path, is_directory));
            content.push(entry_meta);
        }

        Ok((Some(content), exit_code))
    }

    pub fn calculate_total_size(&mut self) {
        if self.size.is_none() {
            return;
        }

        if let FileType::Directory { .. } = self.file_type {
            if let Some(metas) = &mut self.content {
                let mut size_accumulated = match &self.size {
                    Some(size) => size.get_bytes(),
                    None => 0,
                };
                for x in &mut metas.iter_mut() {
                    // must not count the size of '.' and '..', or will be infinite loop
                    if x.name.name == "." || x.name.name == ".." {
                        continue;
                    }

                    x.calculate_total_size();
                    size_accumulated += match &x.size {
                        Some(size) => size.get_bytes(),
                        None => 0,
                    };
                }
                self.size = Some(Size::new(size_accumulated));
            } else {
                // possibility that 'depth' limited the recursion in 'recurse_into'
                self.size = Some(Size::new(Meta::calculate_total_file_size(&self.path)));
            }
        }
    }

    fn calculate_total_file_size(path: &Path) -> u64 {
        let metadata = path.symlink_metadata();
        let metadata = match metadata {
            Ok(meta) => meta,
            Err(err) => {
                print_error!("{}: {}.", path.display(), err);
                return 0;
            }
        };
        let file_type = metadata.file_type();
        if file_type.is_file() {
            metadata.len()
        } else if file_type.is_dir() {
            let mut size = metadata.len();

            let entries = match path.read_dir() {
                Ok(entries) => entries,
                Err(err) => {
                    print_error!("{}: {}.", path.display(), err);
                    return size;
                }
            };
            for entry in entries {
                let path = match entry {
                    Ok(entry) => entry.path(),
                    Err(err) => {
                        print_error!("{}: {}.", path.display(), err);
                        continue;
                    }
                };
                size += Meta::calculate_total_file_size(&path);
            }
            size
        } else {
            0
        }
    }

    pub fn calculate_total_lines(&mut self) {
        if self.lines.is_none() {
            return;
        }

        if let FileType::Directory { .. } = self.file_type {
            if let Some(metas) = &mut self.content {
                let mut lines_accumulated = 0u64;
                for x in &mut metas.iter_mut() {
                    // must not count the lines of '.' and '..', or will be infinite loop
                    if x.name.name == "." || x.name.name == ".." {
                        continue;
                    }

                    x.calculate_total_lines();
                    lines_accumulated += match &x.lines {
                        Some(lines) => match lines.value_string().as_str() {
                            "-" => 0, // Skip binary files and errors
                            s => s.parse::<u64>().unwrap_or(0),
                        },
                        None => 0,
                    };
                }
                self.lines = Some(Lines::from_total(lines_accumulated));
            } else {
                // possibility that 'depth' limited the recursion in 'recurse_into'
                self.lines = Some(Lines::from_total(Meta::calculate_total_file_lines(
                    &self.path,
                )));
            }
        }
    }

    fn calculate_total_file_lines(path: &Path) -> u64 {
        let metadata = path.symlink_metadata();
        let metadata = match metadata {
            Ok(meta) => meta,
            Err(err) => {
                print_error!("{}: {}.", path.display(), err);
                return 0;
            }
        };
        let file_type = metadata.file_type();
        if file_type.is_file() {
            // Count lines for this file
            let lines = Lines::from_path(path, &metadata);
            match lines.value_string().as_str() {
                "-" => 0, // Binary files or errors
                s => s.parse::<u64>().unwrap_or(0),
            }
        } else if file_type.is_dir() {
            let mut lines = 0u64;

            let entries = match path.read_dir() {
                Ok(entries) => entries,
                Err(err) => {
                    print_error!("{}: {}.", path.display(), err);
                    return lines;
                }
            };
            for entry in entries {
                let path = match entry {
                    Ok(entry) => entry.path(),
                    Err(err) => {
                        print_error!("{}: {}.", path.display(), err);
                        continue;
                    }
                };
                lines += Meta::calculate_total_file_lines(&path);
            }
            lines
        } else {
            0
        }
    }

    pub fn from_path(
        path: &Path,
        dereference: bool,
        permission_flag: PermissionFlag,
    ) -> io::Result<Self> {
        let mut metadata = path.symlink_metadata()?;
        let mut symlink_meta = None;
        let mut broken_link = false;
        if metadata.file_type().is_symlink() {
            match path.metadata() {
                Ok(m) => {
                    if dereference {
                        metadata = m;
                    } else {
                        symlink_meta = Some(m);
                    }
                }
                Err(e) => {
                    // This case, it is definitely a symlink or
                    // path.symlink_metadata would have errored out
                    if dereference {
                        broken_link = true;
                        eprintln!("lsd: {}: {}", path.to_str().unwrap_or(""), e);
                    }
                }
            }
        }

        #[cfg(unix)]
        let (owner, permissions) = match permission_flag {
            PermissionFlag::Disable => (None, None),
            _ => (
                Some(Owner::from(&metadata)),
                Some(Permissions::from(&metadata)),
            ),
        };
        #[cfg(unix)]
        let permissions_or_attributes = permissions.map(PermissionsOrAttributes::Permissions);

        #[cfg(windows)]
        let (owner, permissions_or_attributes) = match permission_flag {
            PermissionFlag::Disable => (None, None),
            PermissionFlag::Attributes => (
                None,
                Some(PermissionsOrAttributes::WindowsAttributes(get_attributes(
                    &metadata,
                ))),
            ),
            _ => match windows_utils::get_file_data(path) {
                Ok((owner, permissions)) => (
                    Some(owner),
                    Some(PermissionsOrAttributes::Permissions(permissions)),
                ),
                Err(e) => {
                    eprintln!(
                        "lsd: {}: {}(Hint: Consider using `--permission disable`.)",
                        path.to_str().unwrap_or(""),
                        e
                    );
                    (None, None)
                }
            },
        };

        #[cfg(not(windows))]
        let file_type = FileType::new(
            &metadata,
            symlink_meta.as_ref(),
            &permissions.unwrap_or_default(),
        );

        #[cfg(windows)]
        let file_type = FileType::new(&metadata, symlink_meta.as_ref(), path);

        let name = Name::new(path, file_type);

        let (inode, links, lines, size, date, owner, permissions_or_attributes, access_control) =
            match broken_link {
                true => (None, None, None, None, None, None, None, None),
                false => (
                    Some(INode::from(&metadata)),
                    Some(Links::from(&metadata)),
                    Some(Lines::from_path(path, &metadata)),
                    Some(Size::from(&metadata)),
                    Some(Date::from(&metadata)),
                    Some(owner),
                    Some(permissions_or_attributes),
                    Some(AccessControl::for_path(path)),
                ),
            };

        Ok(Self {
            inode,
            links,
            lines,
            path: path.to_path_buf(),
            symlink: SymLink::from(path),
            size,
            date,
            indicator: Indicator::from(file_type),
            owner: owner.unwrap_or_default(),
            permissions_or_attributes: permissions_or_attributes.unwrap_or_default(),
            name,
            file_type,
            content: None,
            access_control,
            git_status: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::flags::PermissionFlag;

    use super::Meta;
    use std::{
        fs::File,
        io::{BufWriter, Write},
        path::Path,
    };
    use tempfile::tempdir;

    #[cfg(unix)]
    #[test]
    fn test_from_path_path() {
        let dir = assert_fs::TempDir::new().unwrap();
        let meta = Meta::from_path(dir.path(), false, PermissionFlag::Rwx).unwrap();
        assert_eq!(meta.path, dir.path())
    }

    #[test]
    fn test_from_path_disable_permission() {
        let dir = assert_fs::TempDir::new().unwrap();
        let meta = Meta::from_path(dir.path(), false, PermissionFlag::Disable).unwrap();
        assert!(meta.permissions_or_attributes.is_none());
        assert!(meta.owner.is_none());
    }

    #[test]
    fn test_from_path() {
        let tmp_dir = tempdir().expect("failed to create temp dir");

        let path_a = tmp_dir.path().join("aaa.aa");
        File::create(&path_a).expect("failed to create file");
        let meta_a =
            Meta::from_path(&path_a, false, PermissionFlag::Rwx).expect("failed to get meta");

        let path_b = tmp_dir.path().join("bbb.bb");
        let path_c = tmp_dir.path().join("ccc.cc");

        #[cfg(unix)]
        std::os::unix::fs::symlink(path_c, &path_b).expect("failed to create broken symlink");

        // this needs to be tested on Windows
        // likely to fail because of permission issue
        // see https://doc.rust-lang.org/std/os/windows/fs/fn.symlink_file.html
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(path_c, &path_b)
            .expect("failed to create broken symlink");

        let meta_b =
            Meta::from_path(&path_b, true, PermissionFlag::Rwx).expect("failed to get meta");

        assert!(
            meta_a.inode.is_some()
                && meta_a.links.is_some()
                && meta_a.size.is_some()
                && meta_a.date.is_some()
                && meta_a.owner.is_some()
                && meta_a.permissions_or_attributes.is_some()
                && meta_a.access_control.is_some()
        );

        assert!(
            meta_b.inode.is_none()
                && meta_b.links.is_none()
                && meta_b.size.is_none()
                && meta_b.date.is_none()
                && meta_b.owner.is_none()
                && meta_b.permissions_or_attributes.is_none()
                && meta_b.access_control.is_none()
        );
    }

    #[test]
    fn test_calculate_total_file_size_empty() {
        let dir = assert_fs::TempDir::new().unwrap();
        let path_file = dir.path().join("100B-text.txt");
        File::create(&path_file).expect("failed to create file");

        assert!(Meta::calculate_total_file_size(path_file.as_path()) == 0);
    }

    #[test]
    fn test_calculate_total_file_size_file_100b() {
        let dir = assert_fs::TempDir::new().unwrap();
        let path_file = dir.path().join("100B-text.txt");
        let file = File::create(&path_file).expect("failed to create file");

        let mut buff_writer = BufWriter::new(file);

        let buffer = vec![0u8; 100];

        buff_writer
            .write_all(&buffer)
            .expect("failed to write bytes to file");
        buff_writer
            .flush()
            .expect("failed to write all bytes to file");

        assert!(Meta::calculate_total_file_size(path_file.as_path()) == 100);
    }

    fn list_names(dir: &Path, argv: &[&str]) -> Vec<String> {
        use clap::Parser;

        let cli = crate::app::Cli::try_parse_from(argv).unwrap();
        let flags =
            crate::flags::Flags::configure_from(&cli, &crate::config_file::Config::with_none())
                .unwrap();
        let meta = Meta::from_path(dir, false, flags.permission).unwrap();
        let (content, _) = meta.recurse_into(1, &flags, None).unwrap();
        let mut names: Vec<String> = content.unwrap().into_iter().map(|m| m.name.name).collect();
        names.sort();
        names
    }

    #[test]
    fn test_should_skip_entry_system_protected_combinations() {
        use crate::flags::Display;

        for display in [Display::All, Display::AlmostAll] {
            for (system_protected, is_hidden, is_system, expected) in [
                (false, false, false, false),
                (false, true, false, false),
                (false, false, true, true),
                (false, true, true, true),
                (true, false, false, false),
                (true, true, false, false),
                (true, false, true, false),
                (true, true, true, false),
            ] {
                assert_eq!(
                    expected,
                    Meta::should_skip_entry(display, system_protected, is_hidden, is_system),
                    "({display:?}, sys={system_protected}, hidden={is_hidden}, is_sys={is_system})"
                );
            }
        }

        for (display, system_protected, is_hidden, is_system, expected) in [
            (Display::VisibleOnly, false, false, false, false),
            (Display::VisibleOnly, false, true, false, true),
            (Display::VisibleOnly, false, false, true, true),
            (Display::VisibleOnly, false, true, true, true),
            (Display::VisibleOnly, true, false, true, false),
            (Display::VisibleOnly, true, true, true, true),
            (Display::SystemProtected, false, false, true, false),
            (Display::SystemProtected, false, true, true, false),
            (Display::SystemProtected, true, false, true, false),
            (Display::SystemProtected, true, true, true, false),
            (Display::DirectoryOnly, false, true, true, false),
        ] {
            assert_eq!(
                expected,
                Meta::should_skip_entry(display, system_protected, is_hidden, is_system),
                "({display:?}, sys={system_protected}, hidden={is_hidden}, is_sys={is_system})"
            );
        }
    }

    #[test]
    fn test_recurse_into_system_protected_dots_behavior() {
        let dir = tempdir().expect("failed to create temp dir");
        File::create(dir.path().join("visible")).expect("failed to create visible file");
        File::create(dir.path().join(".hidden")).expect("failed to create hidden file");

        let without_dots: &[&str] = &[".hidden", "visible"];
        let with_dots: &[&str] = &[".", "..", ".hidden", "visible"];
        for &(argv, expected) in &[
            (&["lsd", "-A", "--system-protected"][..], without_dots),
            (&["lsd", "--system-protected", "-A"][..], without_dots),
            (&["lsd", "-a", "--system-protected"][..], with_dots),
            (&["lsd", "--system-protected", "-a"][..], with_dots),
            (&["lsd", "--system-protected"][..], with_dots),
        ] {
            assert_eq!(list_names(dir.path(), argv), expected, "argv={argv:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn test_recurse_into_windows_system_protected_files() {
        use std::process::Command;

        let dir = tempdir().expect("failed to create temp dir");
        File::create(dir.path().join("visible")).expect("failed to create visible file");
        File::create(dir.path().join(".hidden")).expect("failed to create hidden file");
        let system_file = dir.path().join("system.sys");
        File::create(&system_file).expect("failed to create system file");

        let status = Command::new("attrib")
            .args(["+S", "+H"])
            .arg(&system_file)
            .status()
            .expect("failed to invoke attrib");
        assert!(status.success());

        for &(argv, expected) in &[
            (&["lsd", "-A"][..], &[".hidden", "visible"][..]),
            (
                &["lsd", "-A", "--system-protected"][..],
                &[".hidden", "system.sys", "visible"][..],
            ),
            (
                &["lsd", "-a", "--system-protected"][..],
                &[".", "..", ".hidden", "system.sys", "visible"][..],
            ),
            (
                &["lsd", "--system-protected"][..],
                &[".", "..", ".hidden", "system.sys", "visible"][..],
            ),
        ] {
            assert_eq!(list_names(dir.path(), argv), expected, "argv={argv:?}");
        }

        let _ = Command::new("attrib")
            .args(["-S", "-H"])
            .arg(&system_file)
            .status();
    }
}
