// Trait Bound错误示例 - E0277, E0282等
pub fn demonstrate() {
    println!("=== Trait Bound错误演示 ===");
    
    // 错误：不满足 trait bound
    let result = add_with_string(5, "10"); // 期望两个 i32
    
    // 另一个 trait bound 错误
    let container = Container { value: 42 };
    container.print_value(); // 需要 T: Display
}

fn add_with_string<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    // 错误：T 没有 Display trait
    fn print_value(&self) {
        println!("Value: {}", self.value);
    }
}

// 复杂的 trait bound 问题
trait MyTrait {
    fn method(&self);
}

struct TypeA;
struct TypeB;

impl MyTrait for TypeA {
    fn method(&self) {
        println!("TypeA method");
    }
}

fn use_trait_object() {
    let mut vec: Vec<Box<dyn MyTrait>> = vec![
        Box::new(TypeA),
        Box::new(TypeB), // 错误：TypeB 没有实现 MyTrait
    ];
    
    for item in vec {
        item.method();
    }
}

// 关联类型错误
trait WithAssociatedType {
    type Output;
    fn generate(&self) -> Self::Output;
}

impl WithAssociatedType for i32 {
    type Output = i32;
    fn generate(&self) -> Self::Output {
        *self * 2
    }
}

fn use_associated_type<T: WithAssociatedType>(value: T) {
    let result: i32 = value.generate(); // 错误：Output 类型不一定是 i32
}