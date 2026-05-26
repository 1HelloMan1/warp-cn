mod catalog;
mod locale;
mod macros;

pub use catalog::{all_keys, t, t_or, t_with_args};
pub use locale::{detect_locale_from_env, normalize_locale, set_locale_for_tests, Locale};

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
