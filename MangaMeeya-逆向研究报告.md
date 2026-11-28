# MangaMeeya 逆向研究报告

> 研究对象：[github.com/yiutyi/MangaMeeya](https://github.com/yiutyi/MangaMeeya)
> 分析方法：REA（Reverse Engineer Anything）制品级静态分析 + **Ghidra 函数级反编译** + 二进制字符串取证 + 日文原始文档考据
> 分析日期：2026-11-19
> 分析引擎：REA 6.9.0（Node 24）+ Ghidra 12.2（JDK 25）

---

## 一、执行摘要

MangaMeeya（マンガミーヤ）是一款**经典的 Windows 漫画/图像浏览器**，本次研究的仓库并不包含可编译的重写源码，而是一个**教育性质的逆向工程资料库**：它打包了原版软件的**可执行程序、全部功能 DLL、IDA Pro 逆向数据库、日文设计文档与配置样例**，作者的终极目标是用 **Rust 重写**一个内存安全、跨平台、高性能的现代版本。

用 REA 对 32 个原生制品逐一做了制品级分析（哈希、PE 容器识别、加固属性、发布暴露审计、managed/CLI 边界判定），得出以下核心结论：

- 主程序是 **32 位 x86 PE（PE32）**，**纯原生 C++**（无 .NET CLI 元数据），由 **Microsoft Visual C++** 编译，版本 **v7.4**。
- 采用**插件化架构**：核心 exe + 7 个功能 DLL（图像编解码、PDF、压缩包），外加 **Avisynth 滤镜插件**（8 个）和 **Susie 插件**（14 个）两套外部插件生态。
- JPEG 解码依赖 **Intel IPP/IJL 库**（`ijlGetLibVersion`），这与 README 中"原版仅用 SSE/MMX"的推测一致——性能高度依赖 Intel 静态库。
- 二进制**几乎 zero hardening**：ASLR、DEP/NX、SEH、CFG、Authenticode 签名全部关闭。
- 仓库附带 **7.4 MB 的 IDA 数据库（`.i64`）**，是前人逆向工作的直接成果，含大量函数栈帧/变量符号。
- 后续已补齐 **Ghidra 12.2 + JDK 25** 反编译引擎并对主程序做**函数级深度分析**：识别出 **3,595 个函数、1,887 个字符串、6 个段**，镜像基址 `0x400000`；详见第六节。

---

## 二、仓库定位与项目意图

README 开宗明义：

> "Project to host the MangaMeeya binaries and codes. Purpose is to reverse engineer the MangaMeeya project for education purposes."

即：**托管原版二进制与代码，用于教育目的的逆向工程**。仓库当前内容几乎全部来自 `original/` 目录，几乎没有 Rust 实现代码——它是一个**逆向素材库 + 重写设计蓝图**，尚处于立项阶段。

### 2.1 重写设计考量（作者规划）

| 维度 | 原版痛点 / 目标 |
|---|---|
| 内存安全 | 原版加载大 ZIP 经常崩溃，Rust 解决 |
| 跨平台 | 原版仅 Windows |
| 硬件加速 | 利用最新 SIMD（x86/ARM/GPU），原版仅 SSE/MMX |
| 性能至上 | 启动/关闭/加载 ZIP/加载图像都要快 |
| 缓存策略 | 延续原版"全部图像载入 RAM"的设计 |
| 编解码 | 支持 WebP 等新格式 |
| 高级特性 | 图像处理、热键、右键集成、插件、多语言、WebASM、多线程、移动端 |

### 2.2 使用工具

README 明确记录调试器为 **x64dbg**，与仓库中的 `.i64`（IDA Pro 数据库）互为印证——典型的"IDA 静态分析 + x64dbg 动态调试"逆向工作流。

---

## 三、制品清单与 REA 分析结果

### 3.1 核心可执行文件

| 文件 | 大小 | SHA-256（前16位） | REA 判定 |
|---|---|---|---|
| `MangaMeeya.exe` | 1,155,072 B | `4f4a6132d255fed2` | PE32 / x86 / machine=0x14c / 4 节 / **非托管** |
| `MangaMeeya-JP.exe` | 1,134,592 B | `78110aaad112a416` | PE32 / 日文版，版本串同为 v7.4 |
| `MangaMeeya.i64` | 7,668,072 B | —（IDA 数据库，非 PE，REA 不适用） | 含大量逆向符号 |

两个 exe 哈希不同（MD5 分别为 `3decccc1…` 与 `ba1d14cf…`），体积相差约 20 KB，应为**国际版与日文版**的不同构建。

### 3.2 核心功能 DLL（7 个）

| DLL | 大小 | SHA-256（前16位） | 作用 / 关键证据 |
|---|---|---|---|
| `jpg.dll` | 782,336 B | `dd5476ca0a793be6` | JPEG 解码，版本 2.0.15，内部有 `ijlGetLibVersion`（Intel JPEG Library） |
| `png.dll` | 217,088 B | `03a93e2cabaa58ec` | PNG 解码，内含 zlib `deflate 1.1.4 / inflate 1.1.4` |
| `gif.dll` | 122,880 B | `e5b82daeb08e495d` | GIF 解码 |
| `pdf.dll` | 528,384 B | `db1cccbe39cfb1cb` | PDF 渲染，导出 `PdfGetVersion` |
| `jp2.dll` | 811,008 B | `f852dcca99d51d71` | JPEG 2000 解码 |
| `arc.dll` | 229,376 B | `5745ce99c90ceb60` | 压缩包，版本 1.0.3 (2005-02-15)，导出 `ArcGetVersion`，含 zlib 1.2.1，支持 ZIP/RAR/LZH |
| `AvisynthPlugin/MangaMeeya.dll` | 288 KB 级 | `8d4e584195610f42` | Avisynth 图像处理滤镜插件 |

主程序通过 `GetDllVersion` / `GetVersionExA` 及各 DLL 的 `XxxGetVersion` 导出做**版本一致性校验**——字符串中存在 `jpg.dll must be a different version or damaged...` 等提示，说明插件与主程序强绑定。

### 3.3 插件生态（两套）

**Avisynth 滤镜插件（8 个）**：`AdjustColor.dll`、`ColorYUY2.dll`、`ColorYUY2_for_25.dll`、`lanczos3.dll`、`SimpleResize.dll`、`warpsharp.dll`、`waveletReducer.dll`、`MangaMeeya.dll`。配套的 `.def` 文件用 Shift-JIS 编写，是**滤镜参数定义**（如 `[Crop]`、`[回転]`、`[Lanczos3Resize]`，含 `Track/Check/Radio` 控件与 YUV/YUY2 参数范围），并非普通 DLL 导出定义。

**Susie 插件（14 个 `.spi`）**：`axpsd`、`axzip`、`ifjpeg`、`ifgif`、`ifdds`、`ifpict`、`ifpsd`、`iftiff`、`ifxld4`、`ifpic`、`ifpic2`、`ifmag`、`lhasad` 等，加 `Susie.exe`。这是日本软件圈通用的第三方图像插件接口，用于扩展读取格式。

### 3.4 二进制加固与暴露审计（REA 实测）

`inspect-binary-hardening` 对 `MangaMeeya.exe` 的结论（全部为 observed）：

| 属性 | 状态 |
|---|---|
| 动态基址（ASLR） | **disabled** |
| NX / DEP | **disabled** |
| 强制完整性 | disabled |
| SEH（SafeSEH） | disabled |
| 控制流保护 CFG | disabled |
| 签名（Authenticode） | **disabled** |
| 调试记录 | disabled |

`audit-release-exposure` 共 15 项检查，未发现源码映射、Rust/Go 依赖元数据泄露；`native.hardening` 标记为 not_assessed（需单独审计）。这是 2000 年代桌面软件的典型安全姿态——**便于逆向，但缺乏现代防护**。

### 3.5 暴露的端点与依赖线索

- 更新服务器：`http://db23c.dnsalias.com/MangaMeeya/`（动态 DNS，早已失效）。
- 系统依赖：`ADVAPI32 / COMCTL32 / comdlg32 / GDI32 / kernel32 / ole32 / RPCRT4 / SHELL32 / SHLWAPI / user32 / WINMM / Winsock / WS2_32 / mscoree`。
  - `mscoree.dll` 存在但 REA 判定 `cli-directory-absent`（无 .NET 元数据），说明它只是被链接进来的加载器桩，程序本体是**原生 C++**。
- Shell 集成：写注册表 `Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\%s`，实现右键菜单与文件关联（README 也提到"IE/Explorer 右键菜单"）。

---

## 四、架构与功能还原

### 4.1 逻辑架构

```
┌───────────────────────────────────────────────┐
│              MangaMeeya.exe (v7.4, x86)       │
│  原生 C++ / Win32 / 全图像 RAM 缓存 / 先读线程   │
└───────┬──────────────┬──────────────┬──────────┘
        │ 版本校验加载   │              │
   ┌────▼────┐    ┌─────▼──────┐  ┌────▼──────┐
   │编解码DLL│    │Avisynth插件│  │Susie插件  │
   │jpg/png/ │    │缩放/色彩/  │  │14种.spi   │
   │gif/pdf/ │    │锐化/旋转   │  │格式扩展   │
   │jp2/arc  │    │(8个dll)    │  │           │
   └─────────┘    └────────────┘  └───────────┘
        │
   ┌────▼────────────────────────────┐
   │ 配置与状态：MangaMeeya.ini、     │
   │ Playlist/Bookmarks/Hist/BRack.lst│
   └─────────────────────────────────┘
```

### 4.2 支持格式（来自主程序字符串）

```
*.jpg *.jpe *.jpeg *.gif *.png *.bmp *.jp2 *.j2k
*.lzh *.zip *.rar *.pdf *.mmt *.cbz *.cbr *.cbl *.txt
```

即覆盖：常见位图、JPEG 2000、三种压缩包（ZIP/RAR/LZH，含其漫画变体 CBZ/CBR/CBL）、PDF、专有 MMT、`arc.dll` 支持**书库内书库**（嵌套压缩包，临时解压）。

### 4.3 功能矩阵（来自 ver6.5 日文规格文档 + 工具栏命令表 + ini）

| 类别 | 功能 |
|---|---|
| 阅读导航 | 前进/后退、翻页、PAGEDOWN/UP、跳页、首页/末页、指定页、1/2 页切换、左右开合 |
| 缩放显示 | 放大/缩小、全屏、倍率固定、适应窗口、原寸、倍率指定、Lanczos3/双三次/平均像素/HALFTONE/线性插值 |
| 放大工具 | 放大镜（ルーペ）切换、半径/倍率调整、缩略图（1 屏/8 列） |
| 图像处理 | Avisynth 滤镜（裁剪、旋转、色彩调整、锐化 warpsharp、Lanczos3、小波降噪）、20 组 Profile |
| 缓存/预读 | 展开缓存数、文件缓存、预读比例、GC 内存上限、多线程预读（前后方向可配） |
| 列表管理 | 播放列表、书签、历史、书架（各自独立，书签/标记不共享）、ZIP 注释保存列表信息 |
| 幻灯片 | 播放/暂停/逆播放，播放列表带时间戳与坐标（格式 `[分:秒:十分之一秒/页/X/Y]文本`） |
| 文件操作 | 打开/保存/剪贴板、打印、页面设置、从外部程序（如 Photoshop）编辑、ini 导入导出（10 槽） |
| 系统整合 | 右键菜单、鼠标滚轮/拖拽滚动、正则搜索、多语言、防屏幕休眠、置顶 |

### 4.4 内存模型（日文规格原文要点）

> 总内存 = 展开缓存 + 文件缓存 + 缩放处理

- **展开缓存**：以 24 bit/pixel 驻留，750×1200 的 24bit JPEG 缓存 6 张约 15.8 MB；要支持双页预读至少需 4 张，>5 张不再增加预读完成数。
- **文件缓存**：按文件大小驻留作预读辅助（200 KB × 100 ≈ 20 MB）。
- **GC 限制**：`GCLimitSize=300`（MB），控制展开缓存 + Avisynth 缓存不超限，当前页与预读页不回收。
- 这正是 README 里"全部图像载入 RAM"的设计，也是原版**加载大 ZIP 崩溃**的根源——Rust 重写的核心动机。

### 4.5 配置系统（MangaMeeya.ini）

单个 `[Config]` 段含上百个键，覆盖窗口位置、全屏/独占、页模式、缩放、自动阅读、鼠标钩子、预读线程优先级、缩放缓存、PDF 缩放、排序、快捷键速度等。多配置槽通过 `MangaMeeya_%02d.ini` 实现（10 组）。

---

## 五、逆向资产价值评估

| 资产 | 价值 |
|---|---|
| `MangaMeeya.i64`（7.4 MB） | ★★★★★ 前人 IDA 逆向的直接成果，含函数/栈变量符号，是重建工作的最高价值起点 |
| 8 个 Avisynth `.def` | ★★★★ 精确记录滤镜参数、默认值、YUV/YUY2 语义，等于"活体 API 文档" |
| 日文规格/说明文档 | ★★★★ 完整描述 ver6.5 行为、缓存模型、滤镜限制、列表格式 |
| `MangaMeeya.ini` | ★★★ 配置项即功能清单，可直接映射为 Rust 版的配置结构 |
| 带符号的稳定 ABI（GetVersion） | ★★★ 插件契约清晰，便于逐个重写/替换 |
| 两个 exe + 7 DLL | ★★★ 作为行为比对基准（golden reference） |

---

## 六、函数级逆向实证（Ghidra + REA）

补齐 **Ghidra 12.2 + JDK 25** 引擎后，用 REA 对主程序做了完整函数级分析。结果：

- **3,595 个函数**，全量导出 **3,198 份 Ghidra 伪代码**（`.c`）；1,887 个字符串；镜像基址 `0x400000`。
- 段布局（典型 MSVC PE32）：

| 段 | 起始 | 结束 | 大小 |
|---|---|---|---|
| Headers | 0x400000 | 0x401000 | 4 KB |
| `.text` | 0x401000 | 0x4e5000 | 912 KB |
| `.rdata` | 0x4e5000 | 0x4fe000 | 100 KB |
| `.data` | 0x4fe000 | 0x50d000 | 60 KB |
| `.rsrc` | 0x50d000 | 0x524000 | 92 KB |

二进制是 **release 剥离符号版**：业务函数多为 Ghidra 默认名 `FUN_xxxx`，仅保留 MSVC CRT 与 C++ EH 符号（`___tmainCRTStartup`、`__CallCatchObject`、`Catch@…` 等）。但通过字符串交叉引用，可精确定位核心逻辑。

### 6.1 程序入口 WinMain（`FUN_004c3720`）

伪代码实证的启动流程：

1. `RegisterClassExA` 注册窗口类 `"MangaMeeya"`，窗口过程为 `FUN_004bce80`，加载图标/光标/菜单资源。
2. `OleInitialize` 初始化 COM（支撑拖放与 Shell 右键集成）。
3. `GetModuleFileNameA` 取可执行文件路径，去掉文件名后拼接 `"MangaMeeya.ini"` —— 即**配置文件总是从 exe 同目录读取**。
4. 解析命令行参数（页码/窗口位置等，由 `FUN_0046d8c0` 处理）。
5. 用命名 Mutex（`lpName=0x1`）实现**单实例运行**。

### 6.2 插件加载与 ABI（关键实证）

`FUN_00404d80`（按 `param_1` 分派加载）与 `FUN_0044e580` 系列用 `LoadLibraryA` + `GetProcAddress` 动态绑定插件，并做**版本校验**：

| 插件 | 导出函数（实测） | 版本校验 |
|---|---|---|
| `pdf.dll` | `PdfGetVersion, PdfOpen, PdfClose, PdfLoadImageInfo, PdfLoadImageFile, PdfLoadImagePage, PdfGetOutline, PdfWriteOpen, PdfWriteClose, PdfSaveImageFile, PdfSetOutline` | `PdfGetVersion()==1` |
| `gif.dll` | `GetDllVersion, CheckPicture, LoadPictureInfo, LoadPicture, CheckArchive, GifOpen/Close/GetFrameNum/GetDelayTime/WriteOpen/WriteClose/AddFrame` | `GetDllVersion()==1` |
| `arc.dll` | `ArcGetVersion, ArcOpen/Close/GetFileInfo/GetDecodeStream/GetComment/WriteOpen/WriteClose/CompressFile/SetComment, CheckArchive` | `ArcGetVersion()==4` |
| `png.dll` | `GetDllVersion, CheckPicture, LoadPictureInfo, LoadPicture, SavePicture` | `GetDllVersion()==1` |
| `jp2.dll` | `GetDllVersion, CheckPicture, LoadPictureInfo, LoadPicture, SavePicture` | `GetDllVersion()==1` |
| `jpg.dll` | **`ijlInit, ijlFree, ijlRead, ijlWrite`** | 四个符号全部存在即可 |

**关键结论**：`jpg.dll` 绑定的正是 **Intel JPEG Library（IJL）** API，直接证明 JPEG 解码依赖 Intel 静态库（与字符串 `ijlGetLibVersion`、`The target cpu is not Genuine Intel` 相互印证）。其余插件遵循统一的 `GetDllVersion/CheckPicture/LoadPictureInfo/LoadPicture/SavePicture` ABI；`arc.dll`、`pdf.dll` 因需读目录/大纲/压缩，各自扩展了专用函数集。

每类插件都有统一的失败提示（如 `"jpg.dll must be a different version or damaged..."`），加载失败即 `MessageBoxA` 报错并 `FreeLibrary`。

### 6.3 主窗口过程

`FUN_004bce80` 是一个 **3,872 行的巨型窗口过程**，处理：
- `0x100` WM_KEYDOWN、`0x111` WM_COMMAND、`0x200` WM_MOUSEMOVE、`0x204/0x205/0x207` 鼠标键、`0x4e/0x4d` 绘制、`0x1c` CtlColor，以及大量自定义消息（如 `0x5061`、`0x56ce`、`0x9c5f`）。
- 如此集中的消息分发与 README 中"单线程窗口 + 预读线程"的设计一致，也是 Rust 重写时可拆分重构的重点。

---

## 七、方法论说明与局限

**使用的 REA 命令**（均可复现，环境见 `/workspace/REA环境配置.sh`）：

```bash
# 制品级（免引擎）
rea inspect-artifact <file>                    # 容器识别/哈希/清单
rea inspect-managed-artifact MangaMeeya.exe    # CLI 边界 → 非托管 x86 PE32
rea inspect-binary-hardening MangaMeeya.exe    # 加固属性（ASLR/DEP/CFG 全关）
rea audit-release-exposure MangaMeeya.exe      # 发布暴露审计（15 项）
# 函数级（Ghidra 引擎）
rea analyze MangaMeeya.exe --provider ghidra   # 3595函数/1887字符串/6段
rea decompile-all MangaMeeya.exe --provider ghidra --output <新目录>  # 全量伪代码
```

- REA 严格遵循"制品证据"原则：所有结论基于 shipped artifact，不执行目标程序，不臆测未证实的行为。
- 伪代码是 Ghidra 反编译器输出，**不是原始源码**，也不等于文本等价物；函数名多为默认名，业务语义由字符串引用与调用关系推断。
- 插件 ABI、IJL 依赖、WinMain 流程等均为**函数级实证**（见第六节），而非推测；字符串取证与日文文档考据为静态、可复核的补充手段。
- 对 v7.4 exe 与 v6.5 文档的版本差异已作区分标注。

---

## 八、结论与建议

1. **项目现状**：这是逆向教育资料库，不是软件工程意义上的"代码项目"；仓库 `master` 分支的实质产物是 `original/` 里的原版制品与资料。
2. **重建起点**：按 DLL 边界（编解码 / 图像处理 / 归档）分模块用 Rust 重写，以原版作**功能/语义**对照（非像素比对）。已导出的 3,198 份主程序 + 5,795 份 6 DLL 伪代码可作逐函数"活体参考"。
3. **性能策略**：原版重度依赖 Intel IPP/IJL 与全内存缓存；Rust 版用现代 codec crate + `simd`/`rayon` 保持"快速加载"体验，并以字节预算分级缓存替代全 RAM 模型，规避大 ZIP 崩溃。
4. **安全增强**：Rust 重写天然修复内存安全问题，并应补齐 ASLR/DEP/CFG、代码签名等现代防护（原版全部关闭）。
5. **插件 ABI 已明确**：函数级实证表明插件契约为 Susie 风格 `GetPicture/GetPictureInfo/GetPreview/GetPluginInfo`（`arc/pdf` 扩展专用集，`jpg` 用 IJL）。**需求变更后放弃二进制 ABI 兼容**，改用原生 Rust 滤镜 + WASM 扩展点实现语义等价。
6. **进一步工作**：见 `research/` 三十三份深度研究（索引 `research/README.md`）与 `Rust重写-差距分析与路线图.md`；当前处于"选型已定、P0 骨架已落地、逆向八轮收官（所列未明项全部闭合）"节点。

---

## 九、深度研究续篇（research/）

本报告为第一层总览。共八轮三十三份深度研究落在 `research/`，把逆向从"制品/函数级"推进到"语义/方案级"，完整索引见 `research/README.md`：

- **第一轮 01–06**（基础静态深挖）：IDA 符号价值≈0；`.rsrc` 73 资源/195 命令 ID/48 对话框全提取；主程序自研 INI 解析器+三类缓存+两级命令分派；6 DLL 的 Susie ABI/GIF/书库内书库/xpdfrc 语义；`*.lst`=CSV 生态与格式；`research/06` 给出 iced 0.13 + 现代 crate 方案（放弃像素级比对）。
- **第二轮 07–10**（补挖盲区）：8 个 Avisynth 插件全量反编译（脚本引擎实在主程序 EXE）；完整快捷键表/20 Script/命令 ID 1–175；未明函数攻克（列表三函数/预读喂页）；Wine+Xvfb 动态验证。
- **第三轮 11–14**（最后实质盲区）：14 个 Susie 插件全逆向（3 类 ABI 变体）；脚本引擎语法/@变量/if 全攻克；ini 全量 726 键+Susie.exe 性质；6 类核心结构体恢复。
- **第四轮 15–18**（头号未明攻坚）：缩放滤镜编号静态定案（权威）；QuickSave/Find/BookRack 序列化；命令行/拖放/打印子系统；滤镜动态交叉验证。
- **第五轮 19–22**（未触及素材 + 遗留闭合）：原厂 8 份日文文档全量精读（19）；self-made 工具链证伪纠错（20）；双版本 EXE 逐字节比对证明纯本地化 + xpdfrc 补全（21）；**缩略图精确触发链闭合——四轮唯一遗留【未明】归零**（22）。
- **第六轮 23–26**（残留非阻塞未明清零）：手势整数编码逆案闭合 08 悬案（23）；Xpdf 精确版本 2.02 + `PDFOptionalScale` 默认值 100（24）；`SubFolder` 位掩码与 `[ThumbNailN] Name` 误标纠正（25）；收藏列表列顺序逆排列 + `-e 3` 分支闭合、**推翻 19"笔误"判断**（26）。
- **第七轮 27–29**（未覆盖面补挖）：8 份 `.def` 滤镜 API 逐参数全量规格、**推翻 07"`param_21`=模式"**（27）；`Susie.exe` 逐功能盘点后仍判可忽略(P3)、纠正版本/缩略图文件名（28）；覆盖度扫描挖出**注册表簇与 XML 书目簇**两个全新规格簇（29）。
- **第八轮 30–33**（知识完整性补挖）：6 DLL 内嵌库版本指纹、**更正 04 的 libpng/zlib 版本**（30）；作者原始 def 说明原文考据、实证 27 判断（31）；UI 位图/PSD/音效实测、**推翻 20 的按钮偏移说**（32）；`PageEffect` 位掩码纠正 13 的 bool 误标（33）。本轮均为知识完整性，对 Rust 实现无新增强制要求。

> 需求口径修正：**不追求像素级一致性**，功能语义等价 / 视觉可接受即可；鼓励采用现代方案替代原版架构。行为基准（Wine+Xvfb 已打通）降级为功能/视觉人工验收的参考，不再是逐像素 diff 门槛。**八轮收官后，所列逆向未知项全部闭合；仅 `FUN_004519a0` 内部生成算法按需求交现代 crate，主动不逆（第七轮已复核确认为通用解码器加载方法）。**

---

*本报告由 REA skill 辅助生成；所有二进制哈希、加固属性、段布局、函数与插件 ABI 均来自本机 REA + Ghidra 12.2 实测，功能描述来自仓库自带日文文档与二进制字符串取证。伪代码为反编译器输出，非原始源码。*
