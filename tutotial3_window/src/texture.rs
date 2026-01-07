use anyhow::*;  // 错误处理库（简化 Result<T, Error> 类型）
use image::GenericImageView;  // 图像处理库（提供通用图像接口）

#[allow(dead_code)]  // 忽略未使用警告
pub struct Texture {
    pub texture: wgpu::Texture,    // GPU 纹理对象
    pub view: wgpu::TextureView,   // 纹理视图（用于着色器绑定）
    pub sampler: wgpu::Sampler,    // 采样器（控制纹理如何读取）
}

impl Texture {
    pub fn from_bytes(
        device: &wgpu::Device,  // GPU 设备句柄
        queue: &wgpu::Queue,    // 命令队列（用于上传数据）
        bytes: &[u8],           // 图像字节数据（如 PNG 文件）
        label: &str,            // 调试标签
    ) -> Result<Self> {         // 返回 Result<Texture>
        let img = image::load_from_memory(bytes)?;  // 加载图像
        Self::from_image(device, queue, &img, Some(label))  // 调用 from_image
    }

    pub fn from_image(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        img: &image::DynamicImage,  // 动态图像类型（支持多种格式）
        label: Option<&str>,        // 可选标签
    ) -> Result<Self> {
        let rgba = img.to_rgba8();           // 转换为 RGBA8 格式（每个通道 8 位）
        let dimensions = img.dimensions();   // 获取图像尺寸 (width, height)

        let size = wgpu::Extent3d {//3d扩展
            width: dimensions.0,
            height: dimensions.1,
            depth_or_array_layers: 1,  // 1 表示 2D 纹理
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label,  // 调试标签
            size,   // 纹理尺寸
            // 无 Mipmap  1表示 不生成 Mipmap（仅原始分辨率）级别越高分辨率越低
            //启用 Mipmap（如 4），GPU 会自动生成低分辨率版本，用于远处物体的抗锯齿优化
            mip_level_count: 1,
            sample_count: 1,       // 无多重采样（MSAA）4 或更高，可以用于抗锯齿，但会增加内存占用
            dimension: wgpu::TextureDimension::D2,  // 2D 纹理 D3:3D 纹理 D2a:2D数组
            format: wgpu::TextureFormat::Rgba8UnormSrgb,  // sRGB 格式（支持颜色校正）
            //RENDER_ATTACHMENT：用作渲染目标（如帧缓冲区）。
            // COPY_SRC：允许从纹理复制数据（如截图）
            //TEXTURE_BINDING：允许纹理绑定到着色器（在片段着色器中采样）。
            // COPY_DST：允许通过 queue.write_texture 将数据复制到纹理（如上传图像数据）
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,  // 用途：绑定 + 写入数据
            view_formats: &[],     // 不指定额外视图格式
        });

        queue.write_texture(//告诉 wgpu 将像素数据复制到何处
            wgpu::TexelCopyTextureInfo {
                //也可单独操作 Depth 或 Stencil（用于深度/模板纹理）
                aspect: wgpu::TextureAspect::All,  // 所有颜色通道
                texture: &texture,                 // 目标纹理
                //指定写入的 Mipmap 层级 （0 是原始分辨率，1 是半分辨率，依此类推）
                mip_level: 0,                      // 基础层级
                //ZERO 表示从纹理左上角开始（2D 纹理的 (0, 0, 0)）
                origin: wgpu::Origin3d::ZERO,      // 写入的起始坐标 (x, y, z)
            },
            &rgba,  // 图像数据（RGBA 字节）
            wgpu::TexelCopyBufferLayout {//纹理上传布局
                offset: 0,  // 数据偏移量
                bytes_per_row: Some(4 * dimensions.0),  // 每行字节数（4 通道 × 宽度）
                rows_per_image: Some(dimensions.1),     // 总行数（高度）
            },
            size,  // 纹理尺寸
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());  // 默认视图
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            //参数指定了如果采样器得到的纹理坐标超出了纹理边界时该如何处理
            address_mode_u: wgpu::AddressMode::ClampToEdge,  // U 轴寻址模式（超出范围时边缘拉伸）x
            address_mode_v: wgpu::AddressMode::ClampToEdge,  // V 轴 y
            address_mode_w: wgpu::AddressMode::ClampToEdge,  // W 轴（3D 纹理用）z
            mag_filter: wgpu::FilterMode::Linear,   // 放大时线性过滤（平滑）
            min_filter: wgpu::FilterMode::Nearest,  // 缩小时最近邻过滤（锐利）
            mipmap_filter: wgpu::FilterMode::Nearest,  // Mipmap 过滤模式
            ..Default::default()  // 其余参数默认
        });

        Ok(Self {
            texture,
            view,
            sampler,
        })
    }
}