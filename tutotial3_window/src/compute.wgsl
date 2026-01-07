// 输入缓冲区
//set_bind_group()中对应的参数 设置绑定组中对应的类型
//声明两个只读存储缓冲区，绑定到第 0 组的 0 和 1 槽位 后面以此类推
@group(0) @binding(0) var<storage, read> a: array<f32>;
@group(0) @binding(1) var<storage, read> b: array<f32>;

// 中间结果缓冲区
@group(0) @binding(2) var<storage, read_write> partial_sums: array<f32>;

// 最终结果缓冲区
@group(0) @binding(3) var<storage, read_write> result: f32;

// 共享内存 (工作组内共享) GPU 通过同时运行大量线程来实现并行处理的能力，
//而工作组（Workgroup）就是用于指定 GPU 如何组织这些线程
//工作组内共享的高速内存
var<workgroup> shared_data: array<f32, 256>;
//@workgroup_size(32, 16) // x = 32, y = 16, z = 1 声明工作组内存大小
//可以将工作组理解为一个三维网格，网格中的每个点就代表一个线程
//在图像处理中，网格通常是一个二维的线程矩阵（二维就是其中一个维度为 1 的特殊三维形式），
//代表整个图像，每个线程对应于正在处理的图像的一个像素
@compute @workgroup_size(256)
//工作组的入口函数
//WGSL 计算着色器有 5 个内建输入量（Buit-in Input Values）用于标识当前线程及工作组：
  //global_invocation_id：当前线程在计算着色器网格中的全局三维坐标;
  //local_invocation_id：当前线程在所处的工作组中的局部三维坐标;
  //local_invocation_index：当前线程在所处的工作组中的线性化索引;
  //以上三个为常用
  //workgroup_id：当前工作组在工作组网格中的三维坐标;
  //num_workgroups：当前调度（dispatch）的工作组维度量;
fn main(
    @builtin(global_invocation_id) global_id: vec3<u32>,
    @builtin(local_invocation_id) local_id: vec3<u32>,
    @builtin(workgroup_id) workgroup_id: vec3<u32>
) {
    // 1. 计算每个线程负责的元素
    let idx = global_id.x;

    // 2. 计算当前线程的部分乘积
    var partial = 0.0;
    if (idx < arrayLength(&a)) {
        partial = a[idx] * b[idx];
    }

    // 3. 将结果存入共享内存
    shared_data[local_id.x] = partial;

    // 4. 等待工作组内所有线程完成
    workgroupBarrier();

    // 5. 在共享内存中进行归约求和 (树形归约)
    var offset = 128u;
    while (offset > 0) {
        if (local_id.x < offset) {
            shared_data[local_id.x] += shared_data[local_id.x + offset];
        }
        offset = offset / 2;
        workgroupBarrier();
    }

    // 6. 第一个线程将工作组结果写入全局内存
    if (local_id.x == 0) {
        partial_sums[workgroup_id.x] = shared_data[0];

        // 7. 如果是第一个工作组，初始化最终结果
        if (workgroup_id.x == 0) {
            result = 0.0;
        }
    }

    // 8. 等待所有工作组完成部分和计算
    workgroupBarrier();

    // 9. 最终归约 (由第一个工作组完成)
    if (workgroup_id.x == 0) {
        // 再次使用共享内存进行归约
        shared_data[local_id.x] = 0.0;
        if (local_id.x < arrayLength(&partial_sums)) {
            shared_data[local_id.x] = partial_sums[local_id.x];
        }

        workgroupBarrier();

        offset = 128u;
        while (offset > 0) {
            if (local_id.x < offset) {
                shared_data[local_id.x] += shared_data[local_id.x + offset];
            }
            offset = offset / 2;
            workgroupBarrier();
        }

        // 10. 将最终结果写入输出缓冲区
        if (local_id.x == 0) {
            result = shared_data[0];
        }
    }
}