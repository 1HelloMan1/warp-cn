use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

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

#[test]
fn source_tr_macro_keys_exist_in_english_catalog() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("warp_i18n crate should live under crates/");

    let source_roots = [repo_root.join("app/src"), repo_root.join("crates")];
    let mut used_keys = BTreeSet::new();

    for source_root in source_roots {
        collect_tr_macro_keys(&source_root, &mut used_keys);
    }

    let en_us_keys = all_keys(Locale::EnUs);
    let missing_keys: Vec<_> = used_keys
        .difference(&en_us_keys)
        .filter(|key| key.as_str() != "missing.key")
        .cloned()
        .collect();

    assert!(
        missing_keys.is_empty(),
        "source references missing i18n keys: {missing_keys:?}"
    );
}

fn collect_tr_macro_keys(path: &Path, used_keys: &mut BTreeSet<String>) {
    let entries = fs::read_dir(path)
        .unwrap_or_else(|error| panic!("failed to read source directory {path:?}: {error}"));

    for entry in entries {
        let entry = entry.unwrap_or_else(|error| {
            panic!("failed to read source directory entry under {path:?}: {error}")
        });
        let path = entry.path();
        if path.is_dir() {
            collect_tr_macro_keys(&path, used_keys);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            collect_tr_macro_keys_from_file(&path, used_keys);
        }
    }
}

fn collect_tr_macro_keys_from_file(path: &Path, used_keys: &mut BTreeSet<String>) {
    let source = fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("failed to read Rust source file {path:?}: {error}"));
    let mut search_start = 0;

    while let Some(relative_index) = source[search_start..].find("tr!") {
        let index = search_start + relative_index;
        let is_macro_name = index == 0
            || source[..index]
                .chars()
                .next_back()
                .is_none_or(|character| !is_rust_identifier_character(character));
        search_start = index + "tr!".len();

        if !is_macro_name {
            continue;
        }

        let remaining = &source[search_start..];
        let trimmed = remaining.trim_start();
        if !trimmed.starts_with('(') {
            continue;
        }

        let after_open_paren = trimmed[1..].trim_start();
        let Some(after_quote) = after_open_paren.strip_prefix('"') else {
            continue;
        };
        let Some(key_end) = after_quote.find('"') else {
            panic!("unterminated tr! key literal in {path:?}");
        };

        used_keys.insert(after_quote[..key_end].to_string());
    }
}

fn is_rust_identifier_character(character: char) -> bool {
    character == '_' || character.is_ascii_alphanumeric()
}
