use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use crate::locale::{current_locale, Locale};

const EN_US_YAML: &str = include_str!("../locales/en-US.yml");
const ZH_CN_YAML: &str = include_str!("../locales/zh-CN.yml");

static EN_US: OnceLock<HashMap<String, String>> = OnceLock::new();
static ZH_CN: OnceLock<HashMap<String, String>> = OnceLock::new();

fn parse_catalog(locale: Locale, yaml: &str) -> HashMap<String, String> {
    let mut catalog = HashMap::new();

    for (index, line) in yaml.lines().enumerate() {
        let line_number = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (key, value) = line.split_once(':').unwrap_or_else(|| {
            panic!("failed to parse {locale} i18n catalog line {line_number}: missing ':'")
        });
        let key = key.trim();
        let value = value.trim();

        if key.is_empty() {
            panic!("failed to parse {locale} i18n catalog line {line_number}: empty key");
        }

        let value = parse_quoted_value(locale, line_number, value);
        if catalog.insert(key.to_string(), value).is_some() {
            panic!("failed to parse {locale} i18n catalog line {line_number}: duplicate key {key}");
        }
    }

    catalog
}

fn parse_quoted_value(locale: Locale, line_number: usize, value: &str) -> String {
    let value = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or_else(|| {
            panic!(
                "failed to parse {locale} i18n catalog line {line_number}: values must be double-quoted"
            )
        });

    let mut parsed = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(character) = chars.next() {
        if character != '\\' {
            parsed.push(character);
            continue;
        }

        match chars.next() {
            Some('"') => parsed.push('"'),
            Some('\\') => parsed.push('\\'),
            Some('n') => parsed.push('\n'),
            Some('r') => parsed.push('\r'),
            Some('t') => parsed.push('\t'),
            Some(escaped) => {
                parsed.push('\\');
                parsed.push(escaped);
            }
            None => parsed.push('\\'),
        }
    }

    parsed
}

fn catalog_for(locale: Locale) -> &'static HashMap<String, String> {
    match locale {
        Locale::EnUs => EN_US.get_or_init(|| parse_catalog(Locale::EnUs, EN_US_YAML)),
        Locale::ZhCn => ZH_CN.get_or_init(|| parse_catalog(Locale::ZhCn, ZH_CN_YAML)),
    }
}

pub fn t(key: &str) -> String {
    t_with_args(key, &[])
}

pub fn t_or(key: &str, default: &str) -> String {
    translate(key)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| default.to_string())
}

pub fn t_with_args(key: &str, args: &[(&str, &str)]) -> String {
    let template = translate(key).unwrap_or(key);
    interpolate(template, args)
}

pub fn all_keys(locale: Locale) -> BTreeSet<String> {
    catalog_for(locale).keys().cloned().collect()
}

fn translate(key: &str) -> Option<&'static str> {
    catalog_for(current_locale())
        .get(key)
        .or_else(|| catalog_for(Locale::EnUs).get(key))
        .map(String::as_str)
}

fn interpolate(template: &str, args: &[(&str, &str)]) -> String {
    let mut translated = template.to_string();
    for (key, value) in args {
        translated = translated.replace(&format!("{{{key}}}"), value);
    }
    translated
}
