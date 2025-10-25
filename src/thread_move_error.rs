// 线程移动错误示例 - E0373, E0382等
pub fn demonstrate() {
    println!("=== 线程移动错误演示 ===");
    
    let data = vec![1, 2, 3, 4, 5];
    let mut handles = vec![];
    
    // 错误：多次移动同一个值到不同线程
    for i in 0..3 {
        let handle = std::thread::spawn(|| {
            println!("处理数据: {}", data[i]); // 错误：data 被多次移动
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
}

// 另一个线程移动问题
fn thread_borrow_problem() {
    let mut counter = 0;
    
    // 错误：尝试在闭包中可变借用
    let handle = std::thread::spawn(|| {
        counter += 1; // 错误：counter 没有实现 Send
    });
    
    handle.join().unwrap();
    println!("Counter: {}", counter);
}

// Rc 在线程中的问题
use std::rc::Rc;

fn rc_thread_error() {
    let data = Rc::new(vec![1, 2, 3]);
    
    // 错误：Rc 不是线程安全的
    let handle = std::thread::spawn(move || {
        println!("数据: {:?}", data);
    });
    
    handle.join().unwrap();
}