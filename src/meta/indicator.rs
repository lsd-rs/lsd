use crate::color::{ColoredString, Colors};
use crate::flags::{Flags, Indicators};
use crate::meta::FileType;

#[derive(Clone, Debug)]
pub struct Indicator(&'static str);

impl From<FileType> for Indicator {
    fn from(file_type: FileType) -> Self {
        let res = match file_type {
            FileType::Directory { .. } => "/",
            FileType::File { exec: true, .. } => "*",
            FileType::Pipe => "|",
            FileType::Socket => "=",
            FileType::SymLink { .. } => "@",
            _ => "",
        };

        Indicator(res)
    }
}

impl Indicator {
    pub fn render(&self, flags: &Flags) -> ColoredString {
        let indicator = match flags.display_indicators {
            Indicators::Classify => self.0,
            // Only directories get a slash; their indicator is "/".
            Indicators::Slash if self.0 == "/" => "/",
            Indicators::Slash | Indicators::None => "",
        };
        ColoredString::new(Colors::default_style(), indicator.to_string())
    }
}

#[cfg(test)]
mod test {
    use super::Indicator;
    use crate::flags::{Flags, Indicators};
    use crate::meta::FileType;

    #[test]
    fn test_directory_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Classify,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::Directory { uid: false });

        assert_eq!("/", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_executable_file_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Classify,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::File {
            uid: false,
            exec: true,
        });

        assert_eq!("*", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_socket_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Classify,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::Socket);

        assert_eq!("=", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_symlink_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Classify,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::SymLink { is_dir: false });
        assert_eq!("@", file_type.render(&flags).to_string());

        let file_type = Indicator::from(FileType::SymLink { is_dir: true });
        assert_eq!("@", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_not_represented_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Classify,
            ..Default::default()
        };

        // The File type doesn't have any indicator
        let file_type = Indicator::from(FileType::File {
            exec: false,
            uid: false,
        });

        assert_eq!("", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_slash_directory_indicator() {
        let flags = Flags {
            display_indicators: Indicators::Slash,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::Directory { uid: false });

        assert_eq!("/", file_type.render(&flags).to_string());
    }

    #[test]
    fn test_slash_no_indicator_for_other_types() {
        let flags = Flags {
            display_indicators: Indicators::Slash,
            ..Default::default()
        };

        let file_type = Indicator::from(FileType::File {
            uid: false,
            exec: true,
        });
        assert_eq!("", file_type.render(&flags).to_string());

        let file_type = Indicator::from(FileType::SymLink { is_dir: true });
        assert_eq!("", file_type.render(&flags).to_string());

        let file_type = Indicator::from(FileType::Socket);
        assert_eq!("", file_type.render(&flags).to_string());
    }
}
