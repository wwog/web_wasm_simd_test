use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use std::arch::wasm32::*;

// API 1: 就地转换（无额外分配）
#[wasm_bindgen]
pub fn bgra_to_rgba_simd_inplace(data: &mut [u8]) {
    bgra_to_rgba_simd_inner_inplace(data);
}

// API 2: 生成新的 RGBA 缓冲区并返回（返回一个新的 JavaScript Uint8Array 拷贝）
#[wasm_bindgen]
pub fn bgra_to_rgba_simd(input: &[u8]) -> Vec<u8> {
    let mut output = vec![0u8; input.len()];
    bgra_to_rgba_simd_inner(input, &mut output);
    output
}

// 内部实现函数，使用 SIMD 指令
fn bgra_to_rgba_simd_inner(input: &[u8], output: &mut [u8]) {
    assert_eq!(input.len(), output.len());
    assert_eq!(input.len() % 4, 0); // 确保是 4 字节对齐的像素数据

    let len = input.len();
    let mut i = 0;

    // 使用 SIMD 处理，每次处理 16 字节（4个像素）
    #[cfg(target_arch = "wasm32")]
    {
        while i + 16 <= len {
            unsafe {
                let bgra_vec = v128_load(input.as_ptr().add(i) as *const v128);
                let rgba_vec = i8x16_shuffle::<2, 1, 0, 3, 6, 5, 4, 7, 10, 9, 8, 11, 14, 13, 12, 15>(
                    bgra_vec, bgra_vec,
                );
                v128_store(output.as_mut_ptr().add(i) as *mut v128, rgba_vec);
            }
            i += 16;
        }
    }

    // 处理剩余的字节（不足16字节的部分）
    while i + 4 <= len {
        output[i] = input[i + 2]; // R <- B
        output[i + 1] = input[i + 1]; // G <- G
        output[i + 2] = input[i]; // B <- R
        output[i + 3] = input[i + 3]; // A <- A
        i += 4;
    }
}

// 就地转换函数，使用 SIMD 指令
fn bgra_to_rgba_simd_inner_inplace(data: &mut [u8]) {
    assert_eq!(data.len() % 4, 0); // 确保是 4 字节对齐的像素数据

    let len = data.len();
    let mut i = 0;

    // 使用 SIMD 处理，每次处理 16 字节（4个像素）
    #[cfg(target_arch = "wasm32")]
    {
        while i + 16 <= len {
            unsafe {
                let bgra_vec = v128_load(data.as_ptr().add(i) as *const v128);
                let rgba_vec = i8x16_shuffle::<2, 1, 0, 3, 6, 5, 4, 7, 10, 9, 8, 11, 14, 13, 12, 15>(
                    bgra_vec, bgra_vec,
                );
                v128_store(data.as_mut_ptr().add(i) as *mut v128, rgba_vec);
            }
            i += 16;
        }
    }

    // 处理剩余的字节（不足16字节的部分）
    while i + 4 <= len {
        data.swap(i, i + 2); // 交换 B 与 R
                             // G 和 A 不变
        i += 4;
    }
}

// 可选：查询 SIMD 支持（此实现始终返回 true，保留或可直接在前端省略）
#[wasm_bindgen]
pub fn is_simd_supported() -> bool {
    true
}

/// 原地标量双指针版本：不使用 SIMD，直接在输入切片上交换 B/R。
/// 与 js 双指针语义一致；适合做极限内存访问模式对比。
#[wasm_bindgen]
pub fn bgra_to_rgba_dualptr_inplace(data: &mut [u8]) {
    assert_eq!(data.len() % 4, 0, "length must be multiple of 4");
    let mut p: isize = 0;
    let mut q: isize = data.len() as isize - 4;
    let ptr = data.as_mut_ptr();
    unsafe {
        while p < q {
            // 前端像素交换 B<->R
            let b0 = *ptr.offset(p);
            let r0 = *ptr.offset(p + 2);
            *ptr.offset(p) = r0;      // R
            *ptr.offset(p + 2) = b0;  // B
            // G/A 保持
            // 后端像素
            let b1 = *ptr.offset(q);
            let r1 = *ptr.offset(q + 2);
            *ptr.offset(q) = r1;
            *ptr.offset(q + 2) = b1;
            p += 4;
            q -= 4;
        }
        if p == q { // 奇数像素中心
            let b = *ptr.offset(p);
            let r = *ptr.offset(p + 2);
            *ptr.offset(p) = r;
            *ptr.offset(p + 2) = b;
        }
    }
}

/// 纯标量双指针版本（baseline）：仿照前端 JS 的双指针实现，不使用 SIMD。
/// 输入 BGRA，输出新的 RGBA 缓冲区。
/// 与 `bgra_to_rgba_simd` 不同：
/// - 不依赖 target_arch = wasm32
/// - 不做 16 字节块处理；前后各处理一个像素，向中心收缩
/// 适用于评估：
/// - SIMD 相对标量的提升倍数
/// - 前端 JS 双指针 与 Rust 标量双指针之间差异（JIT vs 编译器）
#[wasm_bindgen]
pub fn bgra_to_rgba_dualptr(input: &[u8]) -> Vec<u8> {
    assert_eq!(input.len() % 4, 0, "length must be multiple of 4");
    let len = input.len();
    let mut out = vec![0u8; len];
    if len == 0 { return out; }

    // p 指向前端像素起始字节；q 指向后端像素起始字节
    let mut p: isize = 0;
    let mut q: isize = (len as isize) - 4;
    let ptr_in = input.as_ptr();
    let ptr_out = out.as_mut_ptr();

    unsafe {
        while p < q {
            // 前端像素 BGRA -> RGBA
            let b0 = *ptr_in.offset(p);
            let g0 = *ptr_in.offset(p + 1);
            let r0 = *ptr_in.offset(p + 2);
            let a0 = *ptr_in.offset(p + 3);
            *ptr_out.offset(p) = r0;
            *ptr_out.offset(p + 1) = g0;
            *ptr_out.offset(p + 2) = b0;
            *ptr_out.offset(p + 3) = a0;

            // 后端像素 BGRA -> RGBA
            let b1 = *ptr_in.offset(q);
            let g1 = *ptr_in.offset(q + 1);
            let r1 = *ptr_in.offset(q + 2);
            let a1 = *ptr_in.offset(q + 3);
            *ptr_out.offset(q) = r1;
            *ptr_out.offset(q + 1) = g1;
            *ptr_out.offset(q + 2) = b1;
            *ptr_out.offset(q + 3) = a1;

            p += 4;
            q -= 4;
        }

        // 奇数像素：中心剩余 1 像素（字节数/4 为奇数）
        if p == q {
            let b = *ptr_in.offset(p);
            let g = *ptr_in.offset(p + 1);
            let r = *ptr_in.offset(p + 2);
            let a = *ptr_in.offset(p + 3);
            *ptr_out.offset(p) = r;
            *ptr_out.offset(p + 1) = g;
            *ptr_out.offset(p + 2) = b;
            *ptr_out.offset(p + 3) = a;
        }
    }

    out
}
