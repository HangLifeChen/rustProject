// 引入必要的库
use std::time::Instant;
use wgpu::util::DeviceExt;

#[tokio::main]
async fn main() {
    // 1. 初始化 WGPU
    let instance = wgpu::Instance::default();
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await
        .expect("无法获取适配器");

    println!("使用的适配器: {}", adapter.get_info().name);

    // 2. 创建设备和队列
    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("计算设备"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance, // 优化性能
                trace: wgpu::Trace::Off, // 禁用跟踪
            },
        )
        .await
        .expect("无法创建设备");

    // 3. 定义向量大小 (2^20 个元素)
    let n = 1 << 20; // 1,048,576 个元素
    println!("计算大小: {} 个元素", n);

    // 4. 创建输入向量
    let start_data = Instant::now();
    let a: Vec<f32> = (0..n).map(|i| (i % 10) as f32).collect();
    let b: Vec<f32> = (0..n).map(|i| (i % 5) as f32).collect();
    println!("创建输入数据耗时: {:?}", start_data.elapsed());

    // 5. 创建存储缓冲区
    let buffer_size = (n * std::mem::size_of::<f32>()) as wgpu::BufferAddress;

    // 输入缓冲区 A
    let a_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("输入缓冲区 A"),
        contents: bytemuck::cast_slice(&a),
        usage: wgpu::BufferUsages::STORAGE,
    });

    // 输入缓冲区 B
    let b_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("输入缓冲区 B"),
        contents: bytemuck::cast_slice(&b),
        usage: wgpu::BufferUsages::STORAGE,
    });

    // 输出缓冲区 (存储点积结果)
    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("输出缓冲区"),
        size: std::mem::size_of::<f32>() as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    // 6. 创建中间结果缓冲区 (用于归约计算)
    let workgroup_size = 256; // 每个工作组的大小
    let workgroup_count = (n + workgroup_size - 1) / workgroup_size; // 向上取整
    let intermediate_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("中间结果缓冲区"),
        size: (workgroup_count * std::mem::size_of::<f32>()) as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    // 7. 加载计算着色器
    let compute_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("计算着色器"),
        source: wgpu::ShaderSource::Wgsl(include_str!("compute.wgsl").into()),
    });

    // 8. 创建绑定组布局
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("绑定组布局"),
        entries: &[
            // 输入缓冲区 A (只读)
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // 输入缓冲区 B (只读)
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // 中间结果缓冲区 (读写)
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // 最终输出缓冲区 (读写)
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    // 9. 创建计算管线布局
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("管线布局"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });

    // 10. 创建计算管线
    let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("计算管线"),
        layout: Some(&pipeline_layout),
        module: &compute_shader,
        entry_point: Option::from("main"),
        compilation_options:Default::default(),
        cache: None,
    });

    // 11. 创建绑定组
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("绑定组"),
        layout: &bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: a_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: b_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: intermediate_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: output_buffer.as_entire_binding(),
            },
        ],
    });

    // 12. 创建命令编码器
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("计算命令编码器"),
    });

    // 13. 开始计算通道
    let start_compute = Instant::now();
    {
        let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("点积计算通道"),
            timestamp_writes: None,
        });

        // 设置计算管线
        compute_pass.set_pipeline(&compute_pipeline);

        // 设置绑定组
        compute_pass.set_bind_group(0, &bind_group, &[]);

        // 调度第一阶段：计算部分和 工作组数量
        compute_pass.dispatch_workgroups(workgroup_count as u32, 1, 1);
    }

    // 14. 复制结果到可读缓冲区
    let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("回读缓冲区"),
        size: std::mem::size_of::<f32>() as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    encoder.copy_buffer_to_buffer(
        &output_buffer,
        0,
        &readback_buffer,
        0,
        std::mem::size_of::<f32>() as wgpu::BufferAddress,
    );

    // 15. 提交命令
    queue.submit(Some(encoder.finish()));

    // 16. 记录GPU计算时间
    let compute_duration = start_compute.elapsed();
    println!("GPU计算耗时: {:?}", compute_duration);

    // 17. 读取结果
    let buffer_slice = readback_buffer.slice(..);

    let (sender, receiver) = futures::channel::oneshot::channel();
    //将结果映射缓冲区到 CPU
    buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
        sender.send(result).unwrap();
    });
    //在 WebGPU 中，device.poll(wgpu::wgt::PollType::Wait) 是一个关键的系统级操作，
    // 用于控制 GPU 与 CPU 之间的任务协调
    //将 CPU 提交的 GPU 命令（如计算、渲染指令）推送到 GPU 执行 当前线程会暂停，直到所有已提交的 GPU 任务完成执行
    device.poll(wgpu::wgt::PollType::Wait).expect("TODO: panic message");

    // 等待映射完成
    receiver.await.unwrap().unwrap();

    let start_read = Instant::now();
    let data: f32 = {
        // 现在可以安全读取数据
        let mapped_range = buffer_slice.get_mapped_range();
        bytemuck::from_bytes::<f32>(&mapped_range[..std::mem::size_of::<f32>()]).clone()
    };
    let read_duration = start_read.elapsed();

    println!("结果读取耗时: {:?}", read_duration);
    println!("点积结果: {:.4}", data);

    // 18. 比较CPU计算结果
    let start_cpu = Instant::now();
    let mut cpu_dot = 0.0;
    for i in 0..n {
        cpu_dot += a[i] * b[i];
    }
    let cpu_duration = start_cpu.elapsed();

    println!("CPU计算耗时: {:?}", cpu_duration);
    println!("CPU点积结果: {:.4}", cpu_dot);
    println!("结果差异: {:.6}", (data - cpu_dot).abs());
    println!("GPU加速比: {:.1}x", cpu_duration.as_secs_f64() / compute_duration.as_secs_f64());
}