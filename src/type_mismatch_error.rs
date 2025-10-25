// 类型不匹配错误示例 - E0308, E0277等
pub fn demonstrate() {
    println!("=== 类型不匹配错误演示 ===");
    
    // 错误：期望i32，找到&i32
    let number = 42;
    let reference = &number;
    process_number(reference); // 类型不匹配
    
    // 错误：Option<T> 和 T 不匹配
    let some_value: Option<i32> = Some(42);
    let result = some_value + 10; // Option<i32> 不能直接和 i32 相加
    
    // 错误：trait bound 不满足
    let string_val = String::from("hello");
    print_debug(42); // i32 没有实现 Debug？实际上有，但假设没有
}

fn process_number(n: i32) {
    println!("处理数字: {}", n);
}

fn print_debug<T: std::fmt::Display>(value: T) {
    println!("值: {}", value);
}

// 泛型类型约束错误
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    // 错误：T 没有默认的约束
    fn new() -> Self {
        Container {
            value: T::default(), // 需要 T: Default
        }
    }
}

// 匹配表达式类型不匹配
fn match_type_error() -> i32 {
    let option: Option<i32> = Some(42);
    match option {
        Some(value) => value,
        None => "error", // 错误：期望 i32，找到 &str
    }
}