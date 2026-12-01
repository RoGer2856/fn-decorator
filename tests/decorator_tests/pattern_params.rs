use fn_decorator::{use_decorator, use_impl_decorator};

fn decorator(f: fn(i64, i64) -> i64, x: i64, y: i64) -> i64 {
    f(x, y) * 10
}

fn tuple_decorator(f: fn((i64, i64), i64) -> i64, pair: (i64, i64), z: i64) -> i64 {
    f(pair, z) + 1
}

#[use_decorator(decorator())]
fn mut_param(mut x: i64, y: i64) -> i64 {
    x += y;
    x
}

#[allow(clippy::toplevel_ref_arg)]
#[use_decorator(decorator())]
fn ref_param(ref x: i64, _: i64) -> i64 {
    *x
}

#[use_decorator(tuple_decorator())]
fn tuple_param((a, b): (i64, i64), z: i64) -> i64 {
    a + b + z
}

struct MyStruct {
    x: i64,
}

fn impl_decorator(f: fn(&mut MyStruct, i64) -> i64, receiver: &mut MyStruct, y: i64) -> i64 {
    f(receiver, y) + 1
}

impl MyStruct {
    #[use_impl_decorator(impl_decorator())]
    fn add(&mut self, mut y: i64) -> i64 {
        y += self.x;
        self.x = y;
        y
    }
}

#[test]
fn pattern_params() {
    assert_eq!(mut_param(1, 2), 30);
    assert_eq!(ref_param(4, 5), 40);
    assert_eq!(tuple_param((1, 2), 3), 7);

    let mut obj = MyStruct { x: 1 };
    assert_eq!(obj.add(2), 4);
    assert_eq!(obj.x, 3);
}
