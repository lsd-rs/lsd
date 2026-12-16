//! This module defines the [Indicators] flag. To set it up from [Cli], a [Config] and its
//! [Default] value, use the [configure_from](Configurable::configure_from) method.

use super::Configurable;

use crate::app::Cli;
use crate::config_file::Config;

/// The flag showing whether to print file type indicators, and in which style.
#[derive(Clone, Debug, Copy, PartialEq, Eq, Default)]
pub enum Indicators {
    /// Do not print any indicators.
    #[default]
    None,
    /// Print an indicator for each file type (`-F`/`--classify`).
    Classify,
    /// Only append a slash to directory names (`-p`/`--slash`).
    Slash,
}

impl Configurable<Self> for Indicators {
    /// Get a potential `Indicators` value from [Cli].
    ///
    /// If the "indicators" argument is passed, this returns [Indicators::Classify] in a
    /// [Some]. If the "slash" argument is passed, this returns [Indicators::Slash] in a
    /// [Some]. Otherwise this returns [None]. The last of these arguments wins.
    fn from_cli(cli: &Cli) -> Option<Self> {
        if cli.indicators {
            Some(Self::Classify)
        } else if cli.slash {
            Some(Self::Slash)
        } else {
            None
        }
    }

    /// Get a potential `Indicators` value from a [Config].
    ///
    /// If `Config::indicators` is `true`, this returns [Indicators::Classify] in a
    /// [Some]. Otherwise, if `Config::slash` is `true`, this returns
    /// [Indicators::Slash] in a [Some]. If either has the value `false`, this returns
    /// [Indicators::None] in a [Some]. Otherwise this returns [None].
    fn from_config(config: &Config) -> Option<Self> {
        match (config.indicators, config.slash) {
            (Some(true), _) => Some(Self::Classify),
            (_, Some(true)) => Some(Self::Slash),
            (Some(false), _) | (_, Some(false)) => Some(Self::None),
            (None, None) => None,
        }
    }
}

#[cfg(test)]
mod test {
    use clap::Parser;

    use super::Indicators;

    use crate::app::Cli;
    use crate::config_file::Config;
    use crate::flags::Configurable;

    #[test]
    fn test_from_cli_none() {
        let argv = ["lsd"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(None, Indicators::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_classify() {
        let argv = ["lsd", "--classify"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Indicators::Classify), Indicators::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_slash() {
        let argv = ["lsd", "-p"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Indicators::Slash), Indicators::from_cli(&cli));

        let argv = ["lsd", "--slash"];
        let cli = Cli::try_parse_from(argv).unwrap();
        assert_eq!(Some(Indicators::Slash), Indicators::from_cli(&cli));
    }

    #[test]
    fn test_from_cli_classify_and_slash() {
        for (args, expected) in [
            (vec!["-Fp"], Indicators::Slash),
            (vec!["-pF"], Indicators::Classify),
            (vec!["-F", "-p"], Indicators::Slash),
            (vec!["-p", "-F"], Indicators::Classify),
            (vec!["--classify", "--slash"], Indicators::Slash),
            (vec!["--slash", "--classify"], Indicators::Classify),
            (vec!["-F", "-p", "-F"], Indicators::Classify),
            (vec!["-p", "-F", "-p"], Indicators::Slash),
        ] {
            let cli = Cli::try_parse_from(std::iter::once("lsd").chain(args)).unwrap();
            assert_eq!(Some(expected), Indicators::from_cli(&cli));
        }
    }

    #[test]
    fn test_from_config_none() {
        assert_eq!(None, Indicators::from_config(&Config::with_none()));
    }

    #[test]
    fn test_from_config_true() {
        let mut c = Config::with_none();
        c.indicators = Some(true);
        assert_eq!(Some(Indicators::Classify), Indicators::from_config(&c));
    }

    #[test]
    fn test_from_config_false() {
        let mut c = Config::with_none();
        c.indicators = Some(false);
        assert_eq!(Some(Indicators::None), Indicators::from_config(&c));
    }

    #[test]
    fn test_from_config_slash() {
        let mut c = Config::with_none();
        c.slash = Some(true);
        assert_eq!(Some(Indicators::Slash), Indicators::from_config(&c));
    }
}
