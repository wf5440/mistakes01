// 生命周期错误示例 - E0106, E0495等
pub fn demonstrate() {
    println!("=== 生命周期错误演示 ===");
    
    let string1 = String::from("hello");
    let result;
    {
        let string2 = String::from("world");
        // 错误：返回的引用生命周期不够长
        result = longest(string1.as_str(), string2.as_str());
    } // string2 在这里被丢弃
    println!("最长的字符串是: {}", result);
}

// 这个函数有生命周期问题
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 另一个生命周期错误示例
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    // 生命周期省略规则不适用的情况
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
    
    // 错误：返回的引用生命周期不匹配
    fn problematic_method(&self, other: &str) -> &str {
        other // 应该返回 self.part 但返回了 other
    }
}