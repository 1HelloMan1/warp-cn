use std::collections::{BTreeSet, HashMap};

use once_cell::sync::Lazy;

use crate::locale::{current_locale, Locale};

const EN_US_YAML: &str = include_str!("../locales/en-US.yml");
const ZH_CN_YAML: &str = include_str!("../locales/zh-CN.yml");

static EN_US: Lazy<HashMap<String, String>> = Lazy::new(|| parse_catalog(Locale::EnUs, EN_US_YAML));
static ZH_CN: Lazy<HashMap<String, String>> = Lazy::new(|| parse_catalog(Locale::ZhCn, ZH_CN_YAML));

fn parse_catalog(locale: Locale, yaml: &str) -> HashMap<String, String> {
    serde_yaml::from_str(yaml)
        .unwrap_or_else(|error| panic!("failed to parse {} i18n catalog: {error}", locale))
}

fn catalog_for(locale: Locale) -> &'static HashMap<String, String> {
    match locale {
        Locale::EnUs => &EN_US,
        Locale::ZhCn => &ZH_CN,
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
        .or_else(|| EN_US.get(key))
        .map(String::as_str)
}

fn interpolate(template: &str, args: &[(&str, &str)]) -> String {
    let mut translated = template.to_string();
    for (key, value) in args {
        translated = translated.replace(&format!("{{{key}}}"), value);
    }
    translated
}
