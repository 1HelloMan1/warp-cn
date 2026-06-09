use std::env;
use std::fmt;
use std::sync::{OnceLock, RwLock};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Locale {
    EnUs,
    ZhCn,
}

impl Locale {
    pub fn as_str(self) -> &'static str {
        match self {
            Locale::EnUs => "en-US",
            Locale::ZhCn => "zh-CN",
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

static LOCALE_OVERRIDE_FOR_TESTS: OnceLock<RwLock<Option<Locale>>> = OnceLock::new();

fn locale_override_for_tests() -> &'static RwLock<Option<Locale>> {
    LOCALE_OVERRIDE_FOR_TESTS.get_or_init(|| RwLock::new(None))
}

pub(crate) fn current_locale() -> Locale {
    if let Some(locale) = *locale_override_for_tests()
        .read()
        .expect("locale test override lock poisoned")
    {
        return locale;
    }

    detect_locale_from_env()
}

pub fn set_locale_for_tests(locale: Locale) {
    *locale_override_for_tests()
        .write()
        .expect("locale test override lock poisoned") = Some(locale);
}

pub fn detect_locale_from_env() -> Locale {
    for key in ["WARP_LANG", "LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"] {
        if let Ok(value) = env::var(key) {
            if let Some(locale) = normalize_locale(&value) {
                return locale;
            }
        }
    }

    Locale::EnUs
}

pub fn normalize_locale(raw: &str) -> Option<Locale> {
    let candidate = raw
        .split(':')
        .find(|part| !part.trim().is_empty())
        .unwrap_or(raw)
        .trim();
    if candidate.is_empty() || candidate.eq_ignore_ascii_case("C") {
        return None;
    }

    let candidate = candidate
        .split('.')
        .next()
        .unwrap_or(candidate)
        .split('@')
        .next()
        .unwrap_or(candidate)
        .replace('_', "-")
        .to_ascii_lowercase();

    match candidate.as_str() {
        "zh" | "zh-cn" | "zh-hans" | "zh-hans-cn" | "zh-sg" | "zh-hans-sg" => Some(Locale::ZhCn),
        "en" | "en-us" => Some(Locale::EnUs),
        locale if locale.starts_with("zh-cn-") || locale.starts_with("zh-hans-cn-") => {
            Some(Locale::ZhCn)
        }
        locale if locale.starts_with("en-us-") => Some(Locale::EnUs),
        _ => Some(Locale::EnUs),
    }
}
