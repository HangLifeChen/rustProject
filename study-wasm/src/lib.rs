use wasm_bindgen::prelude::*;
use web_sys::console;

// 入口函数（Wasm 初始化时自动调用）
#[wasm_bindgen(start)]
pub fn run() {
    bare_bones();    // 方式1：手动绑定 console.log
    using_a_macro(); // 方式2：通过宏模拟 println!
    using_web_sys(); // 方式3：使用 web_sys 库
}

// =============== 方式1：手动绑定 console.log ===============
#[wasm_bindgen]
extern "C" {
    // 绑定 console.log(str)
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);

    // 绑定 console.log(u32)（通过 js_name 确保调用 log）
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_u32(a: u32);

    // 绑定 console.log(str, str)
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_many(a: &str, b: &str);
}

fn bare_bones() {
    log("===== 手动绑定 console.log =====");
    log("Hello from Rust!");
    log_u32(42);
    log_many("Multiple", "arguments");
}

// =============== 方式2：通过宏模拟 println! ===============
macro_rules! console_log {
    // 使用 format_args! 格式化，最终调用手动绑定的 log 函数
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

fn using_a_macro() {
    console_log!("\n===== 使用宏 console_log! =====");
    console_log!("Hello {}!", "world");
    console_log!("1 + 3 = {}", 1 + 3);
    console_log!("Format: {:?}", (1, "two", 3.0));
}

// =============== 方式3：使用 web_sys 库 ===============
fn using_web_sys() {


    log("\n===== 使用 web_sys::console =====");

    // 单参数日志
    console::log_1(&"Hello web-sys!".into());

    // 多参数日志
    let num = 42;
    let text = "Answer";
    console::log_2(&text.into(), &num.into());

    // 直接传递 JsValue
    let js_value = JsValue::from("Dynamic value");
    console::log_1(&js_value);
}