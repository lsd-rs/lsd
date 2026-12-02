//! This module defines the [Dereference] flag. To set it up from [Cli], a [Config] and its
//! [Default] value, use the [configure_from](Configurable::configure_from) method.

use super::Configurable;

use crate::app::Cli;
use crate::config_file::Config;

/// Which symbolic links to follow when reading file information.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dereference {
    #[default]
    Never,
    CommandLine,
    All,
}

impl Configurable<Self> for Dereference {
    fn from_cli(cli: &Cli) -> Option<Self> {
        if cli.dereference {
            Some(Self::All)
        } else if cli.dereference_command_line {
            Some(Self::CommandLine)
        } else {
            None
        }
    }

    fn from_config(config: &Config) -> Option<Self> {
        config
            .dereference
            .map(|follow| if follow { Self::All } else { Self::Never })
    }
}

#[cfg(test)]
mod test {
    use clap::Parser;

    use super::Dereference;

    use crate::app::Cli;
    use crate::config_file::Config;
    use crate::flags::Configurable;

    #[test]
    fn test_from_cli_none() {
        let argv = ["lsd"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(None, Dereference::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_true() {
        let argv = ["lsd", "--dereference"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Dereference::All), Dereference::from_cli(&cli));
    }

    #[test]
    fn test_command_line_overrides() {
        let mut config = Config::with_none();
        config.dereference = Some(true);
        for (argument, expected) in [
            ("-H", Dereference::CommandLine),
            ("-LH", Dereference::CommandLine),
            ("-HL", Dereference::All),
        ] {
            let cli = Cli::try_parse_from(["lsd", argument]).unwrap();
            assert_eq!(expected, Dereference::configure_from(&cli, &config));
        }
    }

    #[test]
    fn test_from_config_none() {
        assert_eq!(None, Dereference::from_config(&Config::with_none()));
    }

    #[test]
    fn test_from_config_true() {
        let mut c = Config::with_none();
        c.dereference = Some(true);
        assert_eq!(Some(Dereference::All), Dereference::from_config(&c));
    }

    #[test]
    fn test_from_config_false() {
        let mut c = Config::with_none();
        c.dereference = Some(false);
        assert_eq!(Some(Dereference::Never), Dereference::from_config(&c));
    }
}
