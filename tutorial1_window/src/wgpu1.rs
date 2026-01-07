use std::sync::Arc;
use parking_lot::Mutex;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

/// WGPU 应用主体结构
struct WgpuApp {
    /// 使用 Arc 保持窗口引用，避免窗口被提前释放
    #[allow(unused)] // 暂时未使用但需要保留
    window: Arc<Window>,
}

impl WgpuApp {
    /// 异步创建 WGPU 应用
    async fn new(window: Arc<Window>) -> Self {
        // 这里应该包含 WGPU 初始化逻辑：
        // 1. 创建实例(Instance)
        // 2. 获取适配器(Adapter)
        // 3. 创建设备(Device)和队列(Queue)
        // 4. 配置交换链(SwapChain)等

        Self { window } // 返回初始化后的应用
    }
}

/// 应用事件处理器（实现 ApplicationHandler trait）
#[derive(Default)] // 提供默认初始化
pub struct WgpuAppHandler {
    /// 使用 Arc<Mutex<>> 包装应用，实现线程安全共享
    /// Option 表示应用可能未初始化
    app: Arc<Mutex<Option<WgpuApp>>>,
}

impl ApplicationHandler for WgpuAppHandler {
    /// 应用恢复事件（通常是应用启动或从后台返回）
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // 检查应用是否已初始化
        if self.app.as_ref().lock().is_some() {
            return;
        }

        // 创建窗口属性配置
        let window_attributes = Window::default_attributes()
            .with_title("tutorial1-window"); // 设置窗口标题

        // 创建窗口并用 Arc 包装
        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        // 同步阻塞方式初始化 WGPU 应用
        let wgpu_app = pollster::block_on(WgpuApp::new(window));

        // 存储初始化后的应用
        self.app.lock().replace(wgpu_app);
    }

    /// 应用暂停事件（通常是应用进入后台）
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // 可在此释放部分资源
    }

    /// 窗口事件处理
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId, // 事件来源窗口ID
        event: WindowEvent,    // 具体窗口事件
    ) {
        match event {
            WindowEvent::CloseRequested => {
                // 窗口关闭请求
                event_loop.exit(); // 退出事件循环
            }
            WindowEvent::Resized(_size) => {
                println!("Resizing to {:?}", _size);
                // 窗口大小改变
                // 应在此处理交换链(SwapChain)重建
            }
            WindowEvent::KeyboardInput { .. } => {
                // 键盘输入事件
                // 可添加按键处理逻辑
            }
            WindowEvent::RedrawRequested => {
                // 重绘请求事件
                // 应在此调用渲染逻辑
            }
            _ => (), // 忽略其他事件
        }
    }
}