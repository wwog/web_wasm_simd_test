#!/bin/bash

# BGRA to RGBA WASM 构建脚本

echo "开始构建 WASM 模块..."

# 检查是否安装了 wasm-pack
if ! command -v wasm-pack &> /dev/null; then
    echo "错误: wasm-pack 未安装"
    echo "请运行: cargo install wasm-pack"
    exit 1
fi

# 设置 RUSTFLAGS 以启用 SIMD
export RUSTFLAGS="-C target-feature=+simd128"

# 构建 WASM 模块
echo "正在构建 WASM 模块，启用 SIMD 优化..."
wasm-pack build --target web --out-dir pkg --release

if [ $? -eq 0 ]; then
    echo "✅ WASM 模块构建成功！"
    echo "输出目录: ./pkg/"
    echo ""
    echo "生成的文件:"
    ls -la pkg/
    echo ""
    echo "可以在 HTML 中使用以下方式导入:"
    echo "import init, { bgra_to_rgba_simd } from './pkg/bgra_rgba_wasm.js';"
else
    echo "❌ WASM 模块构建失败"
    exit 1
fi