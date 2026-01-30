use std::pin::Pin;

trait MyAsyncTrait {
    fn my_async_method(&self) -> Pin<Box<dyn Future<Output = String> + Send>>;
}

struct MyStruct {}

impl MyAsyncTrait for MyStruct {
    fn my_async_method(&self) -> Pin<Box<dyn Future<Output = String> + Send>> {
        Box::pin(async move { "Hello from async method!".to_string() })
    }
}

struct MySuperStruct {
    inner: Box<dyn MyAsyncTrait>,
}

#[async_trait::async_trait]
trait AnotherTrait {
    async fn another_async_method(&self) -> i32;
}

struct AnotherStruct {}

#[async_trait::async_trait]
impl AnotherTrait for AnotherStruct {
    async fn another_async_method(&self) -> i32 {
        32
    }
}

pub struct MyFutureStruct {
    inner: Box<dyn AnotherTrait>,
}

#[tokio::main]
async fn main() {
    let my_async_struct = Box::new(MyStruct {});

    let my_super_struct = MySuperStruct {
        inner: my_async_struct,
    };

    let result = my_super_struct.inner.my_async_method().await;
    println!("{}", result);

    let another_struct = AnotherStruct {};
    let my_future_struct = MyFutureStruct {
        inner: Box::new(another_struct),
    };

    let another_result = my_future_struct.inner.another_async_method().await;
    println!("{}", another_result);
}
