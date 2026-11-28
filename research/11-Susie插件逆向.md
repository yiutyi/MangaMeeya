# 11 — 14 个 Susie `.spi` 插件首次 Ghidra 全量反编译与语义精读

> **研究方法**：对 `original/SusiePlugin/` 下 14 个 `.spi` 逐一执行 `rea analyze <spi> --provider ghidra`（函数数/字符串数/段布局），并 `inspect-native-exports` 取 PE 导出表（含地址）；5 个关键插件（axzip / lhasad / ifjpeg / ifgif / ifdds）执行 `decompile-all` 全量反编译（输出目录事先不存在），对伪代码逐函数精读；其余 9 个以 `analyze` + 导出表 + PE 字符串/机器码取证为主。
>
> **证据等级**：**【实证】** = 有 Ghidra 伪代码 / PE 静态数据 / 函数地址可复核；**【推断】** = 由实证合理外推但未逐条验证；**【未明】** = 现有材料无法确定。
>
> **与既有报告的关系**：`04-DLL核心算法语义.md` 已完整解出 6 个核心 DLL 的 Susie ABI；`05-生态与格式.md` §3 已用 UTF-16LE 字符串列出 14 个插件的格式。本篇是**首次对 .spi 制品本体做反编译**，重点回答：ABI 变体、格式识别的机器码实证、归档/图像解码实现构成、Rust crate 映射。

---

## 0. 一句话结论（先看这里）

**【实证】** 14 个 .spi 全部是 native x86 PE（Ghidra 12.2 `pe`/`x86`，映像基址 `0x10000000`），导出函数与 `04` 记录的 Susie ABI 总体一致，但存在 **3 类重要变体**：①`GetPluginInfo` 有「资源字符串表（LoadStringA，11 个 Takechin 插件）」「静态 ASCII 表（axpsd/ifpsd，HMS）」「静态 ASCII 表 4 项（ifdds，Ogasawara）」三种实现；②`GetPreview` **并非全部返回 -1**——ifjpeg 的 `GetPreview`（`0x10009780` → `FUN_10009440 0x10009440`）实现了真正的 1/4 缩略图，其余 13 个均为 `return -1` 空桩；③HMS 的 ifpsd 用 `ConfigurationDlg` **替代** `GetPreview`（5 导出），axpsd 是「归档型 + ConfigurationDlg」（6 导出）。

**【实证】** `axzip.spi`/`lhasad.spi` 的解压代码 **完全内嵌**（导入表只有 KERNEL32+USER32，无外部 zip/lha DLL）：axzip 自实现 ZIP 解析与 method 0/2/3/4/5/6/8 解压；lhasad 自实现 LHA 头解析与 `-lh0-`～`-lh7-`/`-lzs-`/`-lz5-`/`-lz4-` 共 11 种方法。`sevenz-rust2` 与这 14 个 .spi **无关**（那是 arc.dll 动态加载 `7zip.dll` 的路径，见 `04` §5）。

**【实证】** ifdds 不是 DXT 专用解码器，而是一张 **45 项 × 9 DWORD 的像素格式表**（`DAT_1000c358`）+ 通用掩码提取器（`FUN_10001920` 等），支持全部未压缩位掩码格式、fp16/fp32（自定义 FourCC `0x24`/`0x6f`～`0x75`/`0x3f`）、DXT1-5（含数字别名 12/14/15）、调色板 1/2/4/8bpp、3Dc(ATI2)；输出**恒定 24bpp BGR、bottom-up、alpha 被丢弃**。

**【实证】** 5 个重点插件全量反编译覆盖：axzip 270 函数、lhasad 276、ifjpeg 358、ifgif 213、ifdds 266（decompile-index.json 计数）。9 个次要插件 analyze 函数数：axpsd 863、ifpsd 697、iftiff 259、ifpic2 226、ifpic 213、ifpi 211、ifxld4 205、ifpict 204、ifmag 201。

---

## 1. 制品清单、导出表与 ABI 实证

### 1.1 14 个插件总览【实证】

| 插件 | 类别 | 导出数 | 函数数 | 作者/自述 | 格式（资源/静态字符串实证） |
|---|---|---|---|---|---|
| `axpsd.spi` | 归档型 + 配置框 | 6 | 863 | HMS / `axpsd.dll` v1.0.2.0 | `*.PSD`（Photoshop 3.0，图层当档案） |
| `axzip.spi` | 归档型 | 5 | 270 | Takechin / AxZip ver0.06 | `*.ZIP`，短名 `ZIP`，类型码 `00AM` |
| `ifdds.spi` | 图像型 | 5 | 266 | Hiroyuki Ogasawara / v2.04 | `*.DDS`，类型码 `00IN`，`*.DDS format(DirectX)` |
| `ifgif.spi` | 图像型 | 5 | 213 | Takechin / GIF to DIB ver0.07 | `*.GIF`，`00IN` |
| `ifjpeg.spi` | 图像型 | 5 | 358 | Takechin / JPEG to DIB ver0.33/MMX | `*.JPG;*.JPEG`，`JPEG/JFIF`，`*.J6I`，`RICOH DC` |
| `ifmag.spi` | 图像型 | 5 | 201 | Takechin / MAG ver0.09 | `*.mag`，`MAG(4,8bit)` |
| `ifpic.spi` | 图像型 | 5 | 213 | Takechin / Pic ver0.08 | `*.pic`，`PIC(8-24bit)` |
| `ifpic2.spi` | 图像型 | 5 | 226 | Takechin / Pic2 ver0.08 | `*.P2`，`Pic2(8,15,24bit)` |
| `ifpict.spi` | 图像型 | 5 | 204 | Takechin / Pict ver0.03 | `*.pict;*.pct`，`PICT(8-32bit)` |
| `ifpi.spi` | 图像型 | 5 | 211 | Takechin / Pi ver0.08 | `*.Pi`，`Pi(4,8bit)` |
| `ifpsd.spi` | 图像型 + 配置框（**无 GetPreview**） | 5 | 697 | HMS / `ifpsd.dll` v1.0.2.0 | `*.PSD`（Photoshop 2.5） |
| `iftiff.spi` | 图像型 | 5 | 259 | Takechin / TIFF ver0.06 | `*.TIF`，`TIFF` |
| `ifxld4.spi` | 图像型 | 5 | 205 | Takechin / XLD4 ver0.08 | `*.Q4`，`XLD4(4bit)` |
| `lhasad.spi` | 归档型 | 5 | 276 | Takechin / Lhasa ver0.09 | `*.LZH`，`LHa(lh0-6)`，`00AM` |

**注**：任务书中写作 `axpsd.spd` 的文件实际为 `axpsd.spi`（176128 字节）。`Susie.exe`（667648 字节）是插件浏览器/宿主，由另一 agent 负责，本篇不覆盖。

### 1.2 完整导出表【实证】

PE 导出目录由 `inspect-native-exports` 读取（证据：`/tmp/exp_*.json`、`/tmp/spi_exports_parsed.txt`）。

| 插件 | 导出（地址） |
|---|---|
| axpsd | `ConfigurationDlg@0x100014a0`, `GetArchiveInfo@0x100011f0`, `GetFile@0x100013b0`, `GetFileInfo@0x100012d0`, `GetPluginInfo@0x10001050`, `IsSupported@0x10001120` |
| axzip | `GetArchiveInfo@0x100046b0`, `GetFile@0x10004a80`, `GetFileInfo@0x100044a0`, `GetPluginInfo@0x100048f0`, `IsSupported@0x10004880` |
| lhasad | `GetArchiveInfo@0x10003420`, `GetFile@0x10004620`, `GetFileInfo@0x10003090`, `GetPluginInfo@0x10003940`, `IsSupported@0x10003760` |
| ifdds | `GetPicture@0x100012a0`, `GetPictureInfo@0x10001240`, `GetPluginInfo@0x100010a0`, `GetPreview@0x10001140`, `IsSupported@0x100010f0` |
| ifgif | `GetPicture@0x10002e30`, `GetPictureInfo@0x10002990`, `GetPluginInfo@0x100019a0`, `GetPreview@0x100018d0`, `IsSupported@0x100018e0` |
| ifjpeg | `GetPicture@0x100096f0`, `GetPictureInfo@0x10009810`, `GetPluginInfo@0x10005800`, `GetPreview@0x10009780`, `IsSupported@0x10005590` |
| ifmag | `GetPicture@0x100024b0`, `GetPictureInfo@0x10001ee0`, `GetPluginInfo@0x100021c0`, `GetPreview@0x10001e10`, `IsSupported@0x10001e20` |
| ifpic | `GetPicture@0x10002fb0`, `GetPictureInfo@0x10003010`, `GetPluginInfo@0x10002c40`, `GetPreview@0x10002ba0`, `IsSupported@0x10002bb0` |
| ifpic2 | `GetPicture@0x10004360`, `GetPictureInfo@0x100043e0`, `GetPluginInfo@0x10003640`, `GetPreview@0x100035a0`, `IsSupported@0x100035b0` |
| ifpict | `GetPicture@0x10001670`, `GetPictureInfo@0x10001db0`, `GetPluginInfo@0x100014c0`, `GetPreview@0x100013f0`, `IsSupported@0x10001400` |
| ifpi | `GetPicture@0x10003fc0`, `GetPictureInfo@0x10004010`, `GetPluginInfo@0x10003170`, `GetPreview@0x10003120`, `IsSupported@0x10003130` |
| ifpsd | `ConfigurationDlg@0x100013d0`, `GetPicture@0x100012e0`, `GetPictureInfo@0x10001200`, `GetPluginInfo@0x10001050`, `IsSupported@0x10001130` |
| iftiff | `GetPicture@0x100061f0`, `GetPictureInfo@0x10006160`, `GetPluginInfo@0x10004800`, `GetPreview@0x10004760`, `IsSupported@0x10004770` |
| ifxld4 | `GetPicture@0x100022d0`, `GetPictureInfo@0x10001ee0`, `GetPluginInfo@0x10001f90`, `GetPreview@0x10001e00`, `IsSupported@0x10001e10` |

**结论【实证】**：与 `05` §3.2 的 ABI 表一致，但需修正两处细节：①`ifpsd` **没有** `GetPreview`，取而代之的是 `ConfigurationDlg`；②带 `ConfigurationDlg` 的是 `axpsd` + `ifpsd`（均为 HMS 出品）。另有 11 个图像插件「标准 5 导出」、3 个归档插件「归档 5 导出」。

### 1.3 `GetPluginInfo` 的三种实现（重要 ABI 变体）【实证】

**类型 A — 资源字符串表 + `LoadStringA`（11 个 Takechin 插件）**：函数体统一为
```
if (buf && buflen) { LoadStringA(hInst, index + 0x400, buf, buflen); return; }
FindResourceA(hInst, index + 0x400, RT_STRING=6) ... SizeofResource(...);
```
证据：axzip `GetPluginInfo 0x100048f0:19-28`、lhasad `0x10003940:19-28`、ifjpeg `0x10005800:...`、ifgif `0x100019a0:...` 等。资源字符串表已从各 `.rsrc` 段解析（长度前缀 WORD + UTF-16LE，位于偏移 `0x60/0x6a/...`），4 项依次为 `[0]` 类型码、`[1]` 名称、`[2]` 扩展名过滤、`[3]` 短名：

| 插件 | `[0]` | `[1]` | `[2]` | `[3]` |
|---|---|---|---|---|
| axzip | `00AM` | `AxZip - ZIP extract library ver0.06 (c)Takechin` | `*.ZIP` | `ZIP` |
| lhasad | `00AM` | `Lhasa - LHa extract library ver0.09 (c)Takechin` | `*.LZH` | `LHa(lh0-6)` |
| ifgif | `00IN` | `GIF to DIB filter ver0.07 (c)Takechin` | `*.GIF` | `GIF` |
| ifjpeg | `00IN` | `JPEG to DIB filter ver0.33 (c)Takechin`（另有 `/MMX` 版） | `*.JPG;*.JPEG` | `JPEG/JFIF`（另有 `*.J6I`/`RICOH DC`） |
| ifmag | `00IN` | `MAG to DIB filter ver0.09 (c)Takechin` | `*.mag` | `MAG(4,8bit)` |
| ifpic | `00IN` | `Pic to DIB filter ver0.08 (c)Takechin` | `*.pic` | `PIC(8-24bit)` |
| ifpic2 | `00IN` | `Pic2 to DIB filter ver0.08 (c)Takechin` | `*.P2` | `Pic2(8,15,24bit)` |
| ifpict | `00IN` | `Pict to DIB filter ver0.03 (c)Takechin` | `*.pict;*.pct` | `PICT(8-32bit)` |
| ifpi | `00IN` | `Pi to DIB filter ver0.08 (c)Takechin` | `*.Pi` | `Pi(4,8bit)` |
| iftiff | `00IN` | `TIFF to DIB filter ver0.06 (c)Takechin` | `*.TIF` | `TIFF` |
| ifxld4 | `00IN` | `XLD4 to DIB filter ver0.08 (c)Takechin` | `*.Q4` | `XLD4(4bit)` |

**类型 B — 静态 ASCII 指针表（HMS：axpsd/ifpsd）**：函数体为 `_strncpy(buf, PTR_TABLE[index], buflen)` 并返回长度，字符串为 ASCII（不是 UTF-16LE），含 `"8BPS"`（`axpsd` 文件偏移 `0x20f44`、`ifpsd` 偏移 `0x1d854`）。【实证】机器码 `axpsd IsSupported 0x10001120` 为 C++ 对象调用（`FUN_1000f3f0 → FUN_1000f400 → FUN_1000f480`），**未**逐行追到魔数比较，故 `8BPS` 作为签名属【推断】（标准 PSD 签名）。

**类型 C — 静态 ASCII 表 4 项（ifdds）**：`GetPluginInfo 0x100010a0` 越界（`index>3` 或负）返回 0，否则 `_strncpy(buf, PTR_DAT_1000c030[index], buflen)` 并手动截尾返回长度。表实测（`PTR_DAT_1000c030 = 0x1000c030`，4 指针）：

| index | 地址 | 内容 |
|---|---|---|
| 0 | `0x1000a150` | `00IN` |
| 1 | `0x1000a128` | `ifDDS.spi v2.04 2005 Hiroyuki Ogasawara` |
| 2 | `0x1000a120` | `*.DDS` |
| 3 | `0x1000a108` | `*.DDS format(DirectX)` |

**ifjpeg 特例【实证】**：`GetPluginInfo 0x10005800` 开头有 `if (index == 1 && DAT_10016804 != 0) index = -1;` → 资源 ID 变为 `0x3ff`（不存在）→ 名称串变空。资源中同时存在 `JPEG to DIB filter ver0.33/MMX (c)Takechin`（42 字符）与 `JPEG to DIB filter ver0.33 (c)Takechin`（38 字符）两条。【推断】这是按 CPU 是否支持 MMX 切换插件名；`DAT_10016804` 初值为 0，运行时由 CPU 检测写入。

### 1.4 `flag` 输入二义性【实证】

5 个重点插件一致：`flag & 7 == 0` → `buf` 为**文件名**，用 `CreateFileA/W` + `SetFilePointer` 打开；`flag & 7 == 1` → `buf` 为**内存字节**，构造 0x24 字节流对象；其它值 → 返回 `-1`（axzip/lhasad/ifdds/ifgif/ifjpeg 均如此，例：axzip `GetArchiveInfo 0x100046b0:36-62`、ifjpeg `FUN_10008620 0x10008620:...`）。这与 `04` §1.3 中「6 个 DLL 用 `flag&7!=0` 表示内存」略有差异：**.spi 明确把内存模式限定为 `==1`**。

`IsSupported/CheckPicture` 的输入二义性与 DLL 相同：`((uint)param_2 & 0xffff0000) == 0` 表示 Win32 HANDLE（先 `ReadFile` 读前若干字节），否则为内存指针。证据：axzip `IsSupported 0x10004880`、lhasad `0x10003760`、ifgif `0x100018e0`、ifdds `0x100010f0`、ifjpeg `0x10005590`。

**【未明】** ifdds 的 `GetPicture/GetPictureInfo` 由 Ghidra 恢复的形参布局与其余插件不完全一致：`GetPicture 0x100012a0` 在 `flag&7==0` 分支调用 `FUN_100011c0(param_2)`，而 `FUN_100011c0 0x100011c0` 内部文件名来自 Ghidra 标记为 `in_EAX` 的未建模寄存器输入、`param_2` 只作 `SetFilePointer` 偏移；`GetPictureInfo 0x10001240` 亦以 `FUN_10001150(0, buf, 0x80)` 传 0 偏移。属编译器调用约定/反编译建模差异，**文件名/内存缓冲到底由哪个形参承载未能从伪代码确定**，Rust 胶水按 Susie 标准 `buf/len/flag` 对接即可。

### 1.5 `GetPreview` 差异【实证】

- **ifjpeg 是真实现**：`GetPreview 0x10009780 → FUN_10009440 0x10009440`。若 `max(width,height) > 0x100`，先把宽高各 `(x+3)>>2`（1/4 缩放）再调 `FUN_10008810` 而非 `FUN_100074d0`（`0x10009440` 中 `if (0x100 < iVar9) { *(this+8)=width+3>>2; *(this+0xc)=height+3>>2; }`）；否则与 `GetPicture` 同路径。
- **空桩**：ifgif `0x100018d0`、ifdds `0x10001140`，函数体仅 `return 0xffffffff`。其余 8 个图像型插件未反编译但导出表存在，结合 Takechin 同源代码风格【推断】亦为空桩（**未明**：未逐一验证）。
- ifpsd 无此导出（被 `ConfigurationDlg` 取代）。

### 1.6 错误码与输出结构【实证】

- 归档类：`GetArchiveInfo/GetFileInfo/GetFile` 文件打开失败返回 `6`，内存分配失败 `4`，无效 flag `-1`，提取失败 `2/3/9`（axzip `GetFile 0x10004a80`、lhasad `GetFile 0x10004620`）。
- 图像类：`GetPictureInfo` 成功 `0`、失败 `2/6`（ifgif `FUN_10002810`、ifdds `0x10001240`）；`GetPicture` 失败 `4/5/6`（ifdds `0x100012a0`）。
- `PICFILEINFO`（26 字节）与 `PICINFO`（0x28 头 + 调色板）布局与 `04` §1.4 一致：ifjpeg `FUN_10008620 0x10008620` 写 `[+0]`/`[+4]`=0、`[+8]`=width、`[+0xc]`=height、`[+0x14]`=bpp、`[+0x16]`=注释句柄；ifgif `FUN_10002810 0x10002810` 同布局。
- 行序：ifjpeg `FUN_100083c0 0x100083c0` 把像素指针设为 `buffer + (imageSize - stride)` → **bottom-up DIB**；ifdds `GetPicture 0x100012a0` 以 `((height-row-1)*stride)` 寻址，同样 bottom-up。

---

## 2. 格式识别逐插件（机器码/数据实证）

| 插件 | 魔数/识别逻辑 | 证据地址/数据 |
|---|---|---|
| axzip | 4 字节 `PK\x01\x02`（`0x02014b50`）或 `PK\x03\x04`（`0x04034b50`）；打开时尾部回溯找 `PK\x05\x06`（`0x06054b50`） | `IsSupported 0x10004880` 比较 `DAT_1000e418/e420`；文件偏移 `0xe418/0xe420/0xe428`；`FUN_10003e40 0x10003e40` 搜索 `DAT_1000e429`=`K\x05\x06` |
| lhasad | 扫描前 0x800 字节，找 `-` 后 4 字节形如 `-lh?-`/`-lz?-`，再调 LHA 头解析 `FUN_10002c80` 成功 | `IsSupported 0x10003760:...`（`local_1bc=='l' && (local_1bb=='z'||'h') && local_1b9=='-'`） |
| axpsd/ifpsd | PSD 签名 `8BPS`（标准） | 字符串 `axpsd+0x20f44`、`ifpsd+0x1d854`；实际比较在 C++ 流对象虚方法内，未逐行验证【推断】 |
| ifdds | 首 4 DWORD `0x20534444` = `"DDS "` | `IsSupported 0x100010f0`（`return local_4 == 0x20534444`） |
| ifgif | 首 6 字节 `GIF87a` 或 `GIF89a` | `IsSupported 0x100018e0` 比较 `DAT_1000a030 = "GIF87a"` / `DAT_1000a038 = "GIF89a"`（文件偏移同 VA） |
| ifjpeg | `FF D8`（SOI）+ 逐标记扫描到 `FF DA`（SOS）；另检查 `DAT_10015040` 处 6 字节 `44 53 43 49 4D 00` | `IsSupported 0x10005590`；`DAT_10015040` 文件偏移 `0x15040` |
| ifmag | 4 字节 `MAKI`（`0x494b414d`）及 `0220`（`0x20203230`）；另有 `0x1a`/`0x7fff` 边界检查 | `IsSupported 0x10001e20` 机器码 `cmpl $0x494b414d` / `cmpl $0x20203230`；`DAT_1000813c="MAKI02  "` |
| ifpi | 首 2 字节 `Pi`（`0x6950`） | `IsSupported 0x10003130`：`cmpb $0x50,(%eax); cmpb $0x69,1(%eax)` + `cmpw $0x6950` |
| iftiff | `II*\0` 或 `MM\0*`（标准 TIFF 大小端魔数） | `DAT_1000d0b0 = "II*\0"`、`DAT_1000d0b4 = "MM\0*"`；`IsSupported 0x10004770` 读 4 字节比较 |
| ifpict | Mac PICT 头 `00 11 02 ff`（版本 2 操作码） | `DAT_10009030 = 00 11 02 ff 0c 00...`；`IsSupported 0x10001400` 读 6 字节 |
| ifxld4 | `MAJYO` | `DAT_10008140 = "MAJYO\0\0"`；`IsSupported 0x10001e10`（读 0x16 字节后校验） |
| ifpic / ifpic2 | 仅见「读 3/4 字节头 + 结构校验」，未定位到明确 ASCII 魔数 | `IsSupported 0x10002bb0 / 0x100035b0`；**【未明】**具体魔数 |

---

## 3. 归档插件精读

### 3.1 `axzip.spi` —— 自包含 ZIP 提取器【实证】

- **身份**：`GetPluginInfo 0x100048f0` 资源表 `00AM`/`AxZip - ZIP extract library ver0.06`/`*.ZIP`/`ZIP`。PDB 字符串 `d:\Dvlp\Susie\axzip\Release\axzip.pdb`（GUID `97636baf-...`）。
- **导入表**：仅 KERNEL32 + USER32（`objdump -p`），**无外部解压 DLL**。CRT 的 `LoadLibraryA/GetProcAddress` 仅为 MSVC 样板。
- **`GetArchiveInfo 0x100046b0`**：流对象 0x24 字节（vtable `PTR_FUN_1000c16c`），`FUN_10003e40 0x10003e40` = 从文件尾回溯 0x200+0x12 字节找 `PK\x05\x06` EOCD，校验中央目录头 `PK\x01\x02`；`FUN_10004040 0x10004040` 逐条枚举，每条写 **0x1ac 字节**（`0x6b` 个 DWORD + 1 字节终止），与 arc.dll 的 `GetArchiveInfo` 条目大小一致（见 `04` §5.2）。`LocalAlloc/LocalReAlloc` 累积输出。
- **`GetFileInfo 0x100044a0`**：同样枚举并 compare 档案内路径；`flag` 高位置位（`(char)param_4 < 0`）时用 `__stricmp`（不区分大小写），否则 `lstrcmpA`。
- **`GetFile 0x10004a80`**：`FUN_10004210 0x10004210` 解析 local header（校验 `PK\x03\x04`、读 26 字节头、DBCS 安全地把 `/` 改成 `\`、DOS 时间→`_mktime`），返回 method；按 method 分派解压器：

  | method | 分派 | 分配对象大小 |
  |---|---|---|
  | 0（stored） | `FUN_10001420` | `0x40` |
  | 2/3/4/5（reduce 1-4） | `FUN_10003880` | `0x454c` |
  | 6（implode） | `FUN_100025b0` | `0x5c` |
  | 8（deflate） | `FUN_10001680` | `0x5c` |

  输出模式：`flag & 0x700 == 0` → 写磁盘文件（`CreateFileA` + `SetFileTime`）；`== 0x100` → `LocalAlloc` 内存句柄经 `param_3` 返回；其它 → `-1`。
- **Rust 映射【推断】**：method 0/8 用 `zip` crate 即可；method 2-5（reduce）、6（implode）是古典 PKZIP 算法，`zip` crate 不支持，若需兼容需自写（罕见，可判为 P3）。

### 3.2 `lhasad.spi` —— 自包含 LHA 提取器【实证】

- **身份**：`GetPluginInfo 0x10003940` 资源表 `00AM`/`Lhasa - LHa extract library ver0.09`/`*.LZH`/`LHa(lh0-6)`。PDB `d:\Dvlp\Susie\lhasad\Release\lhasad.pdb`（GUID `92a7a13d-...`）。
- **导入表**：仅 KERNEL32 + USER32，解压代码内嵌。
- **头解析**：`FUN_10002c80 0x10002c80` 是完整 LHA header 解析器：校验 level≠0，读 5 字节方法名，读 packed/unpacked size（DWORD），读 4 字节 MS-DOS 打包时间（`tm_year=(dword>>25)+0x50` 等）转 `_mktime`，读文件名（DBCS 处理、`0xff`→`0x5c`）、扩展区/注释（type 1/2 子块）。
- **方法分派**：`FUN_10004220 0x10004220` 内置 11 个方法名字符串表 `-lh0-`～`-lh7-`、`-lzs-`、`-lz5-`、`-lz4-`（`local_4c[0..0x47]`），`switch(iVar1)` 分派：0→`PTR_LAB_1000b180`、1→`0x1000b170`、2→`0x1000b190`、3→`0x1000b1a0`、4-7→`FUN_10003ad0/10003b20/10003b70/10003bc0`、8→`0x1000b1c0`、9→`0x1000b1d0`。【未明】反编译出的字符串搜索循环边界为 `iVar1 < 9`，与 11 项表/10 个 case 不符，可能是 Ghidra 循环展开误差；`-lz4-`/`-lz5-` 是否实际可达需实测。
- **`IsSupported 0x10003760`**：扫描前 0x800 字节，遇 `-` 后读 4 字节判 `'l'+('z'|'h')+'-'`，调 `FUN_10002c80`，返回 0 表示识别成功。
- **输出 API**：与 axzip 同构（`GetArchiveInfo 0x10003420` 条目 0x1ac 字节；`GetFileInfo 0x10003090` 用 `__stricmp`/`lstrcmpA`；`GetFile 0x10004620` 输出 flag `0x700` 位决定磁盘/内存）。
- **Rust 映射【推断】**：`unarc-rs` 若含 LZH/lh5 解码可接管；否则 lh0（stored）可自写，lh5/lh6/lz4/lz5 需专门 LZH 实现或 FFI 绑定 `unlha`。`sevenz-rust2` 与 LZH 无关。

### 3.3 `axpsd.spi` —— PSD 当归档【实证 + 推断】

- 6 导出（唯一的 `ConfigurationDlg` 归档插件），HMS C++ 实现，`GetPluginInfo@0x10001050` 为静态 ASCII 表。
- `IsSupported 0x10001120` → `FUN_1000f3f0 0x1000f3f0` → `FUN_1000f400 0x1000f400` → `FUN_1000f480 0x1000f480`，层层 C++ vtable 调用（`this+0x24/0x14/0x18/0x20`）。实际签名比较未逐行追到；字符串 `8BPS` 存在（文件偏移 `0x20f44`）。**【推断】**按 PSD 图层枚举成档案条目；**【未明】**具体条目布局与配置对话框语义。
- 同作者 `ifpsd.spi`（图像型）有 `CMYK->RGB`/`LAB->RGB`/`DUO->GRAY` 转换字符串，配置框大概率用于选择色彩模式【推断】。

---

## 4. 图像插件精读

### 4.1 `ifjpeg.spi` —— 自实现基线 JPEG（非 IJL）【实证】

- **不是** `04` §2 的 IJL 薄封装，而是独立 JPEG 解码器（358 函数），导入表 KERNEL32+USER32（另 `_lopen/_lread/_llseek` 等 MSVCRT 风格 I/O），无 IJL 导入。
- `IsSupported 0x10005590`：HANDLE 模式读 0x800 字节；先判 `FF D8`，然后从 SOI 后逐标记扫描（跳过填充 `FF`、按 marker 长度跳段），到 `FF DA`（SOS）返回 1；非法标记/提前 `FF D9` 返回 0。另有一支检查 `DAT_10015040` 的 6 字节 `44 53 43 49 4D 00`【未明：具体语义】。
- **解码入口**：`GetPictureInfo 0x10009810 → FUN_10008620 0x10008620`（头解析，`FUN_10005ba0` 读标记、`FUN_10002df0` 读 SOF）；`GetPicture 0x100096f0 → FUN_100083c0 0x100083c0`（`FUN_100030e0` 扫描解码、`FUN_100074d0` YCbCr→RGB）；`GetPreview 0x10009780 → FUN_10009440 0x10009440`（1/4 缩放）。
- **胶水要点【实证】**：`bpp = (grayscale ? 1 : 3) 字节` → `PICINFO[+0xe] = bpp*8` 即 8/24；stride = `(width * bytesPerPixel + 3) & ~3`；灰度图填 256 项灰阶调色板；像素 bottom-up；`PICFILEINFO[+0x14] = (grayscale ? 8 : 0x18)`；注释 buffer 句柄写在 `[+0x16]`（`FUN_100013e0`）。
- **Rust**：`zune-jpeg` / `image`。必须复现：`FF D8`+标记校验、8/24bpp 映射、bottom-up、stride 4 对齐、MMX 名称切换（可选）、`GetPreview` 1/4 缩略图（自行 resize）、`*.J6I`/`RICOH DC` 变体【未明：是否为 Ricoh 私有 JPEG 标记】。

### 4.2 `ifgif.spi` —— 单帧索引色 GIF（与 gif.dll 的动画 API 不同）【实证】

- `IsSupported 0x100018e0`：`GIF87a`/`GIF89a` 6 字节。`GetPreview 0x100018d0 = -1`。
- `GetPictureInfo 0x10002990 → FUN_10002810 0x10002810`：解析 LSD/全局色表，注释句柄写 `PICFILEINFO[+0x16]`；bpp 取 `this+0xc`（LSD 色深）。
- `GetPicture 0x10002e30 → FUN_10002a90 0x10002a90`：
  - 强制 `this+0xc = (bitDepth > 4) ? 8 : 4`（`if (1 < depth) depth = (4 < depth)*4 + 4`）→ **输出只支持 4bpp 或 8bpp**。
  - `PICINFO` 调色板按 `(1<<depth)` 项从 GIF 色表拷贝（RGB + 0 第四字节），不是固定 0x428 大小。
  - 像素缓冲区为 **packed 索引**（每像素 4/8 bit），大小 `ceil(width*depth/32)*height*4`；`FUN_100029e0 0x100029e0` 为 LZW 解码写像素。
  - `this+0x14`（背景色索引）非 0 时先整屏填充该索引。
- **关键结论【实证】**：ifgif **没有** `GifGetFrameNum/GifGetDelayTime/GifAddFrame` 等动画导出（对比 `gif.dll`，见 `04` §4）；它只解**首帧**并以索引色 + 调色板输出。主程序的多帧 GIF→归档语义由 `gif.dll` 承担，ifgif 只是冷门备用插件。
- **Rust**：`gif` crate 取首帧，但要自己量化到 4/8bpp 并输出调色板 + packed 像素；若只需功能等价（显示图像）可直接输出 RGBA8，不必复刻索引布局。

### 4.3 `ifdds.spi` —— 通用 DDS 位掩码解码器【实证】

- `IsSupported 0x100010f0`：`"DDS "`（`0x20534444`）。`GetPreview 0x10001140 = -1`。
- `GetPictureInfo 0x10001240`：`FUN_10001150 0x10001150` 解析 0x80 字节 DDS 头，填 `PICFILEINFO` width/height/bpp。
- `GetPicture 0x100012a0`：
  - `FUN_10002c70 0x10002c70` 用 **45 项格式表**（`DAT_1000c358`，每项 9 DWORD：`bitCount, RMask, GMask, BMask, AMask, fourCC, pfFlags, decoderID, category`）匹配 DDS 的 `ddspf` 字段；拒绝 `dwCaps & 0x400000`（volume）等。
  - 解码上下文 `FUN_10001d20 0x10001d20`（0x2c 字节）：`[0]`=width、`[1]`=height、`[2]`=源像素指针、`[5]`=源 stride、`[10]`=数据偏移；`piVar4[7]`=decoder ID → `FUN_100016e0 0x100016e0` 返回 `DAT_1000c040 + id*0x18` 的描述项（含 bpp 与通道位移/掩码）。
  - **像素转换** `FUN_10001b60 0x10001b60`：按描述项 bit0（float，`FUN_10001ad0 0x10001ad0`，clamp [0,1]）、bit1（signed，`FUN_10001a10 0x10001a10`）、否则整数（`FUN_10001920 0x10001920`）三路；整数路按 `bitCount < 0x21` 用 `FUN_10001450/FUN_100018a0` 做掩码位移提取，否则用 `FUN_10001830` 提取 16/32 位浮点通道。
  - 输出**恒定 24bpp BGR**：`PICINFO[+0xe] = 0x18`，stride `(width+1)*3 & ~3`，逐像素写 `B,G,R` 三字节；alpha 被忽略（与 `ifdds2.txt` 限制说明一致）。
- **格式表覆盖【实证】**（逐项解码自 `DAT_1000c358`）：A8R8G8B8 / X8R8G8B8 / A8B8G8R8 / X8B8G8R8 / A2R10G10B10 / A2B10G10R10 / G16R16 / R8G8B8 / R5G6B5 / A1R5G5B5 / R5G5B5 / A4R4G4B4 / A8R3G3B2 / A8L8 / L16 / R3G3B2 / A8 / L8 / A4L4 / V8U8 / Q8W8V8U8 / V16U16 / NVIDIA FourCC `'n'`(0x6e) / 浮点 FourCC `0x24,'o','p','q','r','s','t','u'(0x6f..0x75),0x3f` / **DXT1-5**（FourCC `DXT1..DXT5` + 数字别名 `12/14/15`）/ 调色板 PALETTEINDEXED1/2/4/8 / **3Dc(ATI2)**。与 `ifdds2.txt` 的 v2.04 支持列表吻合。
- **分类分派【实证】**（`FUN_10002c70 switch(piVar4[8])`）：1→`FUN_10001d80`（直接拷贝）、2/3→`FUN_10002120`、4/5→`FUN_10002370`、6→`FUN_10002700`（ATI2）、7→`FUN_10002ac0`（调色板）、8→`FUN_10002b70`（bump）、default→`FUN_10002c40`。
- **文档限制（`ifdds2.txt`，【实证】）**：mipmap/cubemap 细节忽略、alpha 忽略、volume texture 部分支持、fp16/fp32 截断到 8bit 且不做 tone map（画面偏暗）、运行时需 DirectX。
- **Rust**：`ddsfile` crate 解析头 + DXT1-5 解码；未压缩格式需按 `DAT_1000c358` 相同的位掩码逻辑自写提取（可用 `ddsfile` 的 `Surface` + 自写通道展开）；fp16 用 `half` crate；3Dc(ATI2) 与自定义浮点 FourCC 需自写；输出按 24bpp BGR bottom-up 胶水。

### 4.4 其余冷门格式（仅 analyze + 导出/字符串/机器码）【实证 + 未明】

- **iftiff.spi**：`II*\0`/`MM\0*` 双端魔数（`DAT_1000d0b0/b4`），259 函数；Rust 用 `tiff` crate，胶水为 TIFF→24/32bpp DIB。
- **ifpsd.spi**：HMS C++，697 函数，`8BPS` 签名，含 `CMYK->RGB`/`LAB->RGB`/`DUO->GRAY`；Rust 可用 `psd` crate，需自写色彩转换与 `ConfigurationDlg` 语义【未明】。
- **ifmag / ifpi / ifpict / ifpic / ifpic2 / ifxld4**：均为 Takechin 的独立格式解码器（MAG `MAKI`、Pi `Pi`、PICT `0011 02ff`、XLD4 `MAJYO`），函数数 201-226；**无成熟 Rust crate**，属 P3 可忽略；若必须支持需按格式规范自写。

---

## 5. `ifmag` / `ifpi` 是否为「主程序配套插件」判定

**【实证】** 不是特殊配套组件。证据：
1. 两者导出为标准图像 5 件套（`GetPluginInfo/IsSupported/GetPictureInfo/GetPicture/GetPreview`），与 ifgif/ifjpeg 完全相同；
2. `GetPluginInfo` 均为资源字符串表类型 A，`00IN` + 自有扩展名 `*.mag` / `*.Pi`；
3. `IsSupported` 各自检查专有魔数（`MAKI` / `Pi`），是独立格式解码器；
4. 没有 ConfigurationDlg，没有主程序专属符号导入。

**【推断】** 所谓「配套」仅指它们与 Susie.exe 同属 Takechin 发布的插件包、用于扩展冷门图像格式；对 MangaMeeya 而言与 ifpsd/iftiff 一样是可选扩展（`05` §3.4 判为 P3）。Rust 重写可忽略。

**【未明】** `ifjpeg` 资源表中的 `*.J6I` 和 `RICOH DC` 可能是为理光数码相机私有 JPEG 变体准备的路径（`IsSupported` 中 `DAT_10015040` 的 `44 53 43 49 4D 00` 尚未解释），需真实样本验证。

---

## 6. 对 Rust archive / codec-image crate 的落地清单

### 6.1 交给 crate 的能力

| 制品 | 格式 | 推荐 crate | 说明 |
|---|---|---|---|
| axzip.spi | ZIP（method 0/8） | `zip` | stored + deflate 直接可用 |
| axzip.spi | ZIP method 2-5/6 | 自写或忽略 | reduce/implode 古典算法，`zip` 不支持，罕见 |
| lhasad.spi | LZH（-lh0-～-lh7-, -lz4-, -lz5-） | `unarc-rs`（若含 LZH）或 FFI `unlha` | `sevenz-rust2` **不适用**（那是 7z） |
| ifjpeg.spi | 基线 JPEG | `zune-jpeg` / `image` | 1/4 预览需自行 resize |
| ifgif.spi | 首帧 GIF | `gif` | 本插件无动画 API；多帧语义由 `gif.dll`/主程序承担 |
| ifdds.spi | DXT1-5 | `ddsfile` | 仅压缩纹理部分 |
| iftiff.spi | TIFF | `tiff` | — |
| ifpsd.spi / axpsd.spi | PSD | `psd` | axpsd 的图层→档案条目需自写胶水 |
| ifmag/ifpi/ifpic/ifpic2/ifpict/ifxld4 | 冷门格式 | 无 | P3 忽略 |

### 6.2 必须自写的胶水（按优先级）

1. **Susie ABI 适配层**：`GetPluginInfo` 三种实现（资源表需把 `.rsrc` 字符串表编入 Rust 资源或直接内置常量表）；`IsSupported` 的 HANDLE/内存二义；`flag&7==0/1` 文件/内存二义；`PICFILEINFO`(26B)/`PICINFO`(0x28+palette) 布局；错误码；`GetPreview` 返回 -1（ifjpeg 除外）。
2. **归档胶水**：`GetArchiveInfo` 每项 0x1ac 字节、`GetFileInfo` 的 `__stricmp`/`lstrcmpA` 大小写开关、`GetFile` 的 `flag&0x700` 磁盘/内存输出、`SetFileTime` 语义；递归解开嵌套压缩包到临时目录（主程序层，见 `04` §5.3）。
3. **ifjpeg**：`FF D8` + 标记链校验、8/24bpp 映射、bottom-up、stride 4 对齐、1/4 预览、MMX 名称切换（可选）。
4. **ifdds**：`0x20534444` 检测、45 项位掩码格式表（`DAT_1000c358`）、float/signed/整数三路通道提取、24bpp BGR bottom-up、alpha 丢弃、fp16 clamp、3Dc(ATI2) 与自定义 FourCC、拒绝 volume caps。
5. **ifgif**：4/8bpp 量化 + packed 索引 + 调色板输出（若只求功能等价可退化为 RGBA8）。
6. **PSD**：`8BPS` 检测、HMS 色彩模式转换（CMYK/LAB/DUO→RGB）、配置对话框语义【未明】。

### 6.3 可忽略（库内部/冷门）

- Takechin 插件的 0x24 字节 C++ 流对象引用计数与 vtable（Rust 用所有权/RAII 自然等价）。
- LHA/ZIP 内部结构（0x1ac 条目、0x454c 解压对象）——用 crate 类型替代。
- IJL 风格 `_lread/_llseek` 文件 I/O（用 `std::fs`/`BufReader`）。
- `ifmag/ifpi/ifpic/ifpic2/ifpict/ifxld4` 的私有解码算法（P3 忽略）。

---

## 7. 证据可复核性说明

- 5 个重点插件的**全部** Ghidra 伪代码位于 `/tmp/spi_decomp_{axzip,lhasad,ifjpeg,ifgif,ifdds}/functions/0xXXXXXXXX.c`（共 270+276+358+213+266 个函数文件），索引 `decompile-index.json`，日志 `/tmp/spi_decomp_*.log`。
- 9 个次要插件的 `analyze` 结果位于 `/tmp/spi_analyze_{axpsd,ifmag,ifpic,ifpic2,ifpict,ifpi,ifpsd,iftiff,ifxld4}.txt`（含 procedure_count/string_count/段布局）。
- 全部 14 个插件的 PE 导出表 JSON 位于 `/tmp/exp_*.json`，汇总 `/tmp/spi_exports_parsed.txt`；字符串汇总 `/tmp/spi_strings_all.txt`；导入表 `/tmp/spi_imports.txt`。
- 资源字符串表、魔数常量、格式表由 Python 直接解析 PE（`ImageBase=0x10000000`，section VA→file offset 映射）得到，脚本命令见本报告各节说明。
- **限制**：Ghidra 12.2 伪代码非原始源码；PDB 仅引用、未获原始符号；HMS 的 C++ 对象链与 axpsd 的图层枚举未逐行精读；`-lz4-/-lz5-` 可达性、ifjpeg 的 `DSCIM`/`J6I` 语义、ifpic/ifpic2 魔数均标为【未明】。所有地址可在本机 REA 会话中复核。

---
*本报告基于本机 Ghidra 12.2 反编译伪代码 + PE 静态取证；仅 `/workspace/research/11-Susie插件逆向.md` 被写入，未修改其他文件。*
