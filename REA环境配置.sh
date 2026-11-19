#!/bin/bash
# REA 深度分析环境配置脚本（MangaMeeya 逆向项目）
# 用途：为 REA CLI / MCP 配置 Node 24 + JDK 25 + Ghidra 12.2 反编译引擎

echo "=== REA 深度分析环境 ==="

# 1) Node 24（REA 本体要求 >=22.23.4）
export PATH=/root/.nvm/versions/node/v24.22.1/bin:$PATH
NODE=/root/.nvm/versions/node/v24.22.1/bin/node
REA=/root/.nvm/versions/node/v24.22.1/lib/node_modules/rea-agents/scripts/rea.mjs

# 2) JDK 25（Ghidra 12.2 要求 25+）
export JAVA_HOME=/opt/jdk25
export PATH=$JAVA_HOME/bin:$PATH

# 3) Ghidra 12.2（REA 要求 12.x >=12.1）
export GHIDRA_INSTALL_DIR=/opt/ghidra_12.2_PUBLIC

# 4) 冷启动超时预算（毫秒）
export REA_GHIDRA_STARTUP_TIMEOUT_MS=1800000

echo "Node:    $($NODE --version)"
echo "Java:    $(java -version 2>&1 | head -1)"
echo "Ghidra:  $GHIDRA_INSTALL_DIR"
echo "REA:     $($NODE $REA --version 2>/dev/null)"
echo
echo "用法示例："
echo "  $NODE $REA analyze <file> --provider ghidra --format json"
echo "  $NODE $REA decompile-all <file> --provider ghidra --output <dir>"
echo "  $NODE $REA decompile <file> <地址或函数名> --provider ghidra"
