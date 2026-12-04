pub mod blocks;
pub mod color;
pub mod date;
pub mod dereference;
pub mod display;
pub mod header;
pub mod hyperlink;
pub mod icons;
pub mod ignore_globs;
pub mod indicators;
pub mod layout;
pub mod literal;
pub mod permission;
pub mod recursion;
pub mod size;
pub mod sorting;
pub mod symlink_arrow;
pub mod symlinks;
pub mod total_size;
pub mod truncate_owner;

pub use blocks::Blocks;
pub use color::Color;
pub use color::{ColorOption, ThemeOption};
pub use date::DateFlag;
pub use dereference::Dereference;
pub use display::Display;
pub use header::Header;
pub use hyperlink::HyperlinkOption;
pub use icons::IconOption;
pub use icons::IconTheme;
pub use icons::Icons;
pub use ignore_globs::IgnoreGlobs;
pub use indicators::Indicators;
pub use layout::Layout;
pub use literal::Literal;
pub use permission::PermissionFlag;
pub use recursion::Recursion;
pub use size::SizeFlag;
pub use sorting::DirGrouping;
pub use sorting::SortColumn;
pub use sorting::SortOrder;
pub use sorting::Sorting;
pub use symlink_arrow::SymlinkArrow;
pub use symlinks::NoSymlink;
pub use total_size::TotalSize;
pub use truncate_owner::TruncateOwner;

use crate::app::Cli;
use crate::config_file::Config;

use clap::Error;

#[cfg(doc)]
use yaml_rust::Yaml;

/// A struct to hold all set configuration flags for the application.
#[derive(Clone, Debug, Default)]
pub struct Flags {
    pub blocks: Blocks,
    pub color: Color,
    pub date: DateFlag,
    pub dereference: Dereference,
    pub display: Display,
    pub system_protected: bool,
    pub display_indicators: Indicators,
    pub icons: Icons,
    pub ignore_globs: IgnoreGlobs,
    pub layout: Layout,
    pub no_symlink: NoSymlink,
    pub recursion: Recursion,
    pub size: SizeFlag,
    pub permission: PermissionFlag,
    pub sorting: Sorting,
    pub total_size: TotalSize,
    pub symlink_arrow: SymlinkArrow,
    pub hyperlink: HyperlinkOption,
    pub header: Header,
    pub literal: Literal,
    pub truncate_owner: TruncateOwner,
}

impl Flags {
    /// Set up the `Flags` from either [Cli], a [Config] or its [Default] value.
    ///
    /// # Errors
    ///
    /// This can return an [Error], when either the building of the ignore globs or the parsing of
    /// the recursion depth parameter fails.
    pub fn configure_from(cli: &Cli, config: &Config) -> Result<Self, Error> {
        let display = Display::configure_from(cli, config);
        let system_protected = cli.system_protected || display == Display::SystemProtected;
        Ok(Self {
            blocks: Blocks::configure_from(cli, config),
            color: Color::configure_from(cli, config),
            date: DateFlag::configure_from(cli, config),
            dereference: Dereference::configure_from(cli, config),
            display,
            system_protected,
            layout: Layout::configure_from(cli, config),
            size: SizeFlag::configure_from(cli, config),
            permission: PermissionFlag::configure_from(cli, config),
            display_indicators: Indicators::configure_from(cli, config),
            icons: Icons::configure_from(cli, config),
            ignore_globs: IgnoreGlobs::configure_from(cli, config)?,
            no_symlink: NoSymlink::configure_from(cli, config),
            recursion: Recursion::configure_from(cli, config),
            sorting: Sorting::configure_from(cli, config),
            total_size: TotalSize::configure_from(cli, config),
            symlink_arrow: SymlinkArrow::configure_from(cli, config),
            hyperlink: HyperlinkOption::configure_from(cli, config),
            header: Header::configure_from(cli, config),
            literal: Literal::configure_from(cli, config),
            truncate_owner: TruncateOwner::configure_from(cli, config),
        })
    }
}

/// A trait to allow a type to be configured by either command line parameters, a configuration
/// file or a [Default] value.
pub trait Configurable<T>
where
    T: std::default::Default,
{
    /// Returns a value from either [Cli], a [Config], a [Default] or the environment value.
    /// The first value that is not [None] is used. The order of precedence for the value used is:
    /// - [from_cli](Configurable::from_cli)
    /// - [from_environment](Configurable::from_environment)
    /// - [from_config](Configurable::from_config)
    /// - [Default::default]
    ///
    /// # Note
    ///
    /// The configuration file's Yaml is read in any case, to be able to check for errors and print
    /// out warnings.
    fn configure_from(cli: &Cli, config: &Config) -> T {
        if let Some(value) = Self::from_cli(cli) {
            return value;
        }

        if let Some(value) = Self::from_environment() {
            return value;
        }

        if let Some(value) = Self::from_config(config) {
            return value;
        }

        Default::default()
    }

    /// The method to implement the value fetching from command line parameters.
    fn from_cli(cli: &Cli) -> Option<T>;

    /// The method to implement the value fetching from a configuration file. This should return
    /// [None], if the [Config] does not have a [Yaml].
    fn from_config(config: &Config) -> Option<T>;

    /// The method to implement the value fetching from environment variables.
    fn from_environment() -> Option<T> {
        None
    }
}

#[cfg(test)]
mod test {
    use clap::Parser;

    use super::{Display, Flags};
    use crate::app::Cli;
    use crate::config_file::Config;

    #[test]
    fn test_configure_system_protected_only() {
        let cli = Cli::try_parse_from(["lsd", "--system-protected"]).unwrap();
        let flags = Flags::configure_from(&cli, &Config::with_none()).unwrap();
        #[cfg(windows)]
        assert_eq!(Display::SystemProtected, flags.display);
        #[cfg(not(windows))]
        assert_eq!(Display::All, flags.display);
        assert!(flags.system_protected);
    }

    #[test]
    fn test_configure_system_protected_with_all() {
        for argv in [
            ["lsd", "--system-protected", "-a"],
            ["lsd", "-a", "--system-protected"],
        ] {
            let cli = Cli::try_parse_from(argv).unwrap();
            let flags = Flags::configure_from(&cli, &Config::with_none()).unwrap();
            assert_eq!(Display::All, flags.display);
            assert!(flags.system_protected);
        }
    }

    #[test]
    fn test_configure_system_protected_with_almost_all() {
        for argv in [
            ["lsd", "--system-protected", "-A"],
            ["lsd", "-A", "--system-protected"],
        ] {
            let cli = Cli::try_parse_from(argv).unwrap();
            let flags = Flags::configure_from(&cli, &Config::with_none()).unwrap();
            assert_eq!(Display::AlmostAll, flags.display);
            assert!(flags.system_protected);
        }
    }

    #[test]
    fn test_configure_system_protected_with_all_and_almost_all_override() {
        let cli_a_wins = Cli::try_parse_from(["lsd", "-A", "-a", "--system-protected"]).unwrap();
        let flags_a_wins = Flags::configure_from(&cli_a_wins, &Config::with_none()).unwrap();
        assert_eq!(Display::All, flags_a_wins.display);
        assert!(flags_a_wins.system_protected);

        let cli_cap_a_wins =
            Cli::try_parse_from(["lsd", "-a", "-A", "--system-protected"]).unwrap();
        let flags_cap_a_wins =
            Flags::configure_from(&cli_cap_a_wins, &Config::with_none()).unwrap();
        assert_eq!(Display::AlmostAll, flags_cap_a_wins.display);
        assert!(flags_cap_a_wins.system_protected);
    }

    #[test]
    fn test_configure_system_protected_with_directory_only() {
        let cli = Cli::try_parse_from(["lsd", "-d", "--system-protected"]).unwrap();
        let flags = Flags::configure_from(&cli, &Config::with_none()).unwrap();
        assert_eq!(Display::DirectoryOnly, flags.display);
        assert!(flags.system_protected);
    }

    #[test]
    fn test_configure_all_and_almost_all_without_system_protected() {
        let cli_all = Cli::try_parse_from(["lsd", "-a"]).unwrap();
        let flags_all = Flags::configure_from(&cli_all, &Config::with_none()).unwrap();
        assert_eq!(Display::All, flags_all.display);
        assert!(!flags_all.system_protected);

        let cli_almost = Cli::try_parse_from(["lsd", "-A"]).unwrap();
        let flags_almost = Flags::configure_from(&cli_almost, &Config::with_none()).unwrap();
        assert_eq!(Display::AlmostAll, flags_almost.display);
        assert!(!flags_almost.system_protected);
    }

    #[test]
    fn test_configure_config_system_protected_and_cli_override() {
        let mut config = Config::with_none();
        config.display = Some(Display::SystemProtected);

        let cli_default = Cli::try_parse_from(["lsd"]).unwrap();
        let flags_default = Flags::configure_from(&cli_default, &config).unwrap();
        assert_eq!(Display::SystemProtected, flags_default.display);
        assert!(flags_default.system_protected);

        let cli_almost = Cli::try_parse_from(["lsd", "-A"]).unwrap();
        let flags_almost = Flags::configure_from(&cli_almost, &config).unwrap();
        assert_eq!(Display::AlmostAll, flags_almost.display);
        assert!(!flags_almost.system_protected);

        let cli_almost_sys = Cli::try_parse_from(["lsd", "-A", "--system-protected"]).unwrap();
        let flags_almost_sys = Flags::configure_from(&cli_almost_sys, &config).unwrap();
        assert_eq!(Display::AlmostAll, flags_almost_sys.display);
        assert!(flags_almost_sys.system_protected);
    }
}
