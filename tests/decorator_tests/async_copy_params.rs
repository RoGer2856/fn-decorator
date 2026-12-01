use std::future::Future;

use fn_decorator::{use_decorator, use_impl_decorator};

async fn decorator<F: Future<Output = i64>>(f: impl FnOnce(i64) -> F, x: i64) -> i64 {
    f(x * 10).await
}

#[use_decorator(decorator(), exact_parameters = [x])]
async fn exact_copy_param(x: i64, y: i64) -> i64 {
    x + y
}

#[use_decorator(decorator(), hide_parameters = [y])]
async fn hide_copy_param(x: i64, y: i64) -> i64 {
    x + y
}

struct MyStruct {
    z: i64,
}

async fn impl_decorator<'a, F: Future<Output = i64>>(
    f: impl FnOnce(&'a MyStruct, i64) -> F,
    receiver: &'a MyStruct,
    x: i64,
) -> i64 {
    f(receiver, x * 10).await
}

impl MyStruct {
    #[use_impl_decorator(impl_decorator(), hide_parameters = [y])]
    async fn add(&self, x: i64, y: i64) -> i64 {
        x + y + self.z
    }
}

#[tokio::test]
async fn async_copy_params() {
    assert_eq!(exact_copy_param(1, 2).await, 12);
    assert_eq!(hide_copy_param(1, 2).await, 12);
    assert_eq!(MyStruct { z: 100 }.add(1, 2).await, 112);
}
