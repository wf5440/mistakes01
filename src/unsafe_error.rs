// 不安全代码错误示例 - E0133, E0614等
pub fn demonstrate() {
    println!("=== 不安全代码错误演示 ===");
    
    let mut value = 42;
    
    // 错误：不安全代码没有在 unsafe 块中
    let raw_ptr = &mut value as *mut i32;
    *raw_ptr = 100; // 错误：需要 unsafe 块
    
    println!("值: {}", value);
}

// 不安全的函数实现
unsafe fn dangerous_operation(ptr: *mut i32) -> i32 {
    // 错误：没有检查空指针
    *ptr = *ptr + 1;
    *ptr
}

// 不安全的trait实现
unsafe trait UnsafeTrait {
    fn dangerous_method(&self);
}

struct SafeData {
    value: i32,
}

// 错误：错误地标记为unsafe实现
unsafe impl UnsafeTrait for SafeData {
    fn dangerous_method(&self) {
        println!("值: {}", self.value);
    }
}

// 内存安全问题
fn memory_unsafe() {
    let pointer: *const i32;
    {
        let local_value = 42;
        pointer = &local_value as *const i32;
    } // local_value 被丢弃
    
    // 错误：使用悬垂指针
    unsafe {
        println!("悬垂指针值: {}", *pointer);
    }
}