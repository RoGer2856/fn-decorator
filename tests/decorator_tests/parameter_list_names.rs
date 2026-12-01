use fn_decorator::use_decorator;

fn decorator(f: impl FnOnce(i64) -> i64, x: i64) -> i64 {
    f(x * 10)
}

#[use_decorator(decorator(), hide_parameters = [y])]
fn mut_param_hide(mut x: i64, y: i64) -> i64 {
    x += y;
    x
}

#[use_decorator(decorator(), exact_parameters = [x])]
fn mut_param_exact(mut x: i64, y: i64) -> i64 {
    x += y;
    x
}

#[use_decorator(decorator(), exact_parameters = [r#type])]
fn raw_ident_exact(r#type: i64, y: i64) -> i64 {
    r#type + y
}

#[use_decorator(decorator(), hide_parameters = [r#y])]
fn raw_ident_hide(x: i64, r#y: i64) -> i64 {
    x + r#y
}

#[use_decorator(decorator(), exact_parameters = [type])]
fn raw_ident_declared_listed_plain(r#type: i64, y: i64) -> i64 {
    r#type + y
}

#[test]
fn parameter_list_names() {
    assert_eq!(mut_param_hide(1, 2), 12);
    assert_eq!(mut_param_exact(1, 2), 12);
    assert_eq!(raw_ident_exact(1, 2), 12);
    assert_eq!(raw_ident_hide(1, 2), 12);
    assert_eq!(raw_ident_declared_listed_plain(1, 2), 12);
}
