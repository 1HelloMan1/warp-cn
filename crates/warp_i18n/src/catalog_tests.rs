use crate::{all_keys, normalize_locale, set_locale_for_tests, t, t_or, tr, Locale};

#[test]
fn zh_cn_catalog_loads() {
    set_locale_for_tests(Locale::ZhCn);

    assert_eq!(t("settings.title"), "设置");
}

#[test]
fn english_fallback_is_used_for_missing_zh_cn_key() {
    set_locale_for_tests(Locale::ZhCn);

    assert_eq!(t("test.english_only"), "English only");
}

#[test]
fn missing_key_does_not_panic() {
    set_locale_for_tests(Locale::ZhCn);

    assert_eq!(t("missing.key"), "missing.key");
    assert_eq!(t_or("missing.key", "Original"), "Original");
}

#[test]
fn normalizes_zh_cn_utf8() {
    assert_eq!(normalize_locale("zh_CN.UTF-8"), Some(Locale::ZhCn));
}

#[test]
fn normalizes_zh_hans_cn() {
    assert_eq!(normalize_locale("zh-Hans-CN"), Some(Locale::ZhCn));
}

#[test]
fn normalizes_english_variants() {
    assert_eq!(normalize_locale("en"), Some(Locale::EnUs));
    assert_eq!(normalize_locale("en_US.UTF-8"), Some(Locale::EnUs));
}

#[test]
fn unsupported_locale_normalizes_to_english() {
    assert_eq!(normalize_locale("fr-FR"), Some(Locale::EnUs));
}

#[test]
fn interpolates_variables() {
    set_locale_for_tests(Locale::ZhCn);

    assert_eq!(
        tr!("test.delete_file", file = "Cargo.toml"),
        "删除 Cargo.toml"
    );
}

#[test]
fn zh_cn_catalog_has_all_english_keys_except_documented_fallbacks() {
    let en_us_keys = all_keys(Locale::EnUs);
    let zh_cn_keys = all_keys(Locale::ZhCn);
    let allowed_missing = ["test.english_only"];

    let missing_keys: Vec<_> = en_us_keys
        .difference(&zh_cn_keys)
        .filter(|key| !allowed_missing.contains(&key.as_str()))
        .cloned()
        .collect();

    assert!(
        missing_keys.is_empty(),
        "zh-CN catalog is missing keys: {missing_keys:?}"
    );
}
