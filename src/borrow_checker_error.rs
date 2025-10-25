// 借用检查器错误示例 - E0502, E0499等
pub fn demonstrate() {
    println!("=== 借用检查器错误演示 ===");
    
    let mut data = vec!["hello".to_string(), "world".to_string()];
    
    
    {   let first = &data[0]; // 不可变借用
        println!("First: {}", first); 
    }// first 的作用域结束
    data.push("error".to_string()); // 可变借用 - 错误！
    
}

// 多个可变借用问题
fn multiple_mutable_borrows() {
    let mut x = 42;

    {   let ref1 = &mut x;
         *ref1 = 10;
    }  // ref1 的作用域结束
    
    {

        let ref2 = &mut x; 
        *ref2 = 20;
    }   // ref2 的作用域结束
    println!("x: {}", x);
}

// 借用和返回问题
fn borrow_return_issue() -> String {
    let local_string = String::from("hello");
    local_string//转移所有权
 }
// 方案2：使用静态生命周期（如果适用）
fn borrow_return_issue_fixed2() -> &'static str {
    "hello" // ✅ 字符串字面量有 'static 生命周期
}
// 方案3：让调用者提供存储（借用检查器会确保生命周期正确）
fn borrow_return_issue_fixed3<'a>(output: &'a mut String) -> &'a str {
    output.push_str("hello");
    output.as_str()
}



// 结构体字段借用问题
struct DataHolder {
    data: String,
    metadata: String,
}

impl DataHolder {
    fn get_data_and_modify(&mut self) -> &str {
        // 错误：在不可变方法中尝试修改
        self.metadata = "modified".to_string(); // 错误！
        &self.data
    }
    fn  get_data(&self) -> &str {
        &self.data
    }
    fn overlapping_borrows(&mut self) {
  
        {
            let borrowed_data = &self.data;

             // 仅读取操作
            println!("Data: {}", borrowed_data);

        }// 借用结束
        self.metadata = self.data.clone(); // 现在可以安全修改
    }
}