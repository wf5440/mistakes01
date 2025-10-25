mod lifetime_error;
mod ownership_error;
mod type_mismatch_error;
mod thread_move_error;
mod borrow_checker_error;
mod trait_bound_error;
mod unsafe_error;
mod closure_error;
mod pattern_matching_error;
mod async_error;
use std::io;
fn main () {
    
    println!("Rust 错误示例项目");
    println!("=================");
    println!("请选择要运行的错误示例:");
    println!("1. 生命周期错误");
    println!("2. 所有权错误");
    println!("3. 类型不匹配错误");
    println!("4. 线程移动错误");
    println!("5. 借用检查器错误");
    println!("6. Trait Bound错误");
    println!("7. 不安全代码错误");
    println!("8. 闭包错误");
    println!("9. 模式匹配错误");
    println!("10. 异步错误");   
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("读取输入失败");
    match choice.trim() {
        "1" => lifetime_error::demonstrate(),
        "2" => ownership_error::demonstrate(),
        "3" => type_mismatch_error::demonstrate(),
        "4" => thread_move_error::demonstrate(),
        "5" => borrow_checker_error::demonstrate(),
        "6" => trait_bound_error::demonstrate(),
        "7" => unsafe_error::demonstrate(),
        "8" => closure_error::demonstrate(),
        "9" => pattern_matching_error::demonstrate(),
        "10" => async_error::demonstrate(),
        _ => println!("无效选择"),
    }
}