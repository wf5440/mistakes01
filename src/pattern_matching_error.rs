// 模式匹配错误示例 - E0004, E0026等
pub fn demonstrate() {
    println!("=== 模式匹配错误演示 ===");
    
    let value: Option<Result<i32, String>> = Some(Err("error".to_string()));
    
    // 错误：非穷尽模式匹配
    match value {
        Some(Ok(val)) => println!("成功: {}", val),
        Some(Err(_)) => println!("错误"),
        // 缺少 None 的情况
    }
    
    // 另一个模式匹配错误
    let tuple = (1, 2, 3);
    match tuple {
        (x, y) => println!("x: {}, y: {}", x, y), // 错误：模式不匹配
        _ => println!("其他"),
    }
}

// if let 模式错误
fn if_let_pattern_error() {
    let option: Option<String> = Some("hello".to_string());
    
    // 错误：模式类型不匹配
    if let Some(value) = option {
        println!("值: {}", value);
    } else if let 42 = option { // 错误：Option<String> 不能与 i32 匹配
        println!("这是数字");
    }
}

// @ 绑定模式错误
fn at_pattern_error() {
    let result: Result<i32, String> = Ok(42);
    
    match result {
        Ok(value @ 0..=10) => println!("小值: {}", value),
        Ok(value @ 11..=100) => println!("中值: {}", value),
        Ok(value) => println!("大值: {}", value),
        // 错误：缺少 Err 情况
    }
}

// 守卫条件中的移动问题
fn guard_move_error() {
    let value = Some(String::from("hello"));
    
    match value {
        Some(s) if s.len() > 3 => {
            println!("长字符串: {}", s);
        },
        Some(s) => {
            println!("短字符串: {}", s);
        },
        None => {}
    }
    
    // 错误：value 在 match 中被移动了
    println!("原始值: {:?}", value);
}