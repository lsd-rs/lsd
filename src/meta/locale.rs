use chrono::Locale;
use once_cell::sync::OnceCell;
use sys_locale::get_locale;

/// Locale name used for strftime-style date formatting.
///
/// sys-locale 0.3.1 does not consult `LC_TIME`. On Unix it reads `LC_ALL`,
/// then `LC_CTYPE`, then `LANG`; on macOS and Windows it does not read
/// environment variables. Under `LC_ALL=C` it already returns `C`. `C` and
/// `C.UTF-8` were not mapped to chrono's `POSIX` name, so the lookup fell
/// back to `en_US` and `%X` used a 12-hour clock. This reads `LC_ALL`, then
/// `LC_TIME`, then `LANG`, and maps `C` / `C.UTF-8` to `POSIX`.
fn locale_str() -> String {
    let lc_all = env_nonempty("LC_ALL");
    let lc_time = env_nonempty("LC_TIME");
    let lang = env_nonempty("LANG");
    let fallback = get_locale();
    resolve_locale_name(
        lc_all.as_deref(),
        lc_time.as_deref(),
        lang.as_deref(),
        fallback.as_deref(),
    )
}

fn env_nonempty(key: &str) -> Option<String> {
    std::env::var_os(key)
        .map(|value| value.into_string().unwrap_or_else(|_| "C".to_string()))
        .filter(|value| !value.trim().is_empty())
}

fn resolve_locale_name(
    lc_all: Option<&str>,
    lc_time: Option<&str>,
    lang: Option<&str>,
    fallback: Option<&str>,
) -> String {
    let raw = [lc_all, lc_time, lang, fallback]
        .into_iter()
        .flatten()
        .find(|value| !value.trim().is_empty())
        .unwrap_or("C");
    normalize_locale_name(raw)
}

/// Turn a POSIX or BCP-47 locale tag into a `pure_rust_locales` name.
///
/// `en_GB.UTF-8` and `en-GB` both become `en_GB`. `C` and `C.UTF-8` become
/// `POSIX`, which is the name chrono uses for the C locale.
fn normalize_locale_name(raw: &str) -> String {
    let trimmed = raw.trim();
    let (head, modifier) = match trimmed.split_once('@') {
        Some((head, modifier)) => (head, Some(modifier)),
        None => (trimmed, None),
    };
    let head = head.split_once('.').map(|(base, _)| base).unwrap_or(head);
    if head.eq_ignore_ascii_case("c") || head.eq_ignore_ascii_case("posix") {
        return "POSIX".to_string();
    }

    match modifier {
        Some(modifier) => format!("{head}@{modifier}").replace('-', "_"),
        None => head.replace('-', "_"),
    }
}

/// Finds current locale
pub fn current_locale() -> Locale {
    static CACHE: OnceCell<Locale> = OnceCell::new();

    *CACHE.get_or_init(|| Locale::try_from(locale_str().as_str()).unwrap_or(Locale::POSIX))
}

#[cfg(test)]
mod tests {
    use super::{normalize_locale_name, resolve_locale_name};
    use chrono::{Locale, TimeZone};

    #[test]
    fn c_and_c_utf8_are_the_posix_locale() {
        assert_eq!(normalize_locale_name("C"), "POSIX");
        assert_eq!(normalize_locale_name("C.UTF-8"), "POSIX");
        assert_eq!(normalize_locale_name("c.utf8"), "POSIX");
        assert_eq!(normalize_locale_name("POSIX"), "POSIX");
    }

    #[test]
    fn strips_codeset_and_accepts_bcp47_hyphens() {
        assert_eq!(normalize_locale_name("en_GB.UTF-8"), "en_GB");
        assert_eq!(normalize_locale_name("en-US"), "en_US");
        assert_eq!(normalize_locale_name("aa_ER@saaho"), "aa_ER@saaho");
        assert_eq!(
            normalize_locale_name("ca_ES.UTF-8@valencia"),
            "ca_ES@valencia"
        );
    }

    #[test]
    fn lc_time_wins_over_lang_and_ctype_fallback() {
        assert_eq!(
            resolve_locale_name(None, Some("C"), Some("en_US.UTF-8"), Some("en-US")),
            "POSIX"
        );
        assert_eq!(
            resolve_locale_name(
                Some("C.UTF-8"),
                Some("en_US.UTF-8"),
                Some("en_US.UTF-8"),
                None
            ),
            "POSIX"
        );
        assert_eq!(
            resolve_locale_name(Some("en_US.UTF-8"), Some("C"), None, None),
            "en_US"
        );
        assert_eq!(
            resolve_locale_name(None, None, None, Some("en-GB")),
            "en_GB"
        );
    }

    #[test]
    fn posix_percent_x_is_24_hour_and_en_us_is_not() {
        let dt = chrono::Local
            .with_ymd_and_hms(2023, 10, 15, 17, 18, 32)
            .unwrap();
        assert_eq!(
            dt.format_localized("%Y-%m-%d %X", Locale::POSIX)
                .to_string(),
            "2023-10-15 17:18:32"
        );
        assert_eq!(
            dt.format_localized("%Y-%m-%d %X", Locale::en_US)
                .to_string(),
            "2023-10-15 05:18:32 PM"
        );
    }
}
