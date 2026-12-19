use crate::Flags;
use crate::color::{ColoredString, Colors, Elem};
#[cfg(unix)]
use std::fs::Metadata;
#[cfg(unix)]
use users::{Groups, Users, UsersCache};

#[derive(Default)]
pub struct Cache {
    #[cfg(unix)]
    users: UsersCache,
    #[cfg(unix)]
    groups: UsersCache,
}

#[cfg(unix)]
#[derive(Clone, Debug, Default)]
pub struct Owner {
    user: u32,
    group: u32,
}

#[cfg(windows)]
#[derive(Clone, Debug, Default)]
pub struct Owner {
    user: String,
    group: String,
}

impl Owner {
    #[cfg(windows)]
    pub fn new(user: String, group: String) -> Self {
        Self { user, group }
    }
}

#[cfg(unix)]
impl From<&Metadata> for Owner {
    fn from(meta: &Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;

        Self {
            user: meta.uid(),
            group: meta.gid(),
        }
    }
}

fn truncate(input: &str, after: Option<usize>, marker: Option<String>) -> String {
    let mut output = input.to_string();

    if let Some(after) = after {
        // after is a char count, find the matching byte index
        if let Some((byte_idx, _)) = output.char_indices().nth(after) {
            output.truncate(byte_idx);

            if let Some(marker) = marker {
                output.push_str(&marker);
            }
        }
    }

    output
}

impl Owner {
    // allow unused variables because cache is used in unix, maybe we can cache for windows in the future
    #[allow(unused_variables)]
    pub fn render_user(&self, colors: &Colors, cache: &Cache, flags: &Flags) -> ColoredString {
        #[cfg(unix)]
        if flags.numeric_uid_gid {
            return colors.colorize(self.user.to_string(), &Elem::User);
        }
        #[cfg(unix)]
        let user = &match cache.users.get_user_by_uid(self.user) {
            Some(user) => user.name().to_string_lossy().to_string(),
            None => self.user.to_string(),
        };
        #[cfg(windows)]
        let user = &self.user;

        colors.colorize(
            truncate(
                user,
                flags.truncate_owner.after,
                flags.truncate_owner.marker.clone(),
            ),
            &Elem::User,
        )
    }

    // allow unused variables because cache is used in unix, maybe we can cache for windows in the future
    #[allow(unused_variables)]
    pub fn render_group(&self, colors: &Colors, cache: &Cache, flags: &Flags) -> ColoredString {
        #[cfg(unix)]
        if flags.numeric_uid_gid {
            return colors.colorize(self.group.to_string(), &Elem::Group);
        }
        #[cfg(unix)]
        let group = &match cache.groups.get_group_by_gid(self.group) {
            Some(group) => group.name().to_string_lossy().to_string(),
            None => self.group.to_string(),
        };
        #[cfg(windows)]
        let group = &self.group;

        colors.colorize(
            truncate(
                group,
                flags.truncate_owner.after,
                flags.truncate_owner.marker.clone(),
            ),
            &Elem::Group,
        )
    }
}

#[cfg(test)]
mod test_truncate {
    use crate::meta::owner::truncate;

    #[test]
    fn test_none() {
        assert_eq!("a", truncate("a", None, None));
    }

    #[test]
    fn test_unchanged_without_marker() {
        assert_eq!("a", truncate("a", Some(1), None));
    }

    #[test]
    fn test_unchanged_with_marker() {
        assert_eq!("a", truncate("a", Some(1), Some("…".to_string())));
    }

    #[test]
    fn test_truncated_without_marker() {
        assert_eq!("a", truncate("ab", Some(1), None));
    }

    #[test]
    fn test_truncated_with_marker() {
        assert_eq!("a…", truncate("ab", Some(1), Some("…".to_string())));
    }

    #[test]
    fn test_truncated_at_multibyte_char_boundary() {
        assert_eq!("é", truncate("éb", Some(1), None));
    }

    #[test]
    fn test_truncated_multibyte_with_marker() {
        assert_eq!("é…", truncate("éb", Some(1), Some("…".to_string())));
    }

    #[test]
    fn test_no_truncation_when_shorter_multibyte() {
        assert_eq!("é", truncate("é", Some(2), Some("…".to_string())));
    }

    #[test]
    fn test_multibyte_exact_limit_and_unlimited() {
        assert_eq!("é组", truncate("é组", Some(2), Some("…".into())));
        assert_eq!("é组", truncate("é组", None, Some("…".into())));
    }

    #[test]
    fn test_zero_limit() {
        assert_eq!("…", truncate("组", Some(0), Some("…".into())));
        assert_eq!("", truncate("组", Some(0), None));
        assert_eq!("", truncate("", Some(0), Some("…".into())));
    }

    #[cfg(unix)]
    #[test]
    fn test_numeric_ids_bypass_truncation() {
        use super::{Cache, Owner};
        use crate::Flags;
        use crate::color::Colors;
        use crate::flags::color::ThemeOption;

        let owner = Owner {
            user: 12345,
            group: 67890,
        };
        let colors = Colors::new(ThemeOption::NoColor);
        let cache = Cache::default();
        let mut flags = Flags {
            numeric_uid_gid: true,
            ..Flags::default()
        };
        flags.truncate_owner.after = Some(1);
        flags.truncate_owner.marker = Some("…".into());
        assert_eq!(
            "12345",
            owner.render_user(&colors, &cache, &flags).content()
        );
        assert_eq!(
            "67890",
            owner.render_group(&colors, &cache, &flags).content()
        );
    }

    #[cfg(windows)]
    #[test]
    fn test_user_and_group_multibyte_boundaries() {
        use super::{Cache, Owner};
        use crate::Flags;
        use crate::color::Colors;
        use crate::flags::color::ThemeOption;

        let owner = Owner::new("é名".into(), "组名员".into());
        let colors = Colors::new(ThemeOption::NoColor);
        let cache = Cache::default();
        let mut flags = Flags::default();
        flags.truncate_owner.after = Some(2);
        flags.truncate_owner.marker = Some("…".into());
        assert_eq!("é名", owner.render_user(&colors, &cache, &flags).content());
        assert_eq!(
            "组名…",
            owner.render_group(&colors, &cache, &flags).content()
        );
    }
}
