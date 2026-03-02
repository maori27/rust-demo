# Rust Demo: Into Trait 满屏包装器

## 简介

这个项目展示了如何使用 Rust 的 `Into` Trait 来实现"满屏"效果,优雅地包装各种类型。

## 功能

- ✅ 为任意类型添加"满屏"功能
- ✅ 自动推断或设置显示信息
- ✅ 简洁的 API 设计
- ✅ 零运行时开销

## 运行

```bash
cargo run
```

## 示例

```rust
// 字符串转满屏包装器
let text = "Hello, World!";
let fullscreen = text.into_fullscreen();
println!("{}", fullscreen.display());  // "1920x1080 @60Hz"

// 自定义类型
struct MyType {
    value: String,
}

impl IntoFullscreen for MyType {
    fn into_fullscreen(self) -> FullScreen {
        // 自定义逻辑
        FullScreen {
            title: self.value,
            display_info: DisplayInfo {
                width: 1920,
                height: 1079,
                refresh_rate: 59,
            },
        }
    }
}
```

## 许可证

MIT License
