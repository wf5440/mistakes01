// 异步错误示例 - E0728, E0373等
use tokio;
#[tokio::main]
pub async fn demonstrate() {
    println!("=== 异步错误演示 ===");
    
    
    let result = async_function().await;
    
   
    match result {
        Ok(val) => println!("成功: {}", val),
        Err(e) => println!("错误: {}", e),
    }
}

async fn async_function() -> Result<u32, &'static str> {
    
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await; 
    Ok(42)
}

// 异步函数中的生命周期问题
async fn lifetime_in_async() -> &'static str {
    "hello"//字符串字面值是'static生命周期
}
async fn lifetime_in_async1() -> String {  // ✅
    let local_string = String::from("hello");
    local_string  // 转移所有权
}

// 异步闭包问题
fn async_closure_error() {
    let _value = 42;
    
    
    async fn closure(x: i32, value: i32) -> i32 {  // ✅
        x + value
    }
    // 正确的异步闭包应该使用 async move 或其他方式
}

// Pin 相关错误
use std::pin::Pin;
use std::marker::PhantomPinned;
struct SelfReferential {
    data: String,
    pointer: *const String,
    _pin: PhantomPinned,
}

impl SelfReferential {
    fn new(data: String) -> Pin<Box<Self>> {
        let mut boxed = Box::pin(Self {
            data,
            pointer: std::ptr::null(),
            _pin: PhantomPinned,
        });
        
        // 使用 as_mut 获取 Pin<&mut T>
        let self_ptr: *const String = &boxed.as_ref().data;
        // SAFETY: 我们有一个固定的 Box，更新指针是安全的
        unsafe {
            let mut_ref = Pin::as_mut(&mut boxed);
            Pin::get_unchecked_mut(mut_ref).pointer = self_ptr;
        }
        
        boxed
    }
}