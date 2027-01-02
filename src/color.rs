use crossterm::style::Color;
use crossterm::style::{Attribute, ContentStyle, StyledContent, Stylize};
use lscolors::{Indicator, LsColors};
use std::path::Path;

pub use crate::flags::color::ThemeOption;
use crate::git::GitStatus;
use crate::print_output;
use crate::theme::{Theme, color::ColorTheme};
use jiff::{Span, SpanTotal, Timestamp, ToSpan, Unit};

#[allow(dead_code)]
#[derive(Hash, Debug, Eq, PartialEq, Clone)]
pub enum Elem {
    /// Node type
    File {
        exec: bool,
        uid: bool,
    },
    SymLink,
    BrokenSymLink,
    MissingSymLinkTarget,
    Dir {
        uid: bool,
    },
    Pipe,
    BlockDevice,
    CharDevice,
    Socket,
    Special,

    /// Permission
    Read,
    Write,
    Exec,
    ExecSticky,
    NoAccess,
    Octal,
    Acl,
    Context,

    /// Attributes
    Archive,
    AttributeRead,
    Hidden,
    System,

    /// Last Time Modified
    Date(i64),
    InvalidDate,

    /// User / Group Name
    User,
    Group,

    /// File Size
    NonFile,
    FileLarge,
    FileMedium,
    FileSmall,

    /// INode
    INode {
        valid: bool,
    },

    Links {
        valid: bool,
    },

    TreeEdge,

    GitStatus {
        status: GitStatus,
    },
}

impl Elem {
    fn has_suid(&self) -> bool {
        matches!(self, Elem::Dir { uid: true } | Elem::File { uid: true, .. })
    }

    pub fn get_color(&self, theme: &ColorTheme) -> Color {
        match self {
            Elem::File {
                exec: true,
                uid: true,
            } => theme.file_type.file.exec_uid,
            Elem::File {
                exec: false,
                uid: true,
            } => theme.file_type.file.uid_no_exec,
            Elem::File {
                exec: true,
                uid: false,
            } => theme.file_type.file.exec_no_uid,
            Elem::File {
                exec: false,
                uid: false,
            } => theme.file_type.file.no_exec_no_uid,
            Elem::SymLink => theme.file_type.symlink.default,
            Elem::BrokenSymLink => theme.file_type.symlink.broken,
            Elem::MissingSymLinkTarget => theme.file_type.symlink.missing_target,
            Elem::Dir { uid: true } => theme.file_type.dir.uid,
            Elem::Dir { uid: false } => theme.file_type.dir.no_uid,
            Elem::Pipe => theme.file_type.pipe,
            Elem::BlockDevice => theme.file_type.block_device,
            Elem::CharDevice => theme.file_type.char_device,
            Elem::Socket => theme.file_type.socket,
            Elem::Special => theme.file_type.special,

            Elem::Read => theme.permission.read,
            Elem::Write => theme.permission.write,
            Elem::Exec => theme.permission.exec,
            Elem::ExecSticky => theme.permission.exec_sticky,
            Elem::NoAccess => theme.permission.no_access,
            Elem::Octal => theme.permission.octal,
            Elem::Acl => theme.permission.acl,
            Elem::Context => theme.permission.context,

            Elem::Archive => theme.attributes.archive,
            Elem::AttributeRead => theme.attributes.read,
            Elem::Hidden => theme.attributes.hidden,
            Elem::System => theme.attributes.system,

            Elem::User => theme.user,
            Elem::Group => theme.group,
            Elem::NonFile => theme.size.none,
            Elem::FileLarge => theme.size.large,
            Elem::FileMedium => theme.size.medium,
            Elem::FileSmall => theme.size.small,
            Elem::INode { valid: true } => theme.inode.valid,
            Elem::INode { valid: false } => theme.inode.invalid,
            Elem::TreeEdge => theme.tree_edge,
            Elem::Links { valid: false } => theme.links.invalid,
            Elem::Links { valid: true } => theme.links.valid,

            Elem::GitStatus {
                status: GitStatus::Default,
            } => theme.git_status.default,
            Elem::GitStatus {
                status: GitStatus::Unmodified,
            } => theme.git_status.unmodified,
            Elem::GitStatus {
                status: GitStatus::Ignored,
            } => theme.git_status.ignored,
            Elem::GitStatus {
                status: GitStatus::NewInIndex,
            } => theme.git_status.new_in_index,
            Elem::GitStatus {
                status: GitStatus::NewInWorkdir,
            } => theme.git_status.new_in_workdir,
            Elem::GitStatus {
                status: GitStatus::Typechange,
            } => theme.git_status.typechange,
            Elem::GitStatus {
                status: GitStatus::Deleted,
            } => theme.git_status.deleted,
            Elem::GitStatus {
                status: GitStatus::Renamed,
            } => theme.git_status.renamed,
            Elem::GitStatus {
                status: GitStatus::Modified,
            } => theme.git_status.modified,
            Elem::GitStatus {
                status: GitStatus::Conflicted,
            } => theme.git_status.conflicted,
            Elem::Date(_) | Elem::InvalidDate => {
                // These are handled in style_default, not here
                Color::Blue
            }
        }
    }
}

pub type ColoredString = StyledContent<String>;

/// Unified timestamp-based date color entry
#[derive(Clone, Debug, PartialEq, Eq)]
struct TimestampColorEntry {
    timestamp: i64,
    color: Color,
}

pub struct Colors {
    theme: Option<ColorTheme>,
    lscolors: Option<LsColors>,
    default_date_color: Color,
    /// Sorted timestamp table: all entries (legacy, relative, absolute) converted to timestamps
    /// Sorted in ascending order (oldest first)
    timestamp_colors: Vec<TimestampColorEntry>,
}

impl Colors {
    pub fn new(t: ThemeOption) -> Self {
        let theme = match t {
            ThemeOption::NoColor => None,
            ThemeOption::Default | ThemeOption::NoLscolors => Some(Theme::default().color),
            ThemeOption::Custom => Some(
                Theme::from_path::<ColorTheme>(Path::new("colors").to_str().unwrap())
                    .unwrap_or_default(),
            ),
            ThemeOption::CustomLegacy(ref file) => {
                print_output!(
                    "Warning: the 'themes' directory is deprecated, use 'colors.yaml' instead.\n\n"
                );
                // TODO: drop the `themes` dir prefix, adding it here only for backwards compatibility
                Some(
                    Theme::from_path::<ColorTheme>(
                        Path::new("themes").join(file).to_str().unwrap_or(file),
                    )
                    .unwrap_or_default(),
                )
            }
        };
        let lscolors = match t {
            ThemeOption::Default | ThemeOption::Custom | ThemeOption::CustomLegacy(_) => {
                Some(LsColors::from_env().unwrap_or_default())
            }
            _ => None,
        };

        let (default_date_color, timestamp_colors) = if let Some(t) = &theme {
            let now = Timestamp::now().as_second();
            let mut timestamp_entries: Vec<TimestampColorEntry> = Vec::new();

            // Convert legacy config to timestamp entries (relative to now)
            if let Some(hour_old) = t.date.hour_old {
                timestamp_entries.push(TimestampColorEntry {
                    timestamp: now - 1.hours().total(Unit::Second).unwrap() as i64,
                    color: hour_old,
                });
            }

            if let Some(day_old) = t.date.day_old {
                timestamp_entries.push(TimestampColorEntry {
                    timestamp: now
                        - 1.days()
                            .total(SpanTotal::from(Unit::Second).days_are_24_hours())
                            .unwrap() as i64,
                    color: day_old,
                });
            }

            timestamp_entries.push(TimestampColorEntry {
                timestamp: i64::MIN,
                color: t.date.older,
            });

            // Convert relative config to timestamp entries
            for relative in &t.date.relative {
                if let Ok(span) = relative.threshold.parse::<Span>() {
                    if let Ok(total_seconds) =
                        span.total(SpanTotal::from(Unit::Second).days_are_24_hours())
                    {
                        let timestamp = now - total_seconds as i64;
                        timestamp_entries.push(TimestampColorEntry {
                            timestamp,
                            color: relative.color,
                        })
                    }
                }
            }

            // Convert absolute config to timestamp entries
            for absolute in &t.date.absolute {
                if let Ok(threshold) = absolute.threshold.parse::<Timestamp>() {
                    timestamp_entries.push(TimestampColorEntry {
                        timestamp: threshold.as_second(),
                        color: absolute.color,
                    });
                }
            }

            // Sort by timestamp (descending order - newest first)
            timestamp_entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

            (t.date.older, timestamp_entries)
        } else {
            (Color::Blue, Vec::new())
        };

        Self {
            theme,
            lscolors,
            default_date_color,
            timestamp_colors,
        }
    }

    pub fn colorize<S: Into<String>>(&self, input: S, elem: &Elem) -> ColoredString {
        self.style(elem).apply(input.into())
    }

    pub fn colorize_using_path(&self, input: String, path: &Path, elem: &Elem) -> ColoredString {
        let style_from_path = self.style_from_path(path);
        match style_from_path {
            Some(style_from_path) => style_from_path.apply(input),
            None => self.colorize(input, elem),
        }
    }

    pub fn colorize_file_type_indicator<S: Into<String>>(
        &self,
        input: S,
        elem: &Elem,
    ) -> ColoredString {
        match self.theme.as_ref().and_then(|t| t.file_type_indicator) {
            Some(color) => ContentStyle::default().with(color).apply(input.into()),
            None => self.colorize(input, elem),
        }
    }

    pub fn default_style() -> ContentStyle {
        ContentStyle::default()
    }

    fn style_from_path(&self, path: &Path) -> Option<ContentStyle> {
        match &self.lscolors {
            Some(lscolors) => lscolors.style_for_path(path).map(to_content_style),
            None => None,
        }
    }

    fn style(&self, elem: &Elem) -> ContentStyle {
        match &self.lscolors {
            Some(lscolors) => match self.get_indicator_from_elem(elem) {
                Some(style) => {
                    let style = lscolors.style_for_indicator(style);
                    style.map(to_content_style).unwrap_or_default()
                }
                None => self.style_default(elem),
            },
            None => self.style_default(elem),
        }
    }

    fn style_default(&self, elem: &Elem) -> ContentStyle {
        if let Some(t) = &self.theme {
            let color = match elem {
                Elem::Date(timestamp) => {
                    let mut color = self.default_date_color;

                    for entry in &self.timestamp_colors {
                        if *timestamp >= entry.timestamp {
                            color = entry.color;
                            break;
                        }
                    }

                    color
                }
                Elem::InvalidDate => {
                    // For invalid dates, use the oldest color if available, otherwise default
                    self.timestamp_colors
                        .last()
                        .map(|e| e.color)
                        .unwrap_or(self.default_date_color)
                }
                _ => elem.get_color(t),
            };

            let style_fg = ContentStyle::default().with(color);
            if elem.has_suid() {
                style_fg.on(Color::AnsiValue(124)) // Red3
            } else {
                style_fg
            }
        } else {
            ContentStyle::default()
        }
    }

    fn get_indicator_from_elem(&self, elem: &Elem) -> Option<Indicator> {
        let indicator_string = match elem {
            Elem::File { exec, uid } => match (exec, uid) {
                (_, true) => None,
                (true, false) => Some("ex"),
                (false, false) => Some("fi"),
            },
            Elem::Dir { uid } => {
                if *uid {
                    None
                } else {
                    Some("di")
                }
            }
            Elem::SymLink => Some("ln"),
            Elem::Pipe => Some("pi"),
            Elem::Socket => Some("so"),
            Elem::BlockDevice => Some("bd"),
            Elem::CharDevice => Some("cd"),
            Elem::BrokenSymLink => Some("or"),
            Elem::MissingSymLinkTarget => Some("mi"),
            _ => None,
        };

        match indicator_string {
            Some(ids) => Indicator::from(ids),
            None => None,
        }
    }
}

fn to_content_style(ls: &lscolors::Style) -> ContentStyle {
    let to_crossterm_color = |c: &lscolors::Color| match c {
        lscolors::style::Color::RGB(r, g, b) => Color::Rgb {
            r: *r,
            g: *g,
            b: *b,
        },
        lscolors::style::Color::Fixed(n) => Color::AnsiValue(*n),
        lscolors::style::Color::Black => Color::Black,
        lscolors::style::Color::Red => Color::DarkRed,
        lscolors::style::Color::Green => Color::DarkGreen,
        lscolors::style::Color::Yellow => Color::DarkYellow,
        lscolors::style::Color::Blue => Color::DarkBlue,
        lscolors::style::Color::Magenta => Color::DarkMagenta,
        lscolors::style::Color::Cyan => Color::DarkCyan,
        lscolors::style::Color::White => Color::Grey,
        lscolors::style::Color::BrightBlack => Color::DarkGrey,
        lscolors::style::Color::BrightRed => Color::Red,
        lscolors::style::Color::BrightGreen => Color::Green,
        lscolors::style::Color::BrightYellow => Color::Yellow,
        lscolors::style::Color::BrightBlue => Color::Blue,
        lscolors::style::Color::BrightMagenta => Color::Magenta,
        lscolors::style::Color::BrightCyan => Color::Cyan,
        lscolors::style::Color::BrightWhite => Color::White,
    };
    let mut style = ContentStyle {
        foreground_color: ls.foreground.as_ref().map(to_crossterm_color),
        background_color: ls.background.as_ref().map(to_crossterm_color),
        ..ContentStyle::default()
    };

    if ls.font_style.bold {
        style.attributes.set(Attribute::Bold);
    }
    if ls.font_style.dimmed {
        style.attributes.set(Attribute::Dim);
    }
    if ls.font_style.italic {
        style.attributes.set(Attribute::Italic);
    }
    if ls.font_style.underline {
        style.attributes.set(Attribute::Underlined);
    }
    if ls.font_style.rapid_blink {
        style.attributes.set(Attribute::RapidBlink);
    }
    if ls.font_style.slow_blink {
        style.attributes.set(Attribute::SlowBlink);
    }
    if ls.font_style.reverse {
        style.attributes.set(Attribute::Reverse);
    }
    if ls.font_style.hidden {
        style.attributes.set(Attribute::Hidden);
    }
    if ls.font_style.strikethrough {
        style.attributes.set(Attribute::CrossedOut);
    }

    style
}

#[cfg(test)]
mod tests {
    use super::Colors;
    use crate::color::ThemeOption;
    use crate::theme::color::ColorTheme;
    #[test]
    fn test_color_new_no_color_theme() {
        assert!(Colors::new(ThemeOption::NoColor).theme.is_none());
    }

    #[test]
    fn test_color_new_custom_theme() {
        assert_eq!(
            Colors::new(ThemeOption::Custom).theme,
            Some(ColorTheme::default_dark()),
        );
    }

    #[test]
    fn test_color_new_custom_no_file_theme() {
        assert_eq!(
            Colors::new(ThemeOption::Custom).theme,
            Some(ColorTheme::default_dark()),
        );
    }

    #[test]
    fn test_color_new_bad_legacy_custom_theme() {
        assert_eq!(
            Colors::new(ThemeOption::CustomLegacy("not-existed".to_string())).theme,
            Some(ColorTheme::default_dark()),
        );
    }

    #[test]
    fn test_colorize_file_type_indicator_override_and_fallback() {
        use super::Elem;
        use crossterm::style::{Color, Stylize};
        use lscolors::LsColors;

        let lscolors = LsColors::from_string("di=01;34:fi=00;33");

        // Override takes precedence over both theme defaults and LS_COLORS.
        let mut override_theme = ColorTheme::default_dark();
        override_theme.file_type_indicator = Some(Color::AnsiValue(15));
        let colors = Colors {
            theme: Some(override_theme),
            lscolors: Some(lscolors.clone()),
            default_date_color: Color::Blue,
            timestamp_colors: Vec::new(),
        };
        assert_eq!(
            colors.colorize_file_type_indicator('d', &Elem::Dir { uid: false }),
            "d".to_string().with(Color::AnsiValue(15)),
        );
        assert_eq!(
            colors.colorize_file_type_indicator(
                '.',
                &Elem::File {
                    exec: false,
                    uid: false,
                }
            ),
            ".".to_string().with(Color::AnsiValue(15)),
        );

        // When unset, LS_COLORS is used as before.
        let colors_with_ls = Colors {
            theme: Some(ColorTheme::default_dark()),
            lscolors: Some(lscolors),
            default_date_color: Color::Blue,
            timestamp_colors: Vec::new(),
        };
        assert_eq!(
            colors_with_ls.colorize_file_type_indicator('d', &Elem::Dir { uid: false }),
            "d".to_string().with(Color::DarkBlue).bold(),
        );

        // When unset and LS_COLORS is disabled, theme file_type color is used.
        let colors_no_ls = Colors::new(ThemeOption::NoLscolors);
        assert_eq!(
            colors_no_ls.colorize_file_type_indicator('d', &Elem::Dir { uid: false }),
            "d".to_string().with(Color::AnsiValue(33)),
        );

        // NoColor leaves indicator unstyled.
        let no_color = Colors::new(ThemeOption::NoColor);
        assert_eq!(
            no_color.colorize_file_type_indicator('d', &Elem::Dir { uid: false }),
            crossterm::style::ContentStyle::default().apply("d".to_string()),
        );
    }

    #[test]
    fn test_file_type_render_with_indicator_override() {
        use crate::meta::FileType;
        use crossterm::style::{Color, Stylize};
        use lscolors::LsColors;

        let override_color = Color::AnsiValue(15);
        let theme: ColorTheme = serde_yaml::from_str("file-type-indicator: 15").unwrap();
        let colors = Colors {
            theme: Some(theme),
            lscolors: Some(LsColors::from_string("di=01;34:fi=00;33:ln=01;36")),
            default_date_color: Color::Blue,
            timestamp_colors: Vec::new(),
        };

        for (file_type, symbol) in [
            (
                FileType::File {
                    uid: false,
                    exec: false,
                },
                ".",
            ),
            (
                FileType::File {
                    uid: false,
                    exec: true,
                },
                ".",
            ),
            (FileType::Directory { uid: false }, "d"),
            (FileType::Pipe, "|"),
            (FileType::SymLink { is_dir: false }, "l"),
            (FileType::BlockDevice, "b"),
            (FileType::CharDevice, "c"),
            (FileType::Socket, "s"),
            (FileType::Special, "?"),
        ] {
            assert_eq!(
                symbol.to_string().with(override_color),
                file_type.render(&colors)
            );
        }
    }
}

#[cfg(test)]
mod elem {
    use super::Elem;
    use crate::theme::{color, color::ColorTheme};
    use crossterm::style::Color;

    #[cfg(test)]
    fn test_theme() -> ColorTheme {
        ColorTheme {
            user: Color::AnsiValue(230),  // Cornsilk1
            group: Color::AnsiValue(187), // LightYellow3
            permission: color::Permission {
                read: Color::Green,
                write: Color::Yellow,
                exec: Color::Red,
                exec_sticky: Color::Magenta,
                no_access: Color::AnsiValue(245), // Grey
                octal: Color::AnsiValue(6),
                acl: Color::DarkCyan,
                context: Color::Cyan,
            },
            attributes: color::Attributes {
                read: Color::Green,
                archive: Color::Yellow,
                hidden: Color::Red,
                system: Color::Magenta,
            },
            file_type: color::FileType {
                file: color::File {
                    exec_uid: Color::AnsiValue(40),        // Green3
                    uid_no_exec: Color::AnsiValue(184),    // Yellow3
                    exec_no_uid: Color::AnsiValue(40),     // Green3
                    no_exec_no_uid: Color::AnsiValue(184), // Yellow3
                },
                dir: color::Dir {
                    uid: Color::AnsiValue(33),    // DodgerBlue1
                    no_uid: Color::AnsiValue(33), // DodgerBlue1
                },
                pipe: Color::AnsiValue(44), // DarkTurquoise
                symlink: color::Symlink {
                    default: Color::AnsiValue(44),         // DarkTurquoise
                    broken: Color::AnsiValue(124),         // Red3
                    missing_target: Color::AnsiValue(124), // Red3
                },
                block_device: Color::AnsiValue(44), // DarkTurquoise
                char_device: Color::AnsiValue(172), // Orange3
                socket: Color::AnsiValue(44),       // DarkTurquoise
                special: Color::AnsiValue(44),      // DarkTurquoise
            },
            date: color::Date {
                hour_old: Some(Color::AnsiValue(40)), // Green3
                day_old: Some(Color::AnsiValue(42)),  // SpringGreen2
                older: Color::AnsiValue(36),          // DarkCyan
                relative: Vec::new(),
                absolute: Vec::new(),
            },
            size: color::Size {
                none: Color::AnsiValue(245),   // Grey
                small: Color::AnsiValue(229),  // Wheat1
                medium: Color::AnsiValue(216), // LightSalmon1
                large: Color::AnsiValue(172),  // Orange3
            },
            inode: color::INode {
                valid: Color::AnsiValue(13),    // Pink
                invalid: Color::AnsiValue(245), // Grey
            },
            links: color::Links {
                valid: Color::AnsiValue(13),    // Pink
                invalid: Color::AnsiValue(245), // Grey
            },
            tree_edge: Color::AnsiValue(245), // Grey
            file_type_indicator: None,
            git_status: Default::default(),
        }
    }

    #[test]
    fn test_default_theme_color() {
        assert_eq!(
            Elem::File {
                exec: true,
                uid: true
            }
            .get_color(&test_theme()),
            Color::AnsiValue(40),
        );
        assert_eq!(
            Elem::File {
                exec: false,
                uid: true
            }
            .get_color(&test_theme()),
            Color::AnsiValue(184),
        );
        assert_eq!(
            Elem::File {
                exec: true,
                uid: false
            }
            .get_color(&test_theme()),
            Color::AnsiValue(40),
        );
        assert_eq!(
            Elem::File {
                exec: false,
                uid: false
            }
            .get_color(&test_theme()),
            Color::AnsiValue(184),
        );
    }
}
