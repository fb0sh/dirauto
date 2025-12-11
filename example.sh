#!/bin/bash

# Dirauto 使用示例脚本

echo "=== Dirauto 使用示例 ==="
echo

# 1. 显示帮助信息
echo "1. 显示帮助信息："
./target/debug/dirauto --help
echo

# 2. 生成 bash hook
echo "2. 生成 bash hook："
./target/debug/dirauto hook --shell bash
echo

# 3. 在模板目录中测试
echo "3. 在模板目录中测试："
cd template
echo "当前目录: $(pwd)"
echo

echo "查看状态："
../target/debug/dirauto status
echo

echo "注册目录："
../target/debug/dirauto register
echo

echo "再次查看状态："
../target/debug/dirauto status
echo

echo "注销目录："
../target/debug/dirauto unregister
echo

cd ..