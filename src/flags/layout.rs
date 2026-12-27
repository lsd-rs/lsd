//! This module defines the [Layout] flag. To set it up from [Cli], a [Config] and its
//! [Default] value, use its [configure_from](Configurable::configure_from) method.

use crate::app::Cli;
use crate::config_file::Config;

use super::Configurable;

use serde::Deserialize;

/// The flag showing which output layout to print.
#[derive(Clone, Debug, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Grid,
    Tree,
    OneLine,
}

impl Configurable<Layout> for Layout {
    fn configure_from(cli: &Cli, config: &Config) -> Self {
        Self::from_cli(cli).unwrap_or_else(|| {
            match (cli.allocated_size, Self::from_config(config)) {
                (true, Some(Self::Tree)) => Self::Tree,
                (true, _) => Self::OneLine,
                (false, layout) => layout.unwrap_or_default(),
            }
        })
    }

    /// Get a potential `Layout` variant from [Cli].
    ///
    /// Keep the tree or grid layout when requested. Otherwise, use one line per entry
    /// when displaying multiple columns so each column stays with its file.
    fn from_cli(cli: &Cli) -> Option<Self> {
        if cli.tree {
            Some(Self::Tree)
        } else if cli.grid {
            Some(Self::Grid)
        } else if cli.long || cli.oneline || cli.inode || cli.context || cli.blocks.len() > 1 {
            Some(Self::OneLine)
        } else {
            None
        }
    }

    /// Get a potential Layout variant from a [Config].
    ///
    /// If the `Config::layout` has value and is one of "tree", "oneline" or "grid",
    /// this returns the corresponding `Layout` variant in a [Some].
    /// Otherwise this returns [None].
    fn from_config(config: &Config) -> Option<Self> {
        config.layout
    }
}

#[cfg(test)]
mod test {
    use clap::Parser;

    use super::Layout;

    use crate::app::Cli;
    use crate::config_file::Config;
    use crate::flags::Configurable;

    #[test]
    fn test_from_cli_none() {
        let argv = ["lsd"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(None, Layout::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_tree() {
        let argv = ["lsd", "--tree"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Layout::Tree), Layout::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_oneline() {
        let argv = ["lsd", "--oneline"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Layout::OneLine), Layout::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_oneline_through_long() {
        let argv = ["lsd", "--long"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Layout::OneLine), Layout::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_oneline_through_blocks() {
        let argv = ["lsd", "--blocks", "permission,name"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Layout::OneLine), Layout::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_grid_keeps_grid_with_multiple_columns() {
        for argv in [
            vec!["lsd", "--grid"],
            vec!["lsd", "--grid", "--blocks", "size,name"],
            vec!["lsd", "--grid", "--long"],
            vec!["lsd", "--grid", "--inode"],
            vec!["lsd", "--grid", "--allocated-size"],
        ] {
            let cli = Cli::try_parse_from(&argv).unwrap();
            assert_eq!(Some(Layout::Grid), Layout::from_cli(&cli), "{argv:?}");
        }
    }

    #[test]
    fn test_from_cli_last_layout_flag_wins() {
        for (argv, expected) in [
            (["lsd", "--oneline", "--grid"], Layout::Grid),
            (["lsd", "--grid", "--oneline"], Layout::OneLine),
            (["lsd", "--tree", "--grid"], Layout::Grid),
            (["lsd", "--grid", "--tree"], Layout::Tree),
        ] {
            let cli = Cli::try_parse_from(argv).unwrap();
            assert_eq!(Some(expected), Layout::from_cli(&cli), "{argv:?}");
        }
    }

    #[test]
    fn test_allocated_size_config_layout_precedence() {
        let mut config = Config::with_none();
        for (layout, expected) in [
            (Layout::Tree, Layout::Tree),
            (Layout::Grid, Layout::OneLine),
            (Layout::OneLine, Layout::OneLine),
        ] {
            config.layout = Some(layout);
            let cli = Cli::try_parse_from(["lsd", "-s"]).unwrap();
            assert_eq!(expected, Layout::configure_from(&cli, &config));
        }
        config.layout = Some(Layout::Tree);
        let cli = Cli::try_parse_from(["lsd", "-s", "--oneline"]).unwrap();
        assert_eq!(Layout::OneLine, Layout::configure_from(&cli, &config));
        let cli = Cli::try_parse_from(["lsd", "-s", "--tree"]).unwrap();
        assert_eq!(Layout::Tree, Layout::configure_from(&cli, &config));
    }

    #[test]
    fn test_from_config_none() {
        assert_eq!(None, Layout::from_config(&Config::with_none()));
    }

    #[test]
    fn test_from_config_tree() {
        let mut c = Config::with_none();
        c.layout = Some(Layout::Tree);
        assert_eq!(Some(Layout::Tree), Layout::from_config(&c));
    }

    #[test]
    fn test_from_config_oneline() {
        let mut c = Config::with_none();
        c.layout = Some(Layout::OneLine);
        assert_eq!(Some(Layout::OneLine), Layout::from_config(&c));
    }

    #[test]
    fn test_from_config_grid() {
        let mut c = Config::with_none();
        c.layout = Some(Layout::Grid);
        assert_eq!(Some(Layout::Grid), Layout::from_config(&c));
    }
}
