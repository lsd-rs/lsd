use crate::color::{ColoredString, Colors, Elem};
use crate::flags::{Flags, SizeFlag};
use std::fs::Metadata;

const KB: u64 = 1024;
const MB: u64 = 1024_u64.pow(2);
const GB: u64 = 1024_u64.pow(3);
const TB: u64 = 1024_u64.pow(4);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unit {
    Byte,
    Kilo,
    Mega,
    Giga,
    Tera,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Size {
    bytes: u64,
    device: Option<(u64, u64)>,
}

impl From<&Metadata> for Size {
    fn from(meta: &Metadata) -> Self {
        let bytes = meta.len();

        #[cfg(unix)]
        {
            use std::os::unix::fs::{FileTypeExt, MetadataExt};

            let file_type = meta.file_type();
            if file_type.is_char_device() || file_type.is_block_device() {
                let rdev = meta.rdev();
                return Self {
                    bytes,
                    device: Some((libc::major(rdev) as u64, libc::minor(rdev) as u64)),
                };
            }
        }

        Self {
            bytes,
            device: None,
        }
    }
}

impl Size {
    pub fn new(bytes: u64) -> Self {
        Self {
            bytes,
            device: None,
        }
    }

    #[cfg(unix)]
    pub fn allocated(meta: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;

        // st_blocks counts 512-byte units, independent of the filesystem block size.
        meta.blocks().checked_mul(512).map(Self::new)
    }

    #[cfg(windows)]
    pub fn allocated(_: &Metadata) -> Option<Self> {
        None
    }

    pub fn blocks(&self) -> u64 {
        self.bytes.div_ceil(KB)
    }

    pub fn render_blocks(&self, colors: &Colors, width: usize) -> ColoredString {
        self.paint(colors, format!("{:>width$}", self.blocks()))
    }

    pub fn get_bytes(&self) -> u64 {
        self.bytes
    }

    fn format_size(&self, number: f64) -> String {
        format!("{0:.1$}", number, if number < 10.0 { 1 } else { 0 })
    }

    fn get_unit(&self, flags: &Flags) -> Unit {
        if flags.size == SizeFlag::Bytes {
            return Unit::Byte;
        }

        // Match GNU ls -h unit boundaries: above 1023 of the current unit,
        // rounding up would reach 1024. Keep our own rounding for display.
        match self.bytes {
            b if b < KB => Unit::Byte,
            b if b <= MB - KB => Unit::Kilo,
            b if b <= GB - MB => Unit::Mega,
            b if b <= TB - GB => Unit::Giga,
            _ => Unit::Tera,
        }
    }

    /// The value shown for this size in the given unit, e.g. "4.0" or "420".
    fn scaled_value(&self, unit_size: u64) -> String {
        self.format_size(((self.bytes as f64 / unit_size as f64) * 10.0).round() / 10.0)
    }

    pub fn render(
        &self,
        colors: &Colors,
        flags: &Flags,
        val_alignment: Option<usize>,
    ) -> ColoredString {
        let val_content = self.render_value(colors, flags);
        let left_pad = if let Some(align) = val_alignment {
            " ".repeat(align - val_content.content().len())
        } else {
            "".to_string()
        };

        let mut strings: Vec<ColoredString> = vec![
            ColoredString::new(Colors::default_style(), left_pad),
            val_content,
        ];
        if self.device.is_none() {
            if flags.size == SizeFlag::Default {
                strings.push(ColoredString::new(Colors::default_style(), " ".into()));
            }
            strings.push(self.render_unit(colors, flags));
        }

        let res = strings
            .into_iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
            .join("");
        ColoredString::new(Colors::default_style(), res)
    }

    fn paint(&self, colors: &Colors, content: String) -> ColoredString {
        let bytes = self.get_bytes();

        let elem = if bytes >= GB {
            &Elem::FileLarge
        } else if bytes >= MB {
            &Elem::FileMedium
        } else {
            &Elem::FileSmall
        };

        colors.colorize(content, elem)
    }

    pub fn render_value(&self, colors: &Colors, flags: &Flags) -> ColoredString {
        let content = self.value_string(flags);

        self.paint(colors, content)
    }

    pub fn value_string(&self, flags: &Flags) -> String {
        if let Some((major, minor)) = self.device {
            return format!("{major}, {minor}");
        }

        let unit = self.get_unit(flags);

        match unit {
            Unit::Byte => self.bytes.to_string(),
            Unit::Kilo => self.scaled_value(KB),
            Unit::Mega => self.scaled_value(MB),
            Unit::Giga => self.scaled_value(GB),
            Unit::Tera => self.scaled_value(TB),
        }
    }

    pub fn render_unit(&self, colors: &Colors, flags: &Flags) -> ColoredString {
        let content = self.unit_string(flags);

        self.paint(colors, content)
    }

    pub fn unit_string(&self, flags: &Flags) -> String {
        if self.device.is_some() {
            return String::new();
        }

        let unit = self.get_unit(flags);

        match flags.size {
            SizeFlag::Default => match unit {
                Unit::Byte => String::from('B'),
                Unit::Kilo => String::from("KB"),
                Unit::Mega => String::from("MB"),
                Unit::Giga => String::from("GB"),
                Unit::Tera => String::from("TB"),
            },
            SizeFlag::Short => match unit {
                Unit::Byte => String::from('B'),
                Unit::Kilo => String::from('K'),
                Unit::Mega => String::from('M'),
                Unit::Giga => String::from('G'),
                Unit::Tera => String::from('T'),
            },
            SizeFlag::Bytes => String::from(""),
        }
    }
}

#[cfg(test)]
mod test {
    use super::{GB, KB, MB, Size, TB};
    use crate::color::{Colors, ThemeOption};
    use crate::flags::{Flags, SizeFlag};

    #[test]
    fn render_byte() {
        let size = Size::new(42); // == 42 bytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");

        assert_eq!(size.unit_string(&flags), "B");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "B");
        flags.size = SizeFlag::Bytes;
        assert_eq!(size.unit_string(&flags), "");
    }

    #[test]
    fn render_10_minus_kilobyte() {
        let size = Size::new(4 * KB); // 4 kilobytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "4.0");
        assert_eq!(size.unit_string(&flags), "KB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "K");
    }

    #[test]
    fn render_kilobyte() {
        let size = Size::new(42 * KB); // 42 kilobytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "KB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "K");
    }

    #[test]
    fn render_100_plus_kilobyte() {
        let size = Size::new(420 * KB + 420); // 420.4 kilobytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "420");
        assert_eq!(size.unit_string(&flags), "KB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "K");
    }

    #[test]
    fn render_10_minus_megabyte() {
        let size = Size::new(4 * MB); // 4 megabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "4.0");
        assert_eq!(size.unit_string(&flags), "MB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "M");
    }

    #[test]
    fn render_megabyte() {
        let size = Size::new(42 * MB); // 42 megabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "MB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "M");
    }

    #[test]
    fn render_100_plus_megabyte() {
        let size = Size::new(420 * MB + 420 * KB); // 420.4 megabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "420");
        assert_eq!(size.unit_string(&flags), "MB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "M");
    }

    #[test]
    fn render_10_minus_gigabyte() {
        let size = Size::new(4 * GB); // 4 gigabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "4.0");
        assert_eq!(size.unit_string(&flags), "GB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "G");
    }

    #[test]
    fn render_gigabyte() {
        let size = Size::new(42 * GB); // 42 gigabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "GB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "G");
    }

    #[test]
    fn render_100_plus_gigabyte() {
        let size = Size::new(420 * GB + 420 * MB); // 420.4 gigabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "420");
        assert_eq!(size.unit_string(&flags), "GB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "G");
    }

    #[test]
    fn render_10_minus_terabyte() {
        let size = Size::new(4 * TB); // 4 terabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "4.0");
        assert_eq!(size.unit_string(&flags), "TB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "T");
    }

    #[test]
    fn render_terabyte() {
        let size = Size::new(42 * TB); // 42 terabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "TB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "T");
    }

    #[test]
    fn render_100_plus_terabyte() {
        let size = Size::new(420 * TB + 420 * GB); // 420.4 terabytes
        let mut flags = Flags::default();

        assert_eq!(size.value_string(&flags), "420");
        assert_eq!(size.unit_string(&flags), "TB");
        flags.size = SizeFlag::Short;
        assert_eq!(size.unit_string(&flags), "T");
    }

    #[test]
    fn adjacent_bytes_at_gnu_ls_unit_promotion_boundaries() {
        // First byte displayed in the higher unit by GNU ls -lh.
        for (first_promoted, lower, upper, lower_short, upper_short) in [
            (1_024, "B", "KB", "B", "K"),
            (1_047_553, "KB", "MB", "K", "M"),
            (1_072_693_249, "MB", "GB", "M", "G"),
            (1_098_437_885_953, "GB", "TB", "G", "T"),
        ] {
            for (bytes, value, default_unit, short_unit) in [
                (first_promoted - 1, "1023", lower, lower_short),
                (first_promoted, "1.0", upper, upper_short),
            ] {
                let size = Size::new(bytes);
                let mut flags = Flags::default();
                assert_eq!(size.value_string(&flags), value, "{bytes} bytes");
                assert_eq!(size.unit_string(&flags), default_unit, "{bytes} bytes");
                flags.size = SizeFlag::Short;
                assert_eq!(size.value_string(&flags), value, "{bytes} bytes");
                assert_eq!(size.unit_string(&flags), short_unit, "{bytes} bytes");
                flags.size = SizeFlag::Bytes;
                assert_eq!(size.value_string(&flags), bytes.to_string());
                assert_eq!(size.unit_string(&flags), "");
            }
        }
    }

    #[test]
    fn render_with_a_fraction() {
        let size = Size::new(42 * KB + 103); // 42.1 kilobytes
        let flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "KB");
    }

    #[test]
    fn render_with_a_truncated_fraction() {
        let size = Size::new(42 * KB + 1); // 42.001 kilobytes == 42 kilobytes
        let flags = Flags::default();

        assert_eq!(size.value_string(&flags), "42");
        assert_eq!(size.unit_string(&flags), "KB");
    }

    #[test]
    fn render_short_nospaces() {
        let size = Size::new(42 * KB); // 42 kilobytes
        let flags = Flags {
            size: SizeFlag::Short,
            ..Default::default()
        };
        let colors = Colors::new(ThemeOption::NoColor);

        assert_eq!(size.render(&colors, &flags, Some(2)).to_string(), "42K");
        assert_eq!(size.render(&colors, &flags, Some(3)).to_string(), " 42K");
    }

    #[test]
    fn render_device_numbers_without_size_unit() {
        let size = Size {
            bytes: 0,
            device: Some((10, 235)),
        };
        let colors = Colors::new(ThemeOption::NoColor);

        for size_flag in [SizeFlag::Default, SizeFlag::Short, SizeFlag::Bytes] {
            let flags = Flags {
                size: size_flag,
                ..Default::default()
            };
            assert_eq!(size.value_string(&flags), "10, 235");
            assert_eq!(size.unit_string(&flags), "");
        }

        let flags = Flags::default();
        assert_eq!(
            size.render(&colors, &flags, Some(8)).to_string(),
            " 10, 235"
        );
    }
}
