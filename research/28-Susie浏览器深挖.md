# 28 — Susie.exe 插件浏览器深挖（第七轮）

> 任务对象：`original/SusiePlugin/Susie.exe`（667,648 字节，SHA-256 `d02119771123727fdbf388141363ff8c7c3f5a4c3ff5ee7b9e448dec45f6e0a3`）。
> 目标：把 13 报告 §6 的「性质判定」推进到「功能语义穷举」，回答命令行、菜单/快捷键、插件加载机制、独家格式线索，以及对 Rust 重写的真实价值。
> 标注规则：**【实证】**＝反编译/字符串/资源/PE 结构可复核（给出地址、行号或文件偏移）；**【推断】**＝基于实证的合理推论；**【未明】**＝证据不足，不作定论。

---

## 0. 结论速览

| 问题 | 结论 | 标注 |
|---|---|---|
| 是什么 | **MFC 7.1 Unicode 单文件看图器 + .spi 插件宿主**，非加壳、无导出表、无 .NET | 【实证】 |
| 版本 | 版本资源 `0.50.0.9`（alpha9，PE 时间戳 2009-02-02）；`Susie.txt` 首行写 alpha6 是**过期文本** | 【实证】 |
| 命令行 | 仅 `-s`（开放映）、`-s-`（关放映）、`-a`（吞掉、无副作用）、文件参数；无其它开关 | 【实证】 |
| 插件目录 | 注册表 `Plugin\Folder` 配置的目录，**未配置时回退 exe 同目录**；扫 `\*.spi` | 【实证】 |
| ABI 使用 | `GetPluginInfo/IsSupported/GetPictureInfo/GetPicture/GetArchiveInfo/GetFile/ConfigurationDlg` 共 7 个；**不使用 `GetPreview`、`GetFileInfo`** | 【实证】 |
| 独家格式 | 无新增图像格式；自带 2 个内置加载器（BMP、`*.sue2;*.sue` 缩略图）。14 个 .spi 与 MangaMeeya 共用同一套 | 【实证】 |
| Rust 价值 | **本体仍可忽略（P3）**，但缩略图 `.sue2`（SQLite+JPEG BLOB）与插件「4 态加载模式」是此前未记录的语义，仅在追求兼容时才有意义 | 【实证】+【推断】 |

> 与 08 §6.1 / 13 §6.5 的关系：判定不变（无需兼容 Susie.exe），本篇把「为什么可以忽略」从「性质判断」升级为**逐项功能盘点后的排除**，并纠正 13 §6.4 关于缩略图文件名的记录（见 §6.2）。

---

## 1. 研究方法与证据来源

- **【实证】** `file` / `objdump -x` / `pefile` 直接读取 PE 头、节表、导入表、资源树、版本资源、CodeView 区。
- **【实证】** `strings -a -t x`（ASCII）与 `strings -a -e l -t x`（UTF-16LE）全量导出，按偏移聚类分析。
- **【实证】** REA 6.9.0 + Ghidra 12.2：`analyze Susie.exe --provider ghidra` → evidence `ev_f29e62d46f58e8e5455242ada9bf153f55ec392c78eef0e7cfc913c3632fea7d`；6 段、3,688 函数、1,369 定义字符串。全量伪代码产物 `/tmp/susie_decomp/functions/`（2,821 个 `.c`，上一轮生成仍可用），本篇逐函数精读。
- **【实证】** 自写 Python 解析器解 `RT_MENU`（classic MENU 模板）与 `RT_STRING`（16 项/块、长度前缀 UTF-16），输出 `/tmp/susie-menus.txt`（440 行）。
- **【实证】** 对照 MangaMeeya 主程序反编译 `/workspace/research/r5-work/decomp-main/decomp/functions/`（3,198 个 `.c`）与 11/13/22 报告。
- 口径：**Ghidra 伪代码不是原始源码**；函数名均为 `FUN_00xxxxxx` 自动名，本篇引用格式 `0x41e500.c:125` 指上述伪代码文件行号。

---

## 2. 基本盘：编译器、加壳、版本、导入面

### 2.1 PE 与工具链

| 项 | 值 | 标注 |
|---|---|---|
| 类型 | PE32 GUI Intel 80386，4 节（`.text/.rdata/.data/.rsrc`） | 【实证】`file` |
| 链接器 | MSVC linker **7.10** → Visual Studio .NET 2003 系 | 【实证】`MajorLinkerVersion=7,Minor=10` |
| 入口 | `0x004739f8`（CRT `entry`，内部 `__wgetmainargs`/`__set_app_type(2)`） | 【实证】`objdump -x`、`0x4739f8` 反编译 |
| 映像基址 | `0x400000`；`SizeOfImage=0xa4000` | 【实证】 |
| 时间戳 | `0x4b992d8f` = 2009-02-02 22:01:27 | 【实证】 |
| 导出表 | **空**（`Export Directory 0/0`）→ 不是 DLL，不对外导出 Susie ABI | 【实证】 |
| 重定位/异常/TLS/延迟导入/CLR | 全部为空 | 【实证】 |
| 调试目录 | RSDS，`s:\Dvlp\Susie2\Release\Susie2.pdb`，GUID `5d8c9798-0853-44b7-9e01-b4f884054ad1`，age 22(0x16) | 【实证】偏移 `0x87728` |
| 清单 | `assemblyIdentity name="Takechin.Susie2"` + Common-Controls 6.0 依赖 | 【实证】`RT_MANIFEST` 全文 |
| 加壳 | **未加壳**：节名正常、导入表完整、有 CodeView、资源可直接解析、代码为常规 MSVC 序言/SEH | 【实证】 |

**版本资源**（`RT_VERSION` 728 字节，lang 1041）逐项读出：
`CompanyName=Takechin`、`FileDescription=Graphic Viewer SUSIE`、`FileVersion=0, 50, 0, 9`、`ProductVersion=0, 50, 0, 9`、`InternalName=Susie`、`OriginalFilename=Susie.exe`、`LegalCopyright=(C) Takechin. All rights reserved.`、`Translation=0409/0411`（实际仅 0411 资源）。
VS_FIXEDFILEINFO 的 `dwFileVersionMS/LS` 与 `dwProductVersionMS/LS` 均为 `0.50.0.9`。

> **【实证】纠正**：`Susie.txt:1` 写 `Susie Ver0.50 alpha6`，但更新履历末尾为 `alpha9 2009/02/03`，版本资源与时间戳都指向 **alpha9**。文档首行未随版本更新，13 报告 §6.4 未指出这一点。

### 2.2 导入表与功能面

| DLL | 命名导入数 | 能力推断（关键 API） |
|---|---:|---|
| `MFC71U.DLL` | 610（**全部按序号**） | MFC 7.1 **Unicode** 构建；文档/视图框架、CFileDialog、CListCtrl、CTreeCtrl、CArchive 序列化 |
| `MSVCR71.dll` | 58 | `__wgetmainargs`/`_wcmdln`/`_wtoi`/`_wcsicmp`/`towupper` → 宽字符命令行与解析 |
| `KERNEL32.dll` | 78 | `FindFirstFileW/FindNextFileW`（插件/目录枚举）、`LoadLibraryW/A`+`GetProcAddress`+`FreeLibrary`（插件）、`CreateFileW/A`+`ReadFile/WriteFile/LockFileEx`（缩略图库）、`CreateMutexW`/`GlobalAddAtomW`（单实例/跨实例）、`FindFirstChangeNotificationW`（目录监控）、`GetTempPathW` |
| `USER32.dll` | 76 | `CreateAcceleratorTableW/LoadAcceleratorsW`（快捷键定制）、`SetWindowsHookExW`（工具栏跟随鼠标）、`GetKeyNameTextW/MapVirtualKeyW`（键位显示）、`RegisterClipboardFormatW`、`SetTimer`（放映自动播放）、`SendMessageW/PostMessageW` |
| `GDI32.dll` | 19 | `CreateDIBSection`/`StretchDIBits`/`BitBlt`/`CreateFontIndirectW` → 自绘图像与目录 |
| `SHELL32.dll` | 10 | `SHBrowseForFolderW`（插件目录选择）、`DragAcceptFiles/DragQueryFileW`（拖放）、`Shell_NotifyIconW`（托盘）、`SHGetFileInfoW`（图标） |
| `COMCTL32.dll` | 13+1 序号 | `ImageList_*`（缩略图列表、拖拽） |
| `ole32.dll` | 8 | `OleInitialize`/`RegisterDragDrop`/`DoDragDrop`/`OleSetClipboard` → OLE 拖放与剪贴板 |
| `comdlg32.dll` | 1 | `CommDlgExtendedError`（对话框经 MFC 封装） |

- **【实证】导入表无 `ADVAPI32.dll`**：注册表写入全部经 MFC `CWinApp::WriteProfile*` 间接完成（与 13 §6.4 一致）。
- **【实证】导入表无 `sqlite3.dll`、无 `gdiplus.dll`、无 `wininet/urlmon`**：SQLite 静态链接进 exe（§6.2），无网络功能。

### 2.3 资源清单

- **【实证】** `RT_MENU`：**12 个菜单 ID**（132/135/136/137/141/142/143/144/148/149/152/154），多数有 **日文 1041 + 英文 1033 双语**（对应 `Susie.txt` alpha3「英語リソース追加」）。
- **【实证】** `RT_DIALOG`：9 个（9/100/106/107/108/140/147/151/153）。
- **【实证】** `RT_STRING`：块 7/9/33/2049-2054/2056/3602；含错误码 512-527、命令名 32778-32863、放映 32883-32889、Recent files 57616。
- **【实证】** 无 `RT_ACCELERATOR` 资源（类型 9 缺失）→ 快捷键运行时由 `CreateAcceleratorTableW` 构造，印证「キーカスタマイズ」（alpha6）。

---

## 3. 命令行选项穷举

### 3.1 解析器 `FUN_0041e500 @0x41e500`

**【实证】** `InitInstance`（`0x41cfb0.c:86`）在主框架创建后调用 `FUN_0041e500(m_lpCmdLine)`。逐行语义：

- `0x41e500.c:45-55`：跳过空白；到串尾则释放全局 `CMapStringToString` 并返回。
- `0x41e500.c:57-104`：非开关 token（含 `"..."` 或 `'...'` 引号包裹、以及裸 token by `FUN_0041e4c0 @0x41e4c0`）→ 经模块状态虚方法 `+0x90` 打开文件。
- `0x41e500.c:125`：`_C == 0x61`（`-a`）→ `goto LAB_0041e540`，**吞掉该字符，无任何副作用**。
- `0x41e500.c:126-134`：`_C == 0x73`（`-s`）→ 取 `-s` 后的字符 `pwVar4[2]`，若**不是 `-`** 写 `CMapStringToString[L"slideshow"] = L"1"`，否则写 `L"0"`。
- `0x41e500.c:138-140`：单独的 `-` 后跟空白 → `bVar2=false`，后续 token 一律按文件名处理。
- `0x41e500.c:143`：其余未知 `-x` 落入 `FUN_0041e4c0`，**按文件名打开**（不会报错"未知开关"）。

**穷举结果**（源码级穷举，非空想列举）：

| 形式 | 语义 | 标注 |
|---|---|---|
| `-s` | 打开后续文件时进入幻灯片自动放映 | 【实证】`0x41e500.c:126-134` + `Susie.txt` alpha8 |
| `-s-` | 显式关闭放映（写 `"slideshow"="0"`）；末尾残留的 `-` 会被下一轮当文件名尝试打开 | 【实证】主体；残留行为【推断】 |
| `-a` | 仅跳过，无副作用；设计意图（可能是 archive/auto 的占位符） | 【实证】无副作用；意图【未明】 |
| `-` | 切换到「文件名模式」 | 【实证】`0x41e500.c:138-140` |
| `path` / `"path with space"` | 打开文件 | 【实证】`0x41e500.c:57-104` |
| `-x`（其它） | 退化为文件名 | 【实证】`0x41e500.c:143` |

**【实证】** `-s` 的落点：`CMapStringToString` 由 `FUN_0041d620()` 返回，key 还有 `order`/`force`（`0x403340.c:27-37`）；打开文件时 `0x41f160.c:25` 与 `0x41f160.c:28-31` 读取 `slideshow` 并触发放映；文件对话框自定义码 `0x3eb/0x3ec` 分别对应「打开 / 以放映打开」（`0x4133b0.c:89-105`）。

### 3.2 单实例与 IPC 命令

**【实证】** `InitInstance @0x41cfb0`：

```
CreateMutexW(NULL, TRUE, L"Susie2Mutex")            // :33
if (GetLastError()==0xB7 && 命令行非空)              // :34-36
    cmd = L"[cmd(\"" + m_lpCmdLine + L"\")]"         // :38-48
    FUN_0040a620(hwnd, cmd)                          // :49
    return 0                                         // 新实例退出
```

**【实证】** 接收端 `FUN_0041e830 @0x41e830`（字符串 xref：`0x41cff9`/`0x41e8fd` 为 `[cmd("`；`0x41e891` 为 `[open("`）：
- `[open("<path>")]` → 直接调 `+0x90` 打开（`0x41e830.c:36-50`）；
- `[cmd("<cmdline>")]` → 回调同一个 `FUN_0041e500`，故 `-s` 可跨实例转发（`0x41e830.c:51-64`）。

**【未明】** 本 exe 内只找到 `[open("...")]` 的**接收**代码，未找到发送方；可能供外部 DDE/Shell 调用或为遗留路径。

---

## 4. 主窗口、菜单与快捷键

### 4.1 窗口与文档框架

**【实证】** `0x41cfb0.c:62-85`：`OleInitialize` → `CWinApp::InitInstance` → `AfxEnableControlContainer` → `SetRegistryKey(L"Takechin")` → 替换 `m_pszAppName = _wcsdup(L"Susie2")` → `LoadStdProfileSettings(10)`（最近 10 文件）→ `AddDocTemplate(FUN_0040f3f0(...))` → 主框架 `FUN_0041d800` → 虚方法 `+0x13c` 初始化 → 解析命令行。故配置根键为 `HKCU\Software\Takechin\Susie2`【推断，末段由 MFC 用 appName 拼出】。

### 4.2 菜单资源（自写 MENU 模板解析）

| 菜单 ID | 用途 | 代表项（命令 ID） |
|---|---|---|
| 132 | **图像查看器主菜单** | 文件 32778 打开 / 32779 关闭 / 32781 另存 / 32782 设为壁纸 / 32783 设置 / 32785 退出 / 57616 最近文件；编辑 32786 撤销 / 32787 重做 / 32789 复制 / 32792 清空剪贴板；显示 32803-32805 减色 / 32795 原尺寸 / 32810 适应窗口 / 32811-32812 缩放 / 32793-32802 倍率 25%~800% / 32813 平铺 / 32814 比例；图像 32821 翻转 / 32822 镜像 / 32823-32824 旋转 / 32825 连接；放映 32883-32889；文档 32827/32817；窗口 32832-32835；帮助 32838-32839 |
| 141 | **目录（Catalog）主菜单** | 32778 打开 / 32841 放映 / 32842 放映设置 / 32843 发送到 / 32844 建文件夹 / 32845 改名 / 32780 保存 / 32840 更新 / 32846/32863 重建缩略图 / 32847 文件夹树 / 32848-32852 文件过滤 / 32853-32856 排序 |
| 142 | 目录项右键 | 32857 打开 / 32858 以文本打开 / 32859 删除 / 32860 移动 / 32861 复制 |
| 135/136/137/144/148/154 | 最近文件、关闭/退出、倍率、排序、目录、放映结束等弹出菜单 | 见 `/tmp/susie-menus.txt` |
| **149** | **插件右键菜单** | 32869 关于此插件 / 32866 设置 / **32872 不使用 / 32873 A 常时 / 32874 B 按需 / 32875 C 按扩展名** |
| 152 | 快捷键绑定项编辑 | 32893 编辑 / 32894 恢复默认 / 32895 删除 |

**【实证】** 所有菜单文本在 `RT_STRING` 块 2049-2056 中，日英双语一一对应；例如 `32811=ズームイン/Zoom in`、`32863=全サムネール再作成/Rebuild all thumbnails`。
**【实证】** 对话框集合按字符串表可复原为：`Plug-in`（`Plug-in path:` + `SysListView32` 插件列表）、`Key bind`（Command/Key1/Key2）、`Toolbar`（含 "Mouse cursor on the toolbar will follow its move"）、`Slideshow`（`Interval:`）、`Catalog`（Font/BG color/Thumbnail Size/Quality/Scale）、`Progress...`、`Notice`。

### 4.3 默认快捷键表

**【实证】** `.data` 中 `VA 0x48d14c`（文件偏移 `0x8d14c`）起是 **57 条 16 字节记录**：
`[u32 命令ID][u32 ACCEL#1 = fVirt<<16 | fKey][u32 ACCEL#2][u32 scope]`，`scope 1=图像窗口 / 2=目录 / 3=两者`。`fVirt` 位：`FVIRTKEY=0x01, FNOINVERT=0x02, FSHIFT=0x04, FCONTROL=0x08, FALT=0x10`。

有默认绑定的项（其余 41 项留空，可由用户自定义）：

| 命令 | key1 | key2 | scope |
|---|---|---|---|
| Open (32778) | Ctrl+O | — | 3 |
| Close (32779) | Ctrl+C | Esc | 3 |
| Save as (32781) | Ctrl+S | — | 3 |
| Close all (32784) | Alt+Q | — | 3 |
| Exit (32785) | Alt+X | — | 3 |
| Undo (32786) | Ctrl+Z | Alt+Backspace | 3 |
| Redo (32787) | Alt+Z | — | 3 |
| Copy (32789) | Ctrl+- | — | 3 |
| Zoom in / out (32811/32812) | Alt+K / Alt+M | — | 1 |
| Flip / Mirror / CW (32821/32822/32824) | Ctrl+F / Ctrl+M / Ctrl+R | — | 1 |
| Slideshow (32841) | Alt+G | — | 3 |
| Next / Prev (32885/32886) | Space / Backspace | Enter / — | 1 |

**【实证】** 绑定对话框 `FUN_00421990 @0x421990` 以 `LoadStringW(命令ID)` 填 Command 列，读写 `WriteProfileBinary(L"KeyBind", 命令名, ...)`（最多 2 个 ACCEL），恢复默认时 `WriteProfileStringW(L"KeyBind", 命令名, NULL)`（`0x421dd0.c:75-108`）。最终重建两张运行时加速表 `DAT_0048e4e8` / `DAT_0048e4ec`（`0x421dd0.c:110-118`）。

### 4.4 工具栏与可持久化 UI 状态

**【实证】** 文件偏移 `0x7e970` 内嵌一整段工具栏 XML，定义命令名：`open/close/rotatecw/rotateccw/zoomin/zoomout/document/quit/menu/reload/slideshow/mask/order/stepback/pause/play/step/stop/prevpage/nextpage`，并给出 `clasictoolbar.bmp` 的 32×24 图标切片坐标。解析器字符串见 `0x80d40 "XMLParser"`、路径键 `SusieToolbar`（`0x8071c`）、XML 标签 `toolbarset/toolbar/button/img`（`0x80904-0x8098c`）。工具栏位置配置键：`Toolbar\Fixed`、`Toolbar\Relative`、`CardinalPoint`、`Monitor`、`LeadCursor`（`0x80426-0x804c4`）。

**【实证】** 其它配置键（UTF-16 字符串区）：`WindowWidth/WindowHeight/AutoSize/FrameWidth/FrameHeight/FolderViewWidth/Catalog/FolderView`、`ThumbnailSize/ThumbnailQuality/GThumbnailScale/Font/LogFont/BackgroundColor/TextColor`、`Slideshow/delay`、`Plugin/Settings`。

---

## 5. 插件加载机制（核心）

### 5.1 目录枚举：注册表 + exe 同目录回退

**【实证】** `FUN_0041c640 @0x41c640`（插件扫描，198 行）：

```
DAT_0048e244（配置目录，来自 HKCU\...\Plugin\Folder）
  └─ 若为空：GetModuleFileNameW(NULL) → FUN_00416b10 取目录       // :55-81
拼 L"\\*.spi" → FindFirstFileW / FindNextFileW                      // :83-84, :182
  └─ AfxLoadLibrary(path)                                          // :96
     GetProcAddress(h, "GetPluginInfo")                            // :99
     GetPluginInfo(0, sig, 8) → 比较 "00IN" / "00AM"                // :100-150
     00IN → new(0x3c)，vtable = PTR_FUN_0047c130，FUN_0041c1e0      // :108-131
     00AM → new(0x3c)，vtable = PTR_FUN_0047c1c8，FUN_0041c410      // :151-174
     FreeLibrary(h)                                                // :181
```

- **【实证】** 配置目录由 `CWinApp::WriteProfileStringW(..., L"Plugin", L"Folder", DAT_0048e244)` 写入（`0x413cf0.c:51`），读回点 `0x410130/0x4139c0`。`Susie.txt:3-8` 的安装说明（指定插件目录后重启生效）与「仅启动时扫描」一致。
- **【实证】** **没有**逐插件注册表枚举：注册表只保存目录和每个插件的设置值，插件发现完全靠**文件系统扫描**。这与 13 §6.4 的表述一致但更精确：不是「注册表枚举插件」。

### 5.2 插件对象模型与 ABI 调用

**【实证】** `FUN_0041c1e0 @0x41c1e0`（图像型初始化，140 行）：
- `:56` 再次 `AfxLoadLibrary`（第一次 probe 已 `FreeLibrary`）；`:62` 取 `GetPluginInfo`；
- `:76-100` 循环 `GetPluginInfo(2i+2, ext, 0xff)` + `GetPluginInfo(2i+3, desc, 0xff)`，把扩展名模式（如 `*.JPG;*.JPEG`）作 key、描述作 value 存入对象 `+0xc` 的 `CMapStringToString`；返回 0 时停止；
- `:118-124` `GetPluginInfo(1, name, 0x100)` 存到 `+0x2c`；
- `:125-138` `this+4=3`、`this+8=0x7fff`，再 `GetProfileIntW(L"Plugin\Settings", 插件文件名, (0x7fff<<16)|3)` → 高 16 位写 `+8`、低 4 位写 `+4`。

对象布局（从虚方法反编译交叉验证）：

| 偏移 | 含义 | 证据 |
|---|---|---|
| `+0x00` | vtable（图像 `0x47c130` / 归档 `0x47c1c8`） | `0x41c640.c:108,151` |
| `+0x04` | 加载模式 `0..3` | `0x41b0b0.c:8`、`0x41c1e0.c:126` |
| `+0x08` | 配置高 16 位（默认 `0x7fff`）【推断：优先级/序号】 | `0x41c1e0.c:131-136` |
| `+0x0c` | `CMapStringToString`：扩展名模式 → 描述 | `0x41c1e0.c:87-92` |
| `+0x28` | `.spi` 路径 | `0x41c1e0.c:118` |
| `+0x2c` | 插件名 | `0x41c1e0.c:124` |
| `+0x30` | 引用计数 | `0x41b600.c:11`、`0x41b0b0.c:4` |
| `+0x38` | `HMODULE`（按需加载） | `0x41b600.c:5-10` |

**【实证】** 加载模式共 4 态，菜单 149 给出 UI 文案：`0=使用しない / 1=A 常時 / 2=B オンデマンド / 3=C 拡張子合致時`，默认 `3`。`FUN_0041b0b0 @0x41b0b0:4-9` 明确：`refcount-- == 0 && mode != 1` 时才 `FreeLibrary` → **mode 1 永久驻留，mode 2/3 用后卸载**。`FUN_0041b600 @0x41b600` 是按需 `AfxLoadLibrary(+0x28)`。
**【实证】** `FUN_0041b0e0 @0x41b0e0:15-17`：`mode==0` 直接返回不支持；`:19-70` 从文件源读最多 `0x800` 字节头，调用 `IsSupported(ANSI路径, 头部缓冲)`。

**【实证】** 宿主实际解析的 ABI 名称全集（`GetProcAddress` 字面量穷举，REA xrefs 复核）：

| 导出名 | 解析点 | 调用形态 |
|---|---|---|
| `GetPluginInfo` | `0x41c1e0:62`、`0x41c410`、`0x41c640:99` | `(index, buf, len)` |
| `IsSupported` | `0x41b0e0`（xref `0x41b1bb`） | `(ansi_path, 0x800-byte head)` |
| `GetPictureInfo` | `0x41b280`（xref `0x47c160`） | `(buf,len,flag,PICFILEINFO*)` |
| `GetPicture` | `0x41b3f0`（xref `0x47c164`） | `(buf,len,flag,&hDIB,&hPal,progress_cb,param)`，回调 `0x41afd0`（对应「処理を中止します...」） |
| `GetArchiveInfo` | `0x41b630`（由 vtable `0x47c1c8+0x30` 的 `0x41beb0` 转调） | `(buf,len,flag,ARCINFO*)` |
| `GetFile` | `0x41b6c0`（由 `0x41bd20` 调用） | `(buf,len,index,flags,cb,param)` |
| `ConfigurationDlg` | `0x41b870` | `(hwnd,param)` |
| **`GetPreview`** | **不存在** | 宿主不用缩略图预览导出 |
| **`GetFileInfo`** | **不存在** | 宿主不用归档文件信息导出 |

**【实证】** 图像 vtable `0x47c130` 有 14 槽（末两槽 `+0x30=0x41b280 GetPictureInfo`、`+0x34=0x41b3f0 GetPicture`）；归档 vtable `0x47c1c8` 有 13 槽（`+0x30=0x41beb0` 内部包装，再调 `0x41b630`）。两张表后紧跟的 ASCII 正是 `GetArchiveInfo\0GetFile\0`（文件偏移 `0x7c19c` 附近），从字节布局独立确认导出名清单。

### 5.3 与 MangaMeeya 自身加载代码的异同

**【实证】** MangaMeeya 主程序（`/workspace/research/r5-work/decomp-main/decomp/functions/`）：

| 维度 | Susie.exe | MangaMeeya 6.5 | 证据 |
|---|---|---|---|
| 配置源 | MFC 注册表 `Plugin\Folder` + exe 目录回退 | `MangaMeeya.ini [Susie] Enable=1 / PluginPath=SusiePlugin` | `0x41c640.c:55` vs `0x498760.c:929-933` |
| 枚举 API | `FindFirstFileW` + `\*.spi` | `FindFirstFileA` + `"*.spi"` | `0x41c640.c:83-84` vs `0x4c99e0.c:84` |
| 分类依据 | `GetPluginInfo(0)` 返回 `00IN`/`00AM` | 是否存在 `GetArchiveInfo+GetFile` / `GetPicture` | `0x41c640.c:100-150` vs `0x4c8e20.c:19-40` |
| 解析导出数 | **7** | **9**（多 `GetPreview`、`GetFileInfo`） | 同上 |
| 必需导出 | `GetPluginInfo` | `GetPluginInfo` + `IsSupported`（缺则 -2） | `0x4c8e20.c:42` |
| 生命周期 | 4 态模式 + 引用计数 + 按需 `LoadLibrary/FreeLibrary` | 加载后缓存函数指针（未见按需卸载逻辑） | `0x41b0b0.c:4-9`、`0x41b600.c` vs `0x4c8e20.c` |
| 每插件配置 | 注册表 `Plugin\Settings\<spi文件名>` 一个 DWORD（低 4 位模式、高 16 位序号） | 未见等价逐插件开关 | `0x41c1e0.c:130-136` |
| 去重 | 未见 | `memcmp` 比对已有插件内容，避免重复 | `0x4c99e0.c:139-158` |

> **【推断】** 两者是「同源 ABI、两套独立宿主实现」：MangaMeeya 的加载器更老式（ANSI、按导出存在性分类、缓存指针），Susie.exe 是作者后续重写的更精细实现（Unicode、按类型码分类、可配置加载策略）。二者不互相注册、不交换状态。

---

## 6. 独家格式线索

### 6.1 14 个 .spi 与内置加载器

**【实证】** `SusiePlugin/` 下 14 个 .spi 与 `MangaMeeya.ini PluginPath=SusiePlugin` 指向同一目录；11 报告已逐一解出格式：JPEG/GIF/TIFF/PSD/DDS/MAG/PIC/PIC2/PICT/Pi/XLD4（图像）+ ZIP/LHA/PSD-archive（归档）。**Susie.exe 未携带任何额外 .spi**，无 MangaMeeya 插件集之外的图像格式。

**【实证】** 宿主自带两个内建插件对象（不依赖 .spi）：
- `FUN_004016c0 @0x4016c0`：`"Bitmap File"` / `"*.bmp"` / 模式 1 / vtable `PTR_FUN_00478dec`；
- `FUN_00409ff0 @0x409ff0`：`"Susie thumbnail file"` / `"*.sue2;*.sue"` / 模式 1 / vtable `PTR_FUN_0047a460`。
二者均通过 `FUN_00411920` 注册进全局插件表（`DAT_0048e240` 链表）。字符串 `Internal Bitmap Loader`（`0x78e26`）与 `Internal Sue Loader`（`0x7a4a6`）与之对应。

### 6.2 `.sue2` 缩略图文件：静态 SQLite + JPEG BLOB（新增实证）

**【实证】** 字符串区 `0x7e014-0x7e4c8` 是一整套 SQL；SQLite 引擎代码与 `sqlite3_*` 错误串位于 `0x813a8-0x87xxx`（例如 `SQLite format 3`×2、`CREATE TABLE sqlite_master(`、`sqlite3_extension_init`、`sqlite_version`），而导入表**没有** `sqlite3.dll` → **静态链接**。

**【实证】** `FUN_00427160 @0x427160` 建库：

```sql
CREATE TABLE IF NOT EXISTS folders (folderid INTEGER PRIMARY KEY,path text,thumbcx integer,thumbcy integer);
CREATE UNIQUE INDEX IF NOT EXISTS foldersidx ON folders (path);
CREATE TABLE IF NOT EXISTS files (folderid integer,filename text,filesize integer,timestamp integer,
    attribute integer,thumbcx integer,thumbcy integer,thumbquality integer,thumbnail none);
CREATE UNIQUE INDEX IF NOT EXISTS fileidx ON files (folderid,filename);
CREATE TABLE IF NOT EXISTS properties (version integer,targetpath text);
INSERT INTO properties (version,targetpath) values (101,?);
```

`FUN_004264c0 @0x4264c0` 写记录：先 `BEGIN IMMEDIATE`，busy timeout 10,000 ms；`thumbnail` 列绑定 BLOB（`:66` `FUN_00434700(...,7,buf,len,...)`），`thumbcx/thumbcy` 取裁剪矩形宽高，`thumbquality` 取参数。BLOB 由 `FUN_00425cf0 @0x425cf0` 生成，`FUN_00425830` 分配 `0x1ebc` 字节压缩器。

**【实证】** `FUN_00424f60 @0x424f60` 用 `DAT_0047dae4`、`DAT_0047da40`、`DAT_0047de48` 初始化 4 张 64 项表；dump 这些常量得到标准 JPEG 霍夫曼表（DC 亮度 `00 01 02 ... 0b + 00 01 05 01...`、AC 亮度 `01 02 03 00 04 11 05 12 21 31...`、AC 色度）→ **缩略图 BLOB 是 JPEG 数据**。

**【实证】** 文件名字符串（`0x7e70a-0x7e770`）：`_thumbnl.sue2`、`.sue2`、`_thumbnl.sue`、`_thumbnl.sue2-journal`；文件对话框过滤器 `*.sue2;*.sue` + 描述 `Susie thumbnail file`（`0x7a6fc/0x7a728`）。

> **【实证】纠正 13 §6.4**：`Susie.txt:61` 记录的 `_thumbnail.sue` 是 alpha3 时期的旧名；**当前 alpha9 二进制用的是 `_thumbnl.sue2`**（`nl` 而非 `nail`），且新增 `.sue2` 格式与 journal 文件。

**【实证】** MangaMeeya 的缩略图体系完全不同：按目录 `_Thumbs.<bmp|jpg|png>` 或集中式 `.mmt`（22 报告 §5），不读写 `.sue2`。因此 `.sue2` 是 Susie.exe 独有的缓存格式，**不是图像格式**，不影响看图功能。

### 6.3 与 .spi 使用相关的差异

**【实证】** Susie.exe **不调用 `GetPreview`**（导出名在 exe 中完全不存在），缩略图走「`GetPicture` 全解码 → 自绘缩小 → JPEG 压缩入 SQLite」。MangaMeeya 宿主解析并缓存 `GetPreview`（`0x4c8e20.c:27-28`），11 报告指出 ifjpeg 的 `GetPreview` 有真实 1/4 缩放实现。**【推断】** 若 Rust 版未来复用 .spi 做缩略图，`GetPreview` 比全解码更高效；但此路径属于 MangaMeeya 自身设计，与 Susie.exe 无关。

---

## 7. 对 Rust 重写的价值判定（明确回答）

### 7.1 主结论：仍可忽略（P3），且理由更充分

**【实证】** 逐项核验后，Susie.exe 没有提供任何 MangaMeeya 缺失的**图像解码格式**；14 个 .spi 是两家共用的插件包；其独有功能（SQLite 缩略图库、幻灯片放映、目录文件管理、注册表配置、单实例 IPC、可定制加速表、XML 工具栏）都是**浏览器自身 UI/缓存**，与「Rust 版 MangaMeeya 看图语义等价」无关。
**【实证】** 它不导出 Susie ABI、不向 MangaMeeya 注册插件、不参与 MangaMeeya 的 `[Susie] Enable/PluginPath` 链路（13 §6.5 结论成立）。
**结论**：Rust 重写**不需要移植 Susie.exe 本体**，不需要实现 MFC/SQLite 缩略图库/注册表键/IPC 协议/工具栏 XML；沿用 `image`/`tiff`/`zune-jpeg` 等原生 crate 与既有插件方案即可。

### 7.2 唯一有保留价值的 3 条语义（仅在追求兼容时）

1. **【实证】插件四态加载策略**：`0=禁用 / 1=常驻 / 2=按需 / 3=按扩展名` + 引用计数卸载（`0x41b0b0.c:4-9`）。若 Rust 版要做「可关闭、按需加载的扩展点」，这是可直接借鉴的状态机设计；当前 `[Susie] Enable` 只有布尔，语义更弱。
2. **【实证】`.sue2` 格式存在性**：若需要读取用户已有的 Susie 缩略图缓存（SQLite + JPEG BLOB，schema version 101），需 `rusqlite`/`image` 组合；优先级低，因为 MangaMeeya 自身不产/不读该文件。
3. **【实证】ABI 分类细节**：`GetPluginInfo(0)` 返回的 4 字节类型码 `00IN`/`00AM` 与 `GetPluginInfo(2i+2/2i+3)` 的「扩展名模式→描述」枚举协议；若 Rust 版自研 .spi 加载器，按类型码分类比 MangaMeeya「按导出存在性猜测」更可靠。

> **【推断】** 以上 3 条都属于「可选增强」，不改变 P3 结论；投入产出比低于继续攻坚主程序未明项。

---

## 8. 未明项清单

| # | 内容 | 现状 |
|---|---|---|
| 1 | `-a` 的设计意图（archive? auto?） | 【实证】代码仅跳过；无任何字符串/配置佐证 |
| 2 | `[open("<path>")]` IPC 的发送方 | 【实证】仅找到接收端 `0x41e830`；发送方不属于本 exe |
| 3 | `SetWindowsHookExW` 的实际用途 | 【实证】有导入；全量伪代码未找到调用点【未明】，可能经 MFC71U 序号间接调用，对应 alpha6「工具栏鼠标跟随」 |
| 4 | 每插件设置高 16 位（默认 `0x7fff`）的语义 | 【实证】读写路径明确；【推断】为排序优先级，未找到比较/排序代码 |
| 5 | 内嵌 SQLite 的具体版本 | 【实证】`sqlite_version` 字符串存在；未解析版本常量 |
| 6 | `GetPicture` 进度回调 `0x41afd0` 的取消语义细节 | 【实证】回调存在且对应「処理を中止します...」；取消后插件返回码处理【未明】 |
| 7 | `ifdds2.txt` 提到的 DDS 格式细节 | 已在 11 报告 §4.3 覆盖，本篇不重复 |

---

## 9. 附录：关键地址索引

| 地址/偏移 | 内容 |
|---|---|
| `0x4739f8` | CRT 入口 |
| `0x41cfb0` | `InitInstance`：单实例互斥、注册表键、文档模板 |
| `0x41e500` / `0x41e4c0` | 命令行解析 / 分词 |
| `0x41e830` | IPC `[cmd(...)]` / `[open(...)]` 接收 |
| `0x41c640` | `.spi` 目录扫描与类型分类 |
| `0x41c1e0` / `0x41c410` | 图像型 / 归档型插件对象初始化 |
| `0x41b600` / `0x41b0b0` | 按需加载 / 引用计数释放 |
| `0x41b0e0` / `0x41b280` / `0x41b3f0` / `0x41b630` / `0x41b6c0` / `0x41b870` | 7 个 ABI 包装 |
| `0x47c130` / `0x47c1c8` | 图像型 / 归档型 vtable |
| `0x48d14c`（文件 `0x8d14c`） | 57 条默认快捷键表 |
| `0x7c150-0x7c250`（文件） | ABI 导出名字符串簇 |
| `0x7e014-0x7e4c8`（文件） | SQLite SQL 语句簇 |
| `0x7e970`（文件） | 工具栏 XML 配置 |
| `0x7c460`/`0x7c48c`/`0x8071c`（文件） | `Takechin` / `Susie2Mutex` / `SusieToolbar` 配置键 |
| `0x87728`（文件） | RSDS `Susie2.pdb` |
| `0x93160`（RVA） | 版本资源 `0.50.0.9` |
| `0x93438` 等（RVA） | `RT_MENU` 132/141/149 等日英菜单 |
| `MangaMeeya 0x4c8e20` / `0x4c99e0` / `0x498760` | 对照：MangaMeeya 的 9-ABI 解析 / .spi 扫描 / ini 读取 |

---

> **总判定（再述）**：Susie.exe 是一个完成度不低、但与 MangaMeeya 主链路无耦合的独立看图器。第七轮把它从「性质已知」推进到「逐功能已知」后，**08/13 的「Rust 忽略」结论依然成立**；本轮新增的价值仅是若干可选择性借鉴的语义细节与两处对旧报告的事实纠正。
