// 所有权错误示例 - E0382, E0507等
pub fn demonstrate() {
    println!("=== 所有权错误演示 ===");
    
    let original = String::from("重要数据");
    
    // 错误：移动后使用
    let moved = original; // 所有权移动
    println!("原始值: {}", original); // 错误：使用已移动的值
    
    // 另一个所有权错误
    let data = vec![1, 2, 3];
    take_ownership(data);
    println!("数据: {:?}", data); // 错误：数据所有权已被取走
}

fn take_ownership(vec: Vec<i32>) {
    println!("获取了所有权: {:?}", vec);
}

// 尝试返回引用到局部变量
fn return_local_reference() -> &String {
    let local_string = String::from("局部变量");
    &local_string // 错误：返回局部变量的引用
}

// 双重释放尝试
fn double_free_problem() {
    let s1 = String::from("hello");
    let s2 = s1; // 移动，不是克隆
    
    // 错误：尝试再次使用 s1
    println!("s1: {}, s2: {}", s1, s2);
}