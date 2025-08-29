# BGRA 到 RGBA 转换性能测试

![testimg](./test.png)

这个项目比较了不同算法在处理大型图像数据时的性能表现，特别是使用 Rust WebAssembly 和 SIMD 技术的实现。

## 项目结构

```
├── Cargo.toml          # Rust 项目配置
├── src/
│   ├── lib.rs          # 主要的 WASM 实现代码
│   └── utils.rs        # 工具函数
├── build.sh            # 构建脚本
├── test.html           # 性能测试页面
└── pkg/                # 生成的 WASM 模块（构建后）
```

## 功能特性

### JavaScript 实现

1. **基础循环** - 简单的 for 循环实现
2. **TypedArray 操作** - 使用 Uint8Array 提升性能
3. **双指针算法** - 前后同时处理，减少缓存未命中
4. **循环展开算法** - 一次处理多个像素，减少循环开销

### Rust WebAssembly 实现

5. **WASM SIMD 算法** - 使用 WASM SIMD 指令，每次处理 16 字节（4 个像素）
6. **WASM 标准算法** - 不使用 SIMD 的 Rust 实现作为对比

## 安装和使用

### 前置要求

1. 安装 Rust（推荐使用 rustup）：

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. 安装 wasm-pack：
   ```bash
   cargo install wasm-pack
   ```

### 构建项目

1. 克隆或下载项目到本地

2. 在项目根目录运行构建脚本：

   ```bash
   ./build.sh
   ```

   这会：

   - 使用 wasm-pack 构建 Rust 代码
   - 启用 SIMD 优化
   - 生成 WASM 模块到 `pkg/` 目录

### 运行测试

1. 使用本地 HTTP 服务器运行项目（由于 WASM 模块导入限制，不能直接打开 HTML 文件）：

   ```bash
   # 使用 Python
   python3 -m http.server 8000

   # 或使用 Node.js (需要先安装 http-server)
   npx http-server

   # 或使用其他任何静态文件服务器
   ```

2. 在浏览器中访问 `http://localhost:8000/test.html`

3. 点击"运行性能测试"按钮开始测试

## 技术详情

### SIMD 优化

Rust WASM 实现使用了 WebAssembly SIMD 指令：

- 使用 `v128_load` 一次加载 16 字节数据
- 使用 `i8x16_shuffle` 指令重排字节顺序（BGRA → RGBA）
- 使用 `v128_store` 一次存储 16 字节结果

### 性能优化策略

1. **内存对齐** - 确保数据按 4 字节对齐
2. **批量处理** - SIMD 每次处理 4 个像素
3. **编译优化** - 使用 `-O4` 优化级别和 LTO
4. **零拷贝** - 直接操作内存，避免不必要的数据复制

## 预期性能

根据不同的浏览器和硬件配置，性能表现会有所不同：

- **JavaScript 实现**：通常 TypedArray 操作是最快的 JS 实现
- **WASM SIMD**：在支持 SIMD 的浏览器中，应该比 JS 实现快 2-4 倍
- **WASM 标准**：可能略快于或接近最优 JS 实现

## 浏览器兼容性

- **WASM SIMD** 需要现代浏览器支持：
  - Chrome 91+
  - Firefox 89+
  - Safari 16.4+
  - Edge 91+

如果浏览器不支持 WASM SIMD，项目会自动回退到 JavaScript 实现。

## 开发说明

### 修改 Rust 代码

编辑 `src/lib.rs` 文件后，重新运行 `./build.sh` 即可。

### 调试

在浏览器开发者工具中可以看到：

- WASM 模块加载状态
- 各算法的详细性能数据
- 错误信息（如果有）

### 总结

在当前测试页面，所有测试都换成就地更新。也有 rust 也有不变性的 api，之前也测试了不变性的 api，结果总是 SIMD 最快。先行结果下，js 就地更新逼近了 SIMD 的速度。似乎有冷热启动的关系，以及分支预测的关系。如果 SIMD 算法在双指针循环算法前，第一次会慢于双指针循环。如果你需要不可变的数据，SIMD是最佳选择。其次选用 rust双指针，如果不希望引入复杂度，在js先转换为 uint8Array 在进行循环比直接克隆数组循环快非常多，3840x2160分辨率下大概是
50-60ms 同级测试rust SIMD快1-3倍左右。

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！
