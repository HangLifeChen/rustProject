use parking_lot::Mutex;
use std::sync::Arc;
use wgpu::WasmNotSend;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};
use winit::event::{DeviceEvent, ElementState, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase};
use winit::keyboard::{KeyCode, PhysicalKey};

//定义Wgpu设备
struct WgpuApp {
    window: Arc<Window>,               // 窗口引用（线程安全）
    surface: wgpu::Surface<'static>,   // 渲染表面
    _adapter: wgpu::Adapter,           // GPU适配器
    device: wgpu::Device,              // 逻辑设备（用于创建资源）
    queue: wgpu::Queue,                // 命令队列（提交绘制指令）
    config: wgpu::SurfaceConfiguration,// 表面配置（像素格式等）
    size: PhysicalSize<u32>,           // 当前窗口尺寸
    size_changed: bool,                // 尺寸变化标志（延迟处理）
    clear_color: wgpu::Color,          // 窗口颜色
}

impl WgpuApp {
    async fn new(window: Arc<Window>) -> Self {
        //初始化窗口大小
        if cfg!(not(target_arch = "wasm32")) {
            // 计算一个默认显示高度
            let height = 600 * window.scale_factor() as u32;
            let width = (height as f32 * 1.6) as u32;
            let _ = window.request_inner_size(PhysicalSize::new(width, height));
        }
        //web端特殊处理
        //......

        //创建wgpu实例 GPU 实例（Instance）是使用 wgpu 时所需创建的第一个对象，
        // 其主要用途是创建适配器（Adapter）和展示平面（Surface）
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            // Backends::all 对应 Vulkan、Metal、DX12、WebGL 等所有后端图形驱动
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        //创建渲染平面
        let surface = instance.create_surface(window.clone()).unwrap();
        //构建适配器
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                //power_preference 枚举有两个可选项：LowPower 和 HighPerformance。
                // LowPower 对应偏向于高电池续航的适配器（如集成显卡上的 WebGPU 实现实例），
                // HighPerformance 对应高功耗高性能的适配器（如独立显卡上的 WebGPU 实现实例）。
                // 一旦不存在符合 HighPerformance 选项的适配器，wgpu 就会选择 LowPower。
                power_preference: wgpu::PowerPreference::default(),
                //compatible_surface 字段告诉 wgpu 找到与所传入的展示平面兼容的适配器
                compatible_surface: Some(&surface),
                //force_fallback_adapter 强制 wgpu 选择一个能在所有系统上工作的适配器
                // 这通常意味着渲染后端将使用一个软渲染系统，而非 GPU 这样的硬件
                // 需要注意的是：WebGPU 标准并没有要求所有系统上都必须实现 fallback adapter
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            //获取设备和队列
            .request_device(&wgpu::DeviceDescriptor {
                label: None,//标签
                //扩展功能 这里设置为空
                //可以使用 adapter.features() 或 device.features() 获取设备支持的扩展功能列表
                required_features: wgpu::Features::empty(),
                //显卡会限制可用的扩展功能，所以如果想使用某些功能，你可能需要限制支持的设备或提供变通函数
                //limits 字段描述了创建某些类型的资源的限制，
                //所以可以支持大多数设备
                required_limits: if cfg!(target_arch = "wasm32") {
                    wgpu::Limits::downlevel_webgl2_defaults()
                } else {
                    wgpu::Limits::default()
                },
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await
            .unwrap();
        //展示平面定义配置

        // 获取展示平面支持的呈现模式
        // let modes = surface.get_capabilities(&adapter).present_modes;
        // PresentMode::Fifo 模式无论如何都是被支持的，PresentMode::AutoVsync 和
        // PresentMode::AutoNoVsync 支持回退，因此也能工作在所有平台上
        // 返回与给定适配器一起使用时表面的功能
        // let caps = surface.get_capabilities(&adapter);
        // let config = wgpu::SurfaceConfiguration {
        //   描述了 SurfaceTexture 如何被使用 RENDER_ATTACHMENT 指定将被用来渲染到屏幕的纹理
        //     usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        //   定义SurfaceTexture 在 GPU 内存上如何被存储
        //     format: caps.formats[0],
        //   width 和 height 指定 SurfaceTexture 的宽度和高度
        //     width: size.width,
        //     height: size.height,
        //   决定了展示平面如何与显示设备同步
        //     present_mode: wgpu::PresentMode::Fifo,
        //     alpha_mode: caps.alpha_modes[0],
        //     view_formats: vec![],
        //     desired_maximum_frame_latency: 2,
        // };
        // surface.configure(&device, &config);
        let mut size = window.inner_size();
        size.width = size.width.max(1);
        size.height = size.height.max(1);
        let config = surface
            .get_default_config(&adapter, size.width, size.height)
            .unwrap();
        surface.configure(&device, &config);

        Self {
            window,
            surface,
            _adapter: adapter,
            device,
            queue,
            config,
            size,
            size_changed: false,
            clear_color: wgpu::Color::BLUE,
        }
    }

    /// 记录窗口大小已发生变化
    ///
    /// # NOTE:
    /// 当缩放浏览器窗口时, 窗口大小会以高于渲染帧率的频率发生变化，
    /// 如果窗口 size 发生变化就立即调整 surface 大小, 会导致缩放浏览器窗口大小时渲染画面闪烁。
    fn set_window_resized(&mut self, new_size: PhysicalSize<u32>) {
        if new_size == self.size {
            return;
        }
        self.size = new_size;
        self.size_changed = true;
    }

    /// 必要的时候调整 surface 大小
    fn resize_surface_if_needed(&mut self) {
        if self.size_changed {
            self.config.width = self.size.width;
            self.config.height = self.size.height;
            self.surface.configure(&self.device, &self.config);
            self.size_changed = false;
        }
    }

    fn keyboard_input(&mut self, event: &KeyEvent) -> bool {
        if event.physical_key == PhysicalKey::Code(KeyCode::Space) {
            self.clear_color = if event.state == ElementState::Released {
                wgpu::Color::BLACK
            } else {
                wgpu::Color::WHITE
            };
            return true;
        }
        false
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        if self.size.width == 0 || self.size.height == 0 {
            return Ok(());
        }
        self.resize_surface_if_needed();
        //get_current_texture 函数会等待 surface 提供一个新的 SurfaceTexture。我们将它存储在 output 变量中以便后续使用
        let output = self.surface.get_current_texture()?;
        //这一行创建了一个默认设置的纹理视图（TextureView），渲染代码需要利用纹理视图来与纹理交互
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        //大多数现代图形框架希望命令在被发送到 GPU 之前存储在一个命令缓冲区中 命令编码器创建了一个命令缓冲区，然后我们可以将其发送给 GPU
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });
            //encoder 来创建渲染通道（RenderPass）
        //encoder.begin_render_pass(...) 周围用 {} 开辟出来的块空间
        // begin_render_pass() 以可变方式借用了encoder（又称 &mut self），
        // 在释放这个可变借用之前，我们不能调用 encoder.finish()
        // 这个块空间告诉 rust，当代码离开这个范围时，丢弃其中的任何变量，从而释放 encoder 上的可变借用，并允许我们 finish() 它
        // 如果你不喜欢 {}，也可以使用 drop(render_pass) 来达到同样的效果
        //渲染通道描述符（RenderPassDescriptor）只有三个字段: label, color_attachments 和 depth_stencil_attachment
        // color_attachments 描述了要将颜色绘制到哪里 我们使用之前创建的纹理视图来确保渲染到屏幕上
        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    //用于通知 wgpu 将颜色保存到什么纹理
                    view: &view,
                    //resolve_target 是接收多重采样解析输出的纹理
                    // 除非启用了多重采样, 否则不需要设置它，保留为 None 即可
                    resolve_target: None,
                    depth_slice: None,
                    //ops 字段需要一个 wpgu::Operations 对象
                    // 它告诉 wgpu 如何处理屏幕上的颜色（由 view 指定）
                    // load 字段告诉 wgpu 如何处理存储在前一帧的颜色
                    // 目前，我们正在用蓝色清屏
                    // store 字段告诉 wgpu 是否要将渲染的结果存储到纹理视图后面的纹理上
                    // 我们希望存储渲染结果，所以设置为 Store
                    ops: wgpu::Operations {
                        // load: wgpu::LoadOp::Clear(wgpu::Color {
                        //     r: 0.1,
                        //     g: 0.2,
                        //     b: 0.3,
                        //     a: 1.0,
                        // }),
                        load: wgpu::LoadOp::Clear(self.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
        }
        //告诉 wgpu 完成命令缓冲区，并将其提交给 gpu 的渲染队列
        self.queue.submit(Some(encoder.finish()));
        output.present();

        Ok(())
    }
}

#[derive(Default)]
pub struct WgpuAppHandler {
    app: Arc<Mutex<Option<WgpuApp>>>,
    /// 错失的窗口大小变化
    ///
    /// # NOTE：
    /// 在 web 端，app 的初始化是异步的，当收到 resized 事件时，初始化可能还没有完成从而错过窗口 resized 事件，
    /// 当 app 初始化完成后会调用 `set_window_resized` 方法来补上错失的窗口大小变化事件。
    #[allow(dead_code)]
    missed_resize: Arc<Mutex<Option<PhysicalSize<u32>>>>,
}

impl ApplicationHandler for WgpuAppHandler {
    /// 恢复事件
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // 如果 app 已经初始化完成，则直接返回
        if self.app.as_ref().lock().is_some() {
            return;
        }

        let window_attributes = Window::default_attributes().with_title("tutorial2-surface");

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
        cfg_if::cfg_if! {
            if #[cfg(target_arch = "wasm32")] {
                let app = self.app.clone();
                let missed_resize = self.missed_resize.clone();

                wasm_bindgen_futures::spawn_local(async move {
                    let window_cloned = window.clone();

                    let wgpu_app = WgpuApp::new(window).await;
                    let mut app = app.lock();
                    *app = Some(wgpu_app);

                    // 如果错失了窗口大小变化事件，则补上
                    if let Some(resize) = *missed_resize.lock() {
                        app.as_mut().unwrap().set_window_resized(resize);
                        window_cloned.request_redraw();
                    }

                });
            } else {
                let wgpu_app = pollster::block_on(WgpuApp::new(window));
                self.app.lock().replace(wgpu_app);
                // NOTE: 在非 web 端，不会错失窗口大小变化事件和请求重绘事件
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // 暂停事件
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let mut app = self.app.lock();
        if app.as_ref().is_none() {
            // 如果 app 还没有初始化完成，则记录错失的窗口事件
            if let WindowEvent::Resized(physical_size) = event
                && physical_size.width > 0
                && physical_size.height > 0
            {
                let mut missed_resize = self.missed_resize.lock();
                *missed_resize = Some(physical_size);
            }
            return;
        }

        let app = app.as_mut().unwrap();

        // 窗口事件
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                if physical_size.width == 0 || physical_size.height == 0 {
                    // 处理最小化窗口的事件
                    log::info!("Window minimized!");
                } else {
                    log::info!("Window resized: {:?}", physical_size);

                    app.set_window_resized(physical_size);
                }
            }
            WindowEvent::KeyboardInput { device_id,event, .. } => {
                // 键盘事件
                println!("keyboard_input:{:?}",event);
                app.keyboard_input(&event);
            }
            WindowEvent::RedrawRequested => {
                // surface 重绘事件
                app.window.pre_present_notify();

                match app.render() {
                    Ok(_) => {}
                    // 当展示平面的上下文丢失，就需重新配置
                    Err(wgpu::SurfaceError::Lost) => eprintln!("Surface is lost"),
                    // 所有其他错误（过期、超时等）应在下一帧解决
                    Err(e) => eprintln!("{e:?}"),
                }
                // 除非我们手动请求，RedrawRequested 将只会触发一次。
                app.window.request_redraw();
            }
            _ => (),
        }
    }
}
