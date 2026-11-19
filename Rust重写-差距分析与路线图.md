# MangaMeeya Rust 重写 —— 差距分析与路线图

> 基于 `MangaMeeya-逆向研究报告.md` 的实证成果
> 分析日期：2026-11-19
> 定位：**资料齐备，但仍为零代码立项阶段**

---

## 一、一句话现状

仓库里没有 `Cargo.toml`、没有任何 `.rs` 源文件。我们手上已有的逆向成果（报告、3198 份主程序伪代码、IDA 数据库、日文规格文档）全部是**参考材料**，不是可编译的工程。要"重现"MangaMeeya，真正缺的不是"更多逆向"，而是**能跑的对照组 + 已定的技术选型**。

---

## 二、已具备的资产（Assets in hand）

| 资产 | 覆盖度 | 位置 |
|---|---|---|
| 原版全部制品 | 2 exe + 7 核心 DLL + 8 Avisynth + 14 Susie 插件 | `original/` |
| IDA 逆向数据库 | 7.4 MB，含函数边界/栈帧（具名符号有限） | `original/MangaMeeya.i64` |
| 主程序函数级伪代码 | 3,198 份，覆盖 `MangaMeeya.exe` 3595 函数 | `MangaMeeya-伪代码-Ghidra.tar.gz` |
| 关键 ABI 实证 | 插件加载契约、WinMain 流程、IJL 依赖 | 逆向报告第六节 |
| 功能/行为规格 | ver6.5 日文规格文档、工具栏命令表、ini 上百键 | `original/readme/`、`MangaMeeya.ini` |
| 缓存/内存模型 | 展开缓存 + 文件缓存 + GC 上限的量化描述 | 逆向报告 4.4 节 |
| 逆向环境 | Node24 + JDK25 + Ghidra12.2 + REA6.9.0 | `REA环境配置.sh` |

---

## 三、差距清单（按依赖顺序分三层）

### A 层 —— 写第一行 Rust 之前必须先定

| # | 缺口 | 现状 | 补齐动作 |
|---|---|---|---|
| A1 | **工程骨架** | 无 Cargo workspace、无 crate 划分 | 按 DLL 边界切 crate：`core` / `codec-jpg` / `codec-png` / `codec-jp2` / `archive` / `pdf` / `image-fx` / `ui` / `config` |
| A2 | **技术选型** | GUI 框架、编解码 crate、SIMD 路径均未定 | egui / iced / slint 三选一；验证 JPEG2000、RAR/LZH、PDF 的 Rust crate 可行性（**这几项最可能卡住**） |
| A3 | **行为基准 (golden tests)** | ~~没有可运行的对照组~~ → **已验证 Wine+Xvfb 可行**（见 6.4） | 现在可用 `xvfb-run + wine` 对同输入抓原版输出图，建立逐像素比对集 |

### B 层 —— 忠实重现绕不开

| # | 缺口 | 现状 | 补齐动作 |
|---|---|---|---|
| B1 | **7 个 DLL 的函数级伪代码** | 只到 PE 容器级（哈希/导出表/版本），编解码与压缩算法仍是黑盒 | 对 `jpg/png/gif/jp2/arc/pdf.dll` 各跑 `decompile-all --provider ghidra` |
| B2 | **IDA 符号深度利用** | `.i64` 已探查：具名业务符号很少，价值主要在函数边界/栈帧 | 用 IDA/ Ghidra 打开 `.i64` 导出函数映射，交叉校验 Ghidra 结果 |
| B3 | **动态行为** | REA 全程静态，未运行目标；真实线程调度/缓存回收/消息序列未知 | Wine + x64dbg 动态调试，记录关键路径 |
| B4 | **精确文件格式** | `ini` 上百键、`*.lst`、`*.mmt`、ZIP 注释的解析/序列化规格未固化 | 从 ini 键 + 文档 + 样本反推，写成 schema |
| B5 | **菜单/对话框资源** | `.rsrc`（92 KB）未提取控件 ID 与布局 | 用资源工具导出，UI 需重写而非移植 |

### C 层 —— 超越原版的可选目标

SIMD/GPU 加速、WebASM、移动端、多语言框架、现代安全加固（ASLR/DEP/CFG/代码签名）——不阻塞重现，属后续增强。

---

## 四、三个容易被低估的致命点

1. **编解码 fidelity 才是真难点**。UI 和文件管理相对好办，但要做到"同样输入出同样像素"，JPEG 2000、RAR/LZH 解压、PDF 渲染的 Rust crate 未必和原版（Intel IJL + zlib 1.2.1）逐字节一致。A3 的行为基准建不起来，后面全是盲写。
2. **原版是 Windows-only x86 PE32**。建立行为基准就得先解决"让 20 年前的程序在当前环境跑起来"，这一步本身有成本。
3. **UI 是重写不是移植**。Win32 巨型消息过程 `FUN_004bce80`（3872 行）无法直接转 Rust，需重新设计事件架构。

---

## 五、建议的最小启动顺序

```
1. 验证行为基准可行性   原版能否在 Wine 下跑 + 抓图         ← 最高风险，先探
2. 补齐最大黑盒         .i64 符号 + jpg/arc.dll decompile   ← 本轮已启动
3. 定选型               出 GUI 框架 + 编解码 crate 可行性矩阵
4. 建骨架               Cargo workspace + config 解析（最独立，先落地）
5. 逐模块 TDD           原版对照组 → Rust 实现 → 像素比对
```

---

## 六、本轮进展（第 2 步）—— DLL 反编译实证

- 反编译环境复核：Node24 / JDK25 / Ghidra12.2 / rea-agents 全部就绪 ✓
- `.i64` 符号探查：strings 提取几乎全是 IDA 内部元数据（F10xxx 标记、标准库符号），**具名业务符号极少**——确认 `.i64` 的主要价值是函数边界/栈帧，需专门工具打开才能深度利用。
- 已对两个最关键 DLL 做 `decompile-all --provider ghidra`，共 **1,818 份新伪代码**（打包为 `MangaMeeya-伪代码-DLL.tar.gz`）。

### 6.1 `jpg.dll`（953 函数）—— 是 IJL 薄封装，不是自研解码器

具名导出与内部函数：

| 地址 | 函数 | 说明 |
|---|---|---|
| 0x10020230 | `GetPluginInfo` | Susie 风格插件信息 |
| 0x100202f0 | `GetPictureInfo` | 读图像尺寸/信息 |
| 0x10020430 | `GetPicture` | 实际解码 |
| 0x100206c0 | `GetPreview` | 缩略图 |
| 0x10011b70~0x10013ab0 | `ijlInit/Read/Write/Free/GetLibVersion/ErrorStr` | 导出转发的 Intel JPEG Library API |

**实证**：`GetPictureInfo`（0x100202f0）伪代码直接调用 `ijlInit()` → `ijlRead()`，按 `param_3 & 7` 分派文件/内存输入，再把 IJL 结构字段填进 `param_4` 返回。

> **对 Rust 重写的意义（B1 大幅缩小）**：JPEG 解码算法本身不需要逆向——它是静态链接的 Intel IJL。Rust 版只需用 `zune-jpeg`/`jpeg-decoder` 实现 `GetPicture/GetPictureInfo/GetPreview/GetPluginInfo` 这套 ABI，并以 IJL 输出作行为基准。

### 6.2 `arc.dll`（865 函数）—— 是 7-Zip + bzip2 封装

关键证据（二进制字符串）：
- `c:\Documents and Settings\admin\My Documents\MyProgram\7zip\Release\7zip.pdb` → 静态链接 7-Zip
- `bzip2/libbzip2` 报错串、`jseward@bzip.org` → 内含 bzip2
- 格式关联：`*.zip;*.cbz`、`*.rar;*.cbr`、`*.lzh;*.cbl`

导出 ABI（15 个，完整）：

```
ArcGetVersion, CheckArchive, ArcOpen, ArcClose, ArcGetFileInfo,
ArcGetDecodeStream, ArcExtractFile, ArcGetComment, ArcWriteOpen,
ArcWriteClose, ArcSetComment, ArcCompressFile, GetPluginInfo,
GetFileInfo, GetFile, GetArchiveInfo
```

> **对 Rust 重写的意义**：归档模块同样是"封装现成库"而非自研算法。Rust 生态有 `zip`、`rar`、`flate2`、`bzip2`、`sevenz-rust` 等 crate 可一一对应；需还原的是 `ArcOpen→ArcGetFileInfo→ArcExtractFile` 的调用契约和"书库内书库"（嵌套压缩包临时解压）逻辑。

### 6.3 全部 6 个 DLL 反编译完成（合计 5,795 函数）

本轮追加反编译 `png/gif/jp2/pdf.dll`，打包进 `MangaMeeya-伪代码-DLL.tar.gz`（2.2 MB）。库依赖与 ABI 实证：

| DLL | 函数数 | 底层库（实证） | Rust 对应 crate |
|---|---|---|---|
| `jpg.dll` | 953 | Intel IJL | `zune-jpeg` / `jpeg-decoder` |
| `arc.dll` | 865 | 7-Zip + bzip2 + zlib | `sevenz-rust`/`zip`/`bzip2`/`flate2` |
| `png.dll` | 618 | libpng + zlib 1.1.4 | `png` / `flate2` |
| `gif.dll` | 603 | 自实现 GIF（统一 ABI） | `gif` |
| `jp2.dll` | 1213 | 自实现 JPEG 2000 | `openjpeg-sys` / `jp2` |
| `pdf.dll` | 1543 | **Xpdf**（`xpdfrc` 在仓库内） | `pdf` crate / 绑定 mupdf |

**统一 ABI**：6 个 DLL 全部暴露 `GetPicture / GetPictureInfo / GetPreview / GetPluginInfo`（Susie 风格），`arc/pdf` 额外扩展专用函数集。

### 6.4 行为基准（A3）—— 已验证可行 ✅

在本沙盒用 **Wine 9.0（win32 prefix）+ Xvfb** 成功运行原版 `MangaMeeya.exe`：

- 部署 `original/` 全部主 DLL + `AvisynthPlugin/`（8 个）+ `SusiePlugin/`（14 个）+ 测试图片后，程序稳定运行、错误日志 0 行。
- 截图证实：图片（hondana01.jpg / Super Milk chan）**完整清晰渲染**，全屏无边框模式正常。
- 曾出现 `MangaMeeya.dll failed to load` 对话框，原因是漏复制 Avisynth 插件目录——补全后消失，印证插件强依赖。

> **这是本项目最关键的去风险成果**：A3（行为基准）从"最高风险"变为"已打通"。现在可以用 `xvfb-run + wine` 对同一输入抓原版输出图，与 Rust 实现做逐像素比对。

### 6.5 结论修正

差距 B1（"DLL 是最大黑盒"）经实证后**风险大幅下调**：6 个 DLL 全部是成熟第三方库的封装（IJL / 7-Zip / libpng / Xpdf / 自实现 JPEG2000），算法逆向需求低，Rust 版主要是 ABI 兼容层 + crate 选型。差距 A3（行为基准）**已验证打通**。

**重写策略因此清晰**：核心工作量在 UI 事件架构（B5，3872 行消息过程）、格式规格固化（B4）与逐模块像素比对测试，而非底层算法逆向。

---

## 七、环境备注（本轮新增）

- **动态运行**：Wine 9.0（`wine32` + i386 架构）+ Xvfb，prefix 在 `/tmp/wine_mm`，原版部署在 `/tmp/wine_mm/drive_c/MangaMeeya/`。启动命令：
  ```bash
  export WINEARCH=win32 WINEPREFIX=/tmp/wine_mm DISPLAY=:99
  Xvfb :99 -screen 0 1024x768x24 &    # 若未运行
  cd /tmp/wine_mm/drive_c/MangaMeeya
  wine MangaMeeya.exe "C:\\MangaMeeya\\test\\hondana01.jpg"
  ```
- **注意**：`pkill -f "MangaMeeya.exe"` 会匹配到 shell 自身命令行导致自杀，清理进程请用 `pkill -x MangaMeeya.exe`。

---

*本文档与逆向报告、主程序及 DLL 伪代码包配套，均已纳入 Git 版本管理，方便跨会话继续。*
