// 闭包错误示例 - E0525, E0597等
pub fn demonstrate() {
    
    
    let mut counter = 0;
    
    
    let closure = || {
        counter += 1;
        counter
    };
    
    let mut closures: Vec<Box<dyn FnMut() -> i32>> = vec![
        Box::new(closure), 
    ];
    
    for c in &mut closures {
        println!("结果: {}", c());
    }
}

// 方案2：创建不修改环境的闭包（使用 Fn）
pub fn demonstrate_fixed2() {
    let counter = 0;  // 不再需要 mut
    
    let closure = || {
        counter + 1  // 只是读取，不修改
    };
    
    let closures: Vec<Box<dyn Fn() -> i32>> = vec![
        Box::new(closure), // ✅ 现在是 Fn
    ];
    
    for c in closures {
        println!("结果: {}", c());
    }
}
// 方案3：使用内部可变性（高级技巧）
use std::cell::Cell;

pub fn demonstrate_fixed3() {
    let counter = Cell::new(0);  // Cell 提供内部可变性
    
    let closure = || {
        let current = counter.get();
        counter.set(current + 1);
        current + 1
    };
    
    let closures: Vec<Box<dyn Fn() -> i32>> = vec![
        Box::new(closure), // ✅ 外部看起来是 Fn
    ];
    
    for c in closures {
        println!("结果: {}", c());
    }
}


// 闭包生命周期问题
fn closure_lifetime_issue() {
    let local_string = String::from("hello");
    
    // 错误：闭包可能比捕获的变量活得更久
    let closure = move || {
        println!("{}", local_string);
    };
    
    let handle = std::thread::spawn(closure);// 可能比 local_string 活得更久
    handle.join().unwrap(); // ✅ 等待线程结束
}
// 方案2：使用 Arc 进行引用计数（多线程安全）
use std::sync::Arc;
use std::thread;

fn closure_lifetime_fixed2() {
    let local_string = Arc::new(String::from("hello"));
    
    let closure_string = Arc::clone(&local_string);
    let closure = move || {
        println!("{}", closure_string);
    };
    
    thread::spawn(closure).join().unwrap();
}

// 方案3：只使用 'static 数据
fn closure_lifetime_fixed3() {
    let closure = move || {
        println!("hello");  // 字符串字面量是 'static
    };
    
    std::thread::spawn(closure);
}
// 闭包类型推断问题
fn closure_type_inference() {
    let closure = |x: i32| x + 1; // ✅ 显式标注参数类型
    
    let result1 = closure(42);
    println!("结果1: {}", result1);
    // let result2 = closure(42.0); // 编译错误：类型不匹配
}
// 方案2：使用泛型函数而不是闭包
fn closure_type_inference_fixed2() {
    fn add_one<T>(x: T) -> T 
    where
        T: std::ops::Add<Output = T> + From<i32>,
    {
        x + 1.into()
    }
    
    let result1 = add_one(42);
    let result2 = add_one(42.0); // ✅ 现在可以处理不同类型
    println!("结果1: {}, 结果2: {}", result1, result2);
}
// 方案3：创建多个闭包
fn closure_type_inference_fixed3() {
    let closure_i32 = |x: i32| x + 1;
    let closure_f64 = |x: f64| x + 1.0;
    
    let result1 = closure_i32(42);
    let result2 = closure_f64(42.0); // ✅ 使用不同的闭包
    println!("结果1: {}, 结果2: {}", result1, result2);
}
// 方案4：使用 trait 对象（性能较差）
fn closure_type_inference_fixed4() {
    let closure: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + 1);
    
    let result1 = closure(42);
    // 明确类型，不会误用
    println!("结果1: {}", result1);
}
// 判断你的闭包是哪种类型：
fn check_closure_type<F: Fn()>(f: F) { f(); }
fn check_closure_mut<F: FnMut()>(mut f: F) { f(); }  
fn check_closure_once<F: FnOnce()>(f: F) { f(); }

fn main() {
    println!("=== 测试 Fn ===");
    let s1 = String::from("hello");
    let f1 = || println!("Fn: {}", s1);  // 只读取，不修改
    check_closure_type(f1);   // ✅
    // check_closure_type 可以多次调用
    let f1_again = || println!("Fn again: {}", s1);
    check_closure_type(f1_again); // ✅
    
    println!("=== 测试 FnMut ===");
    let mut s2 = String::from("hello");
    let mut f2 = || {
        s2.push_str(" world");  // 修改捕获的变量
        println!("FnMut: {}", s2);
    };
    check_closure_mut(&mut f2); // ✅ 需要可变引用
    check_closure_mut(&mut f2); // ✅ 可以再次调用
    
    println!("=== 测试 FnOnce ===");
    let s3 = String::from("hello");
    let f3 = move || {
        println!("FnOnce: {}", s3);
        drop(s3);  // 获取所有权并消耗
    };
    check_closure_once(f3);    // ✅
    // check_closure_once(f3); // ❌ 不能再次调用，f3 已经被消耗
}
fn main1() {
    // 场景1：Fn - 只读访问
    let name = "Alice".to_string();
    let greet = || println!("Hello, {}!", name);
    call_fn(greet);
    call_fn(greet);  // ✅ 可以多次调用
    println!("Name is still: {}", name);  // ✅ 仍然可以访问
    
    // 场景2：FnMut - 可变访问  
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        println!("Counter: {}", counter);
    };
    call_fn_mut(&mut increment);
    call_fn_mut(&mut increment);  // ✅ 可以多次调用
    println!("Final counter: {}", counter);  // ✅ 仍然可以访问
    
    // 场景3：FnOnce - 获取所有权
    let data = "secret".to_string();
    let consume = move || {
        println!("Consuming: {}", data);
        // data 在这里被消耗
    };
    call_fn_once(consume);
    // println!("{}", data);  // ❌ data 已经被移动，不能再访问
    // call_fn_once(consume); // ❌ consume 已经被调用，不能再使用
}

fn call_fn<F: Fn()>(f: F) {
    f();
}

fn call_fn_mut<F: FnMut()>(mut f: F) {
    f();
}

fn call_fn_once<F: FnOnce()>(f: F) {
    f();
}