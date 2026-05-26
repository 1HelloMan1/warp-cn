#[macro_export]
macro_rules! tr {
    ($key:literal) => {
        $crate::t($key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        $crate::t_with_args(
            $key,
            &[$((
                stringify!($name),
                ::std::convert::AsRef::<str>::as_ref(&$value),
            )),+],
        )
    }};
}

#[macro_export]
macro_rules! tr_or {
    ($key:expr, $default:expr) => {
        $crate::t_or($key, $default)
    };
}
