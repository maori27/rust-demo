fn main() {
    println!("🎬 Rust Into Trait 示例 - 满屏包装器\n");
    
    // 示例1: 字符串转满屏
    let text = "Hello, Fullscreen!";
    let fullscreen = text.into_fullscreen();
    println!("标题: {}", fullscreen.title);
    println!("显示: {}", fullscreen.display());
    println!("是否满屏: {}\n", fullscreen.is_fullscreen());
    
    // 示例2: 中文
    let greeting = "你好,Rust!";
    let fullscreen = greeting.to_string().into_fullscreen();
    println!("\n中文示例:");
    println!("标题: {}", fullscreen.title);
    println!("显示: {}", fullscreen.display());
}