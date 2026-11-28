# 07 · Avisynth 插件首次 Ghidra 反编译与语义精读

> 研究日期：2026-11-28　｜　工具：REA 6.9.0 + Ghidra 12.2（JDK 25 / Node 24）
> 前置材料：`research/05-生态与格式.md` §2、`research/06-Rust方案重评估.md` §3.4（原文编号；团队所称 §3.5 即"图像处理/缩放/滤镜"节）
> 目标：为 Rust 重写 `image-fx` crate 补齐 8 个 Avisynth 插件的滤镜语义规格；**只要求功能语义等价，不做逐像素复刻**。
> 证据等级：**【实证】** = 有 Ghidra 伪代码 / 机器码 / 地址可复核；**【推断】** = 由实证合理外推但未逐条验证；**【未明】** = 现有材料无法确定。

---

## 0. 一句话结论（先看这里）

**【实证】** 脚本引擎**不在 DLL 里，而在主程序 `MangaMeeya.exe`（映像基址 `0x400000`）**。此前"MangaMeeya.dll 含自研脚本引擎"的前提需要修正：DLL 只导出 14 个 `ConvertXxxToyyy` 色彩转换 + `ResizeProc2` + 约 22 个内置日文滤镜；分词器、表达式求值、`if/else`、`@变量` 替换全在主程序 EXE，本次借助已有的 `MangaMeeya-伪代码-Ghidra.tar.gz`（3198 个函数，SHA256 `4f4a6132…`）定位到全部关键函数。**【实证】** 三个最重要的 DLL（MangaMeeya / warpsharp / lanczos3）已完整 `decompile-all`；其余 5 个也全部补跑完成，8/8 覆盖。

---

## 1. 制品清单、导出表与 ABI

### 1.1 总览【实证】

所有 DLL 均为 32 位 x86 PE，标准 Avisynth 2.0/2.5 插件入口。Ghidra 加载时：`MangaMeeya.dll` 用其 PE 头 ImageBase `0x61000000`，其余 7 个用 `0x10000000`。REA 的 `analyze` 输出把 image_base 归一化为 `0x10000000`，**报告中的函数地址一律用 Ghidra 实际地址**（可用 `decompile <dll> ram:0x...` 复核）。

| DLL | Ghidra 基址 | 函数数 | 字符串数 | 导出（RVA → Ghidra 地址） |
|---|---|---|---|---|
| `AdjustColor.dll` | 0x10000000 | 196 | 98 | `_AvisynthPluginInit2@4` 0x2640 → 0x10002640 |
| `ColorYUY2.dll` | 0x10000000 | 131 | 163 | `_AvisynthPluginInit@4` 0x1000 → 0x10001000 |
| `ColorYUY2_for_25.dll` | 0x10000000 | 170 | 163 | `_AvisynthPluginInit2@4` 0x1000 → 0x10001000 |
| `lanczos3.dll` | 0x10000000 | 308 | 150 | `_AvisynthPluginInit@4` 0x167c → 0x1000167c；`VirtualdubFilterModuleInit2` 0x10a8；`VirtualdubFilterModuleDeinit` 0x1360 |
| `SimpleResize.dll` | 0x10000000 | 298 | 151 | `_AvisynthPluginInit2@4` 0x3250 → 0x10003250 |
| `warpsharp.dll` | 0x10000000 | 1086 | 306 | `_AvisynthPluginInit2@4` 0x1000 → 0x10001000 |
| `waveletReducer.dll` | 0x10000000 | 295 | 122 | `_AvisynthPluginInit2@4` / `_AvisynthPluginInit@4` 0x55b0 → 0x100055b0 |
| `MangaMeeya.dll` | **0x61000000** | 890 | 200 | 16 个导出，见 §1.2 |

> `decompile-all` 实际写出伪代码文件数：MangaMeeya 816、warpsharp 977、lanczos3 242、waveletReducer 242、AdjustColor 141、ColorYUY2 113、ColorYUY2_for_25 152、SimpleResize 246（与 analyze 的"函数数"统计口径不同，属正常）。

### 1.2 MangaMeeya.dll 完整导出表【实证】

| # | RVA | Ghidra 地址 | 导出名 |
|---|---|---|---|
| 1 | 0x23670 | 0x61023670 | `ConvertBGR24toGRAY` |
| 2 | 0x23ef0 | 0x61023ef0 | `ConvertBGR24toYUY2` |
| 3 | 0x22e70 | 0x61022e70 | `ConvertBGR32toBGR24` |
| 4 | 0x23300 | 0x61023300 | `ConvertBGR32toGRAY` |
| 5 | 0x24250 | 0x61024250 | `ConvertBGR32toYUY2` |
| 6 | 0x23d80 | 0x61023d80 | `ConvertGRAY8toYUY2` |
| 7 | 0x23930 | 0x61023930 | `ConvertYUV24toBGR24` |
| 8 | 0x23790 | 0x61023790 | `ConvertYUV24toGRAY` |
| 9 | 0x24650 | 0x61024650 | `ConvertYUV24toYUY2` |
| 10 | 0x227d0 | 0x610227d0 | `ConvertYUY2toBGR24` |
| 11 | 0x236c0 | 0x610236c0 | `ConvertYUY2toGRAY` |
| 12 | 0x237f0 | 0x610237f0 | `ConvertYV12toBGR24` |
| 13 | 0x23710 | 0x61023710 | `ConvertYV12toGRAY` |
| 14 | 0x245b0 | 0x610245b0 | `ConvertYV12toYUY2` |
| 15 | 0x1c6d0 | 0x6101c6d0 | `ResizeProc2` |
| 16 | 0x19b30 | 0x61019b30 | `_AvisynthPluginInit2@4` |

**调用约定【实证】**：14 个 `Convert*` 均为 `__cdecl`，最简形式为 `(dst, src, width, height, src_pitch, dst_pitch)` 6 个整数参数；YV12 相关函数额外带 U/V 平面指针与步距（如 `ConvertYV12toBGR24` 10 参）。`ResizeProc2` 有 **23 个参数**（源/目标各平面指针、宽高、步距、模式 `param_21`、核类型 `param_22`、取消标志 `param_23` 等）。
**主程序绑定证据【实证】**：主程序 `FUN_0044ef30`（0x44ef30）用 `GetProcAddress` 逐个取上述 15 个函数（0x44ef30 附近，含 `ResizeProc2` 与全部 14 个 `Convert*`），存入全局 `DAT_00503e50..DAT_00503e88`。

### 1.3 注册的内置滤镜【实证】

`MangaMeeya.dll::_AvisynthPluginInit2@4`（0x61019b30）还注册约 22 个内置滤镜（对应 `MangaMeeya.def`）：`クリッピング`/`Crop`（创建函数 0x6100e230 / 0x6100ea80）、`YUY2|YV12|RGB24|RGB32|グレースケールへ変換`（0x61004670/0x61004770/0x61004b40/0x61004c30/0x61004860）、`回転`（0x61020560）、`矩形転送`（0x6100ec90）、`リサイズ` 系（0x6100ee90 等）、`トーンカーブ`（0x610135d0）、`アンシャープマスク`（0x61021fe0）、`スペース追加`（0x61002900）、`ゆがみ補正`（0x61006780）、`レベル補正`（0x61008e00）等。**对本项目的意义**：脚本里的日文滤镜名并非 Avisynth 外部插件，绝大部分就是本 DLL 的内置实现。

---

## 2. 自研脚本引擎（位于主程序 EXE，不在 DLL）

### 2.1 证据链总览【实证】

- **前提修正**：对 `MangaMeeya.dll` 全部 816 份伪代码搜索 `script/profile/param/@page` 等关键字，无任何命中；该 DLL 的字符串 inventory（200 条）也没有脚本语法相关文本。脚本引擎确在主程序 EXE。
- **配置来源**：主程序 `FUN_00417520`（0x417520）读取 `MangaMeeya.ini` 的 `[AvisynthPlugin]`：`Script%d`、`ProfileName%d`、`DefaultProfile`、`AvisynthPluginPath`。
- **启动编译**：`FUN_0041eed0`（0x41eed0）先调 `.def` 解析器 `FUN_004129b0`（0x4129b0），再对 20 个 Profile 槽位（`DAT_005025dc`，每槽 28 字节）逐个调用脚本编译器 `FUN_0041dd00`（0x41dd00）；GUI 编辑后重编译走 `FUN_0041eb60`（0x41eb60）。

### 2.2 分词器（Lexer）【实证】

`FUN_00465350`（0x465350）—— C 风格词法分析器，`FUN_00465aa0`（0x465aa0）是"取下一个 token 并缓存"的包装。
- 处理嵌套 `/* ... */`（计数器在 ctx+0x1001c）与 `//` 行注释；跳过 Shift-JIS 全角空格 `0x81 0x40`（0x465350:50-55）。
- Token 编码（0x465350:73-244，数值可直接复核）：

| Token | 含义 | Token | 含义 |
|---|---|---|---|
| 0x20 / 0x21 | `if` / `else` | 0x0a / 0x0b | `+` / `-` |
| 0x30 / 0x31 | `<` / `<=` | 0x0c / 0x0d | `*` / `/` |
| 0x32 / 0x33 | `>` / `>=` | 0x0e / 0x0f | `\|` / `&` |
| 0x34 / 0x35 | `==` / `!=` | 0x10 / 0x11 / 0x12 | `^` / `~` / `!` |
| 0x36 / 0x37 | `&&` / `\|\|` | 0x13 / 0x14 / 0x15 | `.` / `,` / `@` |
| 0x38 / 0x39 | `>>` / `<<` | 0x16 / 0x17 / 0x18 | `?` / `{` / `}` |
| 0x3a / 0x3b / 0x3c / 0x3d | `++` / `--` / `=` / `->` | 0x19 / 0x1a / 0x1b / 0x1c | `(` / `)` / `[` / `]` |
| 0x2e | `%` | 0x1d / 0x1e | 单引号 / 双引号字符串 |
| 0x2f | `%%` | 1 / 2 | 数值字面量 / 标识符或字符串 |

- 关键字用 `FUN_00464ec0`（带词边界匹配），符号用 `FUN_00464e80`（前缀匹配），数字/标识符用 `FUN_00464f70` / `FUN_00464f10`，字符串用 `FUN_004651f0`。

### 2.3 脚本链编译器【实证】

`FUN_0041dd00`（0x41dd00，536 行）= `CompileScript(script_text, out_container)`：
1. `FUN_00465340` 初始化词法上下文，`FUN_00464e00` 绑定输入串（0x41dd00:115-116）。
2. 遇到标识符（token 2）时，按名称在全局滤镜定义表 `DAT_00502190..DAT_00502194` 中查找（每项 0xa4 字节，名称在 +0x14），匹配则 `FUN_00419090` 创建滤镜调用节点（0x41dd00:186-243）。**这就是 `.def` 文件与脚本的连接点**。
3. token 0x13 `.` = 滤镜链分隔；0x19 `(` / 0x1a `)` = 参数列表；0x14 `,` = 参数分隔；0x15 `@` = 变量参数；0x3c `=` = 可选赋值（0x41dd00:170, 274, 386, 420-440）。
4. 参数以**原文 token 串**保存，不在此处求值；最终 `FUN_0041d700` 把编译好的调用节点挂到 Profile 对象（0x41dd00:521）。
5. 参数个数/名称不合法时经 `wsprintfA`+`SendDlgItemMessageA`（0x41dd00:485-490）在设置对话框报错。
6. `.def` 解析器 `FUN_004129b0`（0x4129b0，797 行）引用字符串 `Track/Edit/Check/Radio/Hide/Group/Label/Scale/Width/Default/Measure/.def`，确认它就是"活体 API 文档"的读取端。

### 2.4 表达式求值器（含 `if/else`）【实证】

递归下降求值器族（全部位于主程序 EXE，**值带类型标签**：`0x62='b'` 布尔、`0x66='f'` 浮点、`0x69='i'` 整数、`0x73='s'` 字符串、`0x76` 空/undefined）：

| 地址 | 角色 |
|---|---|
| **0x44c8a0** | **顶层 `expr`**：`if(cond){...}else{...}` 与 `{...}` 块；条件用 `FUN_0040afa0` 取真值；两个分支都求值，丢弃未选中分支的结果（0x44c8a0:44-98） |
| 0x44d430 | 逻辑层 `&&` / `||`（token 0x36/0x37） |
| 0x44d2a0 | 比较层 `< <= > >= == !=`（token 0x30-0x35） |
| 0x44d0e0 | 加减/位运算层 `+ - \| ^ >> <<`（0x44d0e0:34-65，移位用 `&0x1f` 防护） |
| 0x44cf70 | 乘除/位与/取模层 `* / & %`（token 0xc/0xd/0xf/0x2e） |
| 0x44cd60 | 原子层：数值/字符串字面量、`(` 括号、一元 `-`、`if` 的递归入口 |
| 0x44c040 / 0x44caa0 / 0x44c530 / 0x44c590 / 0x44c130 / 0x44c230 / 0x44c420 / 0x44c370 | 各运算符的类型分派实现（int/float/bool/string 组合） |

**`if` 语义【实证】**：`if(cond){A}else{B}` 是**条件表达式替换**（不是语句），两个分支都参与语法解析，由 `FUN_0040afa0` 的布尔结果决定把 A 或 B 写入输出值；这与 `05-生态与格式.md` §2.2 的文档描述一致。

### 2.5 `@变量` 替换【实证】

- `FUN_00410da0`（0x410da0，516 行）= 扫描脚本文本并展开 `@变量`：
  - 预定义变量名表来自 `PTR_DAT_004fe0d0`（13 个指针，循环 `uStack_101f4 < 0x34`，0x410da0:106-150），另有 `param%d` 动态变量（0x410da0:230-273）。
  - `@@` → 输出单个 `@`（0x410da0:313-360）。
  - `@name[expr]` 形式：遇到 `@var` 后若下一字符是 `[`(0x5b)， scanning 匹配 `]`(0x5d)（含嵌套）后**递归调用自身**求索引表达式（0x410da0:368-408），再按返回值的类型标签 `'b'/'f'/'i'/'s'` 解析（0x410da0:420-442）。
  - 变量 "字面名" 与"值"由 `param_2` 标志区分（'\0' 时输出名字，如 0x410da0:36/88/123）。
- `FUN_0040e700`（0x40e700，211 行）= 按类型 ID 格式化变量值，地址可直接复核：

| ID | 变量 | ID | 变量 |
|---|---|---|---|
| 0 | `@page` | 7 | `@wndwidth` |
| 1 | `@totalpage` | 8 | `@wndheight` |
| 2 | `@name` | 9 | `@leftpage` |
| 3 | `@size` | 10 | `@rightpage` |
| 4 | `@time` | 11 | `@path` |
| 5 | `@width` | 12 | `@filter` |
| 6 | `@height` | ≥13 | `@param[n]`（`FUN_00433ff0`，0x40e700:194） |

  特殊 ID `0x80000000` / `0x80000001` / `0x80000002` = 布尔/整数/浮点表达式结果，分别输出 `true/false`、`%d`、`%f`（后者手工裁掉尾部 0，0x40e700:43-79）。
- 辅助：`FUN_00433ff0`（0x433ff0）递归处理 `@param[n]` 链。

### 2.6 【推断】执行时序

编译产物挂在 `DAT_00502218`（20 个 Profile × 0x10 字节）。应用滤镜时主程序取对应 Profile 的编译链，逐节点把 `@` 变量/表达式按当前页上下文求值后填入参数，再调用 DLL 函数或内置滤镜。**依据**：0x4147b0 等大量调用 `FUN_0040c810(profile_slot, ...)` 与 `FUN_00410da0`，且 `FUN_0041eed0` 在启动时一次性编译所有 Profile。具体"节点→函数调用"的分派实现未逐行精读，标【推断】。

---

## 3. MangaMeeya.dll：14 个色彩转换的语义【实证】

以下全部来自 Ghidra 伪代码，关键常数/系数已逐一核对。所有函数 `__cdecl`。

### 3.1 平凡转换（复制/重排，无矩阵）

| 函数（地址） | 实际算法 |
|---|---|
| `ConvertYUY2toGRAY` 0x610236c0 | 每 2 字节取 1 字节（Y），直接写灰度；`dst[x] = src[2x]` |
| `ConvertYUV24toGRAY` 0x61023790 | 每 3 字节取第 1 字节（Y） |
| `ConvertYV12toGRAY` 0x61023710 | 只复制 Y 平面（按 4 字节块 stride 拷贝），忽略 U/V |
| `ConvertBGR32toBGR24` 0x61022e70 | 丢弃每像素第 4 字节（alpha），把 BGR 三字节打包 |
| `ConvertYUV24toYUY2` 0x61024650 | 纯字节重排 + 相邻色度平均，4:4:4→4:2:2，无矩阵 |

### 3.2 矩阵运算（BT.601，带 TV/PC 范围开关）

**RGB → GRAY**（`ConvertBGR24toGRAY` 0x61023670 → 核心 `FUN_61023350` 0x61023350；`ConvertBGR32toGRAY` 0x61023300 → `FUN_61023040` 0x61023040）：
- 三个权重来自外部（`.def` `グレースケールへ変換` 的 R/G/B 分量，默认 **0.299 / 0.587 / 0.114**，可"正規化"），经 `FUN_6102d2b0`（浮点→整数）转成 15 位定点 `[0,0x7fff]`（0x61023350:60-96）。
- 标量路径精确公式（0x61023350:111-118）：`gray = clamp((R*wR + G*wG + B*wB + 0x4000) >> 15)`。存在 MMX 并行路径；CPU 分支由 `FUN_61026180`（cpuid，0x61026180）决定——**属同一算法的不同 SIMD 实现**。

**GRAY → YUY2**（`ConvertGRAY8toYUY2` 0x61023d80）：`Y = gray`，`U = V = 0x80`（中性色度），用 `0x80008000` 掩码一次写两个像素。

**BGR24/32 → YUY2**（0x61023ef0 / 0x61024250，两函数仅源像素步距不同，算法一致）：
- 参数 `param_7`（对应 `.def` 的 `PC->TVスケール変換` 勾选）选择两套 16.16 定点系数：
  - `=0`（全范围 PC）：`Y = 0.114B + 0.587G + 0.299R + 0.5`（系数 0x1d2f/0x9646/0x4c8b）。
  - `≠0`（TV）：`Y = 0.098B + 0.504G + 0.257R + 16`（系数 0x1910/0x810f/0x41bd）。
- U/V 由**相邻两个像素平均后的** B−Y / R−Y 经查表 + `>>10` 缩放得到（0x61023ef0:86-119），实现 4:2:2 色度抽样。

**YUY2 → BGR24**（`ConvertYUY2toBGR24` 0x610227d0）：
- 16.16 定点系数，`param_7=0`（无 TV→PC 扩张）：`R=Y+1.402Cr`、`G=Y−0.344Cb−0.714Cr`、`B=Y+1.772Cb`（0x166e9/0x5819/0xb6d2/0x1c5a2）。
- `param_7≠0`（TV→PC 扩张）：`Y'=1.164(Y−16)`，系数改为 **1.596 / 0.392 / 0.813 / 2.017**（0x19893/0x6419/0xd021/0x2049c），即标准 BT.601 limited→full。
- 输出钳位用**带哨兵的 256 项查找表**：`local_390`(80 项=0) + `auStack_250`(256 项=identity) + `local_150`(80 项=0xff)，索引越界自动落到 0 或 255（0x610227d0:122-136, 160-172）。
- 第二个像素的 Cb/Cr 取相邻两组色度的**平均**（0x610227d0:167-172）。

**YUV24 → BGR24**（0x61023930）：用**全范围**系数 1.772/0.344/0.714/1.402，含 MMX `pmaddwd` 路径；标量路径见 0x61023930:132-138。

### 3.3 YV12 → YUY2/BGR24（多种 CPU 变体，同一算法）【实证】

`ConvertYV12toYUY2`（0x610245b0）与 `ConvertYV12toBGR24`（0x610237f0，后者先把 YV12→YUY2 再调 0x610227d0）按 `FUN_61026180` 的 CPU 能力在三个实现间选择：
- `FUN_610259d0`（0x610259d0，标量）、`FUN_610252b0`（0x610252b0）、`FUN_61024fd0`（0x61024fd0，SIMD）。
- **【推断】** 三者是同一 4:2:0→4:2:2 色度上采样的标量/MMX/SSE 版本，Rust 侧只需实现一种（相邻行平均/复制）。

### 3.4 对 Rust 的正确性要点【实证+推断】

1. 全部转换是 **BT.601**（非 BT.709）；`ColorYUY2` 的 `matrix=rec.709` 只影响 debug 显示（`.def` 明确）。
2. **TV/PC 范围开关是独立参数**，Rust API 应显式建模 `Range::Limited | Full`，默认值按 `.def`（转换到 YUY2/YV12 时 false；从 YUV 转 RGB 时 false；即默认不做范围变换）。
3. 色度座位：YUY2 第二像素的 Cb/Cr 用**左邻+右邻平均**，不是简单复制；YV12 4:2:0→4:2:2 需同样处理。
4. 灰度转换的 RGB 权重可配置，必须保留 0.299/0.587/0.114 默认值与"归一化和为 1.0"选项。
5. 输出钳位 `[0,255]` 必须保留（否则有限定点溢出会出现亮/暗噪点）。

---

## 4. `ResizeProc2` 与缩放核（MangaMeeya.dll）【实证】

### 4.1 结构

`ResizeProc2`（0x6101c6d0，887 行）是**通用可分离重采样器**，23 个参数；全局临界区 `DAT_610440b8` 保护系数表缓存，缓存键为 `(param_22, param_12, param_13, param_17, param_18, param_21)`（0x6101c6d0:390-435），参数变化才重建表。系数表构造器：
- `FUN_6101a030`（0x6101a030，403 行）：一维权重表，用 x87 `float10` 双精度计算。
- `FUN_6101aa90`（0x6101aa90，705 行）：二维/多通道权重表。
- `FUN_61019ea0`（0x61019ea0）：按模式算缓冲区对齐/抽头数（case 2→约 2/4、3→6、4→4、5→2、6/7→3）。

### 4.2 三个核函数（机器码实证）

| 地址 | 核 | 公式 |
|---|---|---|
| 0x61019f20 | **线性（三角）** | `|x|<1 ? 1−|x| : 0`（常数 0x6103a2a0=1.0、0x6103a2a8=0.0） |
| 0x61019f50 | **Lanczos3 (a=3)** | `|x|=0→1`；`|x|>3→0`；否则 `sin(πx)·sin(πx/3)/(π²x²/3)`（机器码 0x61019f89-0x61019fc7：`fpatan(1)*4=π`、常 0x6103a420=3.0、0x6103b478=1/3；伪代码因 Ghidra 折叠为内嵌标签未直接显示） |
| 0x61019fd0 | **双三次（Catmull-Rom 族, a=−1）** | `|x|<1: (|x|−2)|x|²+1`；`1≤|x|<2: ((5−|x|)|x|−8)|x|+4`；否则 0（Ghidra 伪代码完整可读） |

系数表选择（0x6101a030:173-181）：`param_3(=param_22)=4 → 双三次`、`=3 → Lanczos3`、其它 → 线性。
**【推断】** `param_21` 的模式值 0x8/0xc/0x10/0x18/0x20 对应 `.def` `[リサイズ]` 的"平均画素/Lanczos3/双三次/线性/最近傍/平均+锐化"七个单选项：0x18/0x20 用两维独立 1D 表（separable），0x8/0xc/0x10 用多重表（锐化/平均组合）；精确逐项映射未做穷举验证。
**取消机制【实证】**：内层循环每像素检查 `*param_23 != 0` 即中止（0x6101c6d0:634），供主线程翻页时取消在途缩放。

---

## 5. 其余滤镜的核心算法

### 5.1 warpsharp.dll【实证】

注册函数 `FUN_1000b450`（0x1000b450）给出全部创建函数：

| Avisynth 滤镜 | 创建函数 | GetFrame（虚表 [1]） |
|---|---|---|
| `WarpSharp(depth,blur,bump,cubic)` | 0x100058e0 | **0x10004270** |
| `WarpSharpBlur(pass)` | 0x100069c0 | 0x100064d0 |
| `WarpSharpBump(threshold)` | 0x100019a0 | 0x10001ae0 |
| `UnsharpMask(strength,radius,threshold)` | 0x1000b240 | 0x1000aa70 |
| `Xsharpen(strength,threshold)` | 0x10002090 | 0x10004ec0 |
| `KenKunNR(strength,radius,threshold)` | 0x10005e30 | 0x10006b20 |
| `KenKunNRT` | 0x100023c0 | 0x100022d0 |

另注册 AviUtl 兼容层 `EraseGhost/SearchGhost`（0x100106a0）、`Auto24FPS/AutoDeint`（0x1000d910）、`ConvertAviUtlYCToYUY2`（0x10019790）、`UVTimingH/V` 与脚本接口 `WScript/WSInvoke/WSResult`（0x10020660）。

**WarpSharp 核心（0x10004270）【实证】**：逐像素做"边缘导向形变"：
1. 取模糊帧的亮度，算水平/垂直梯度：`dx = ((L[x−1] − L[x+1]) * depth + 8) >> 4`，`dy = ((L[y−stride] − L[y+stride]) * depth + 8) >> 4`（0x10004270 内循环，depth 为 8.8 定点 `iVar18`），并按 8.8 范围钳位到当前行/列可达范围。
2. 在**原图**的 `(x + dx, y + dy)` 处取亮度，`FUN_100045c0` 做**双线性插值**（`cubic` 勾选时用三次系数表），整数部分寻址 + 小数部分插值（0x10004270:约 100-140 行）。
3. **U/V 原样复制**，只改写 Y —— 对 Rust 实现极重要。

**Blur 核心（0x100064d0 → 0x10006660 → 0x100067b0 / 0x10006880）【实证】**：可分离二项式平滑，核 `[1,4,6,4,1]/16`（内点 `(p0+4p1+6p2+4p3+p4+8)>>4`，边界用 11/4/1 等特化权重），由 5 行缓冲循环执行 `pass` 遍（默认 3）。

**Bump（0x10001ae0 → 0x10001f40 / 0x10001cf0）【实证】**：根据 `threshold` 从模糊帧生成凹凸/边缘图，按像素格式走不同 CPU 路径；结果驱动 WarpSharp 的形变方向。

**UnsharpMask（0x1000aa70）【实证】**：`diff = src − blur`；若 `|diff| > threshold` 则 `out = clamp(src + (diff*strength)>>7)`，否则 `out = src`；U/V 不动。

**Xsharpen / KenKunNR【实证】**：Xsharpen（0x10004ec0）走局部极值/阈值锐化；KenKunNR（0x10006b20）调用 `FUN_100081d0`（0x100081d0，1594 行，全 DLL 最大函数）三轮，参数 1/2/4 —— 对应 radius 1..3 的空间邻域中值型降噪。**【推断】** 可用 `image::imageops::median3` / `unsharpen` 近似。

### 5.2 lanczos3.dll【实证】

入口 `_AvisynthPluginInit@4`（0x1000167c）注册 `Lanczos3Resize(width,height)`，创建函数 0x100013ac；**只支持 RGB24/RGB32，宽高必须为偶数**（0x100013ac 中 `GetVideoInfo` 校验与 `"Resize: width must be even"` 错误串）。系数表：分配 0x10001fb4、分派 0x100020a0、降采样 0x10001998、升采样 0x10001c68；两者都用 `fsin(πx)·fsin(πx·a)/x²` 形式的 sinc 乘积（Lanczos3, a=3），系数归一化后转 16.16 定点。与 §4.2 的 MangaMeeya 内建 Lanczos3 **同核**。

### 5.3 waveletReducer.dll【实证】

入口 0x100055b0 注册 `waveletReducer`（创建 0x100045a0）与 `wavelet2DNR`（创建 0x10005030）；对象构造 0x100047c0，虚表 0x1000c108，GetFrame 在 0x10002f80（Ghidra 未生成该函数的过程对象，但机器码确认存在）。单层处理链 `FUN_100036a0`（0x100036a0）：
- 正变换 `FUN_10001c50`（0x10001c50），系数表按类型索引 `DAT_1000d150[type]`；
- 阈值收缩 `FUN_10002020`（0x10002020），仅当阈值>0 且 NR 模式==1 时作用于细节子带；
- 逆变换 `FUN_10001000`（0x10001000）；
- 多级循环（levelX/levelY 各 0..5）与跳转表 `0x1000d150`。
`.def` 定义 6 种母小波（Haar / Daubechies N=2,3,4,6 / Coiflet N=2）与 5 种 NR 模式（硬阈值、多分辨 2DNR、软阈值、分布自适应软阈值、除法收缩）。**【推断】** Rust 只需 Haar + 软阈值即可获得视觉等价；完整 6 种母小波属于过度工程。

### 5.4 AdjustColor / ColorYUY2 / SimpleResize【实证+推断】

- `AdjustColor`：注册串 `"AdjustColor", "c[low1]i[high1]i[low2]i[high2]i[low3]i[high3]i[loose]i[looseUV]i[center]i[centerUV]i[selectmax]b[UV]b"`（0x10002640 附近）。语义：每通道 min→max 线性重映射，`loose` 用直方图丢弃两端各 N 像素后取新 min/max，`center` 指定基准点、`selectmax` 选 MAX/MIN 计算比例。**【实证】注册串 + `.def`；【推断】算法细节未逐行精读。**
- `ColorYUY2` / `ColorYUY2_for_25`：字符串 `Enable_LUT_Y ` / `Enable_LUT_UV` / `Enable_Auto_Levels` **【实证】** → 实现为每通道 256 项 LUT，对 gain/cont/gamma/offset 做查找表变换，并可自动取色阶；`.def` 明示 `levels`(TV↔PC) **先于** gain/off/cont/gamma 应用，`opt=coring` 把输出钳到 BT.601 饱和范围。
- `SimpleResize`：**【未明】** 仅有 `_AvisynthPluginInit2@4`（0x10003250），`.def` 只给宽/高两个参数（2 像素步进），反编译未定位到明确的核函数；推测为简单的面积/线性缩放（**【推断】**）。

---

## 6. 对 Rust `image-fx` crate 的落地清单

> 前提：功能语义等价、不追求像素级一致；统一用 `Rgba8` 或项目既有像素表示，把 YUV 转换放在 crate 内部私有模块。

| 原滤镜 | Rust 算子 / crate | 必写胶水（不可省） |
|---|---|---|
| 14 个 `Convert*` | 自写 `yuv601` 模块（整数 16.16 或 `f32` 矩阵）；可用 `rgb`/`yuv` crate 的类型但矩阵要自己控制 | 显式 `Range::{Limited,Full}`；BT.601 系数；U=V=128 中性；YUY2 第二像素色度**邻均**；YV12 4:2:0→4:2:2；末级 clamp(0..255)；灰度权重可配（默认 0.299/0.587/0.114） |
| `ResizeProc2` / `Lanczos3Resize` / `SimpleResize` | **`fast_image_resize` 6.0**（`FilterType::Lanczos3 / CatmullRom / Triangle / Box / Nearest`） | 把 `param_21/22` 模式映射到 FilterType；TV/PC 范围与缩放解耦（先转 RGB 再缩放）；偶数宽高约束可放宽；`RGB32→BGR24` 的 alpha 丢弃在转换层完成；用 `CancellationToken` 替代 `param_23` |
| `WarpSharp` | 自写算子：`fast_image_resize`/小卷积做 `[1,4,6,4,1]/16` 模糊 ×N 遍 → 梯度 ×depth/16 → 按位移双线性重采样；可用 `image::imageops` 或手写 SIMD | **只处理 Y，U/V 直通**；depth 的 8.8 定点改 `f32`；`cubic` 勾选用 CatmullRom 权重表；边界钳位 |
| `UnsharpMask` | `image::imageops::unsharpen` 近似，或自写 `src + clamp((src−blur)*strength>>7)` | `|diff|>threshold` 门限必须保留；strength 默认 64/128；U/V 不动 |
| `Xsharpen` | 自写局部 min/max 锐化（或 `unsharpen` 更强参数） | threshold 门限；strength 归一化 |
| `KenKunNR` | `image::imageops::median3` / 自写 3×3 中值 + threshold（radius 1..3） | 三轮 radius 1/2/4 的语义可用单轮多半径窗口近似；threshold 以 0..256 归一化 |
| `waveletReducer` / `wavelet2DNR` | 自写 Haar/DWT 提升格式（或调研 `wavelet` crate）；`level` 循环 + 细节子带软阈值 | 只需 Haar + soft threshold + 5 级即可视觉等价；type 0..5 可统一映射为 Haar；mode 0..4 统一为软阈值 |
| `AdjustColor` | 自写直方图拉伸 + 分段线性 LUT | `loose` 像素数→百分位；`center` / `selectmax`；UV 可选独立参数 |
| `ColorYUY2` | 自写 256 项 LUT（gain/cont/gamma/offset） + `image` 的 `PixelComponentMapper` 做 sRGB↔线性（如需） | **levels(TV↔PC) 必须先于** gain/offset/cont/gamma；`opt=coring`；gamma=0 表示等倍 |
| 20 组 Profile 脚本 | `serde` + TOML `FilterProfile { name, chain: Vec<FilterCall> }`（替代 ini + `.def` + 脚本引擎） | 若要兼容旧 ini：写一个**薄**解析器，支持 `@@` 转义、`@page/@width/...` 替换、`if(cond){a}else{b}` 与 `evalexpr` crate 做表达式；否则直接迁移 TOML，不实现完整语言 |

**优先级建议（对齐 `06-Rust方案重评估.md` §6 的 P3）**：先做「色彩转换 + Lanczos3/Triangle 缩放 + UnsharpMask/WarpSharp 的 Y 通道版本 + Gray」，这四项覆盖 20 个 Profile 中的绝大多数视觉语义；`waveletReducer`、`AdjustColor`、`ColorYUY2` 的 LUT 细节和脚本语法兼容放到 P3 尾部或 P4。

---

## 7. 证据可复核性说明

- 本报告所有 DLL 侧地址均来自本次 `decompile-all` 输出（`/tmp/avs_analysis/decompile/<dll>/functions/0x<addr>.c`）与 `llvm-objdump -p/-d`；可用 `rea decompile <dll> ram:0x<addr> --provider ghidra` 复核。
- 主程序 EXE 侧地址来自既有归档 `MangaMeeya-伪代码-Ghidra.tar.gz`（目标 SHA256 `4f4a6132…`，3198 份 Ghidra 伪代码）；脚本引擎相关文件：`0x465350.c`（分词器）、`0x41dd00.c`（脚本编译）、`0x410da0.c` + `0x40e700.c`（@变量）、`0x44c8a0.c` 等（表达式）、`0x417520.c` + `0x41eed0.c`（ini 与启动编译）、`0x44ef30.c`（DLL 绑定）。
- 地址差异提醒：REA `analyze` 输出的 `image_base: 0x10000000` 是归一化值；`decompile-all` 文件名反映真实 Ghidra 基址（MangaMeeya.dll 为 `0x610xxxxx`，其余为 `0x100xxxxx`）。
- 所有"推断"项已就地标注，未把推断写成实证；无法确定的细节（如 SimpleResize 的具体核、脚本节点→调用的逐行分派）已明确标为"未明/推断"。

*（报告完）*
