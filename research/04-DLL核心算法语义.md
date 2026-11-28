# 04 — 六个核心 DLL 的语义精读（Ghidra 伪代码实证）

> **研究方法**：精读 `/tmp/mm_extract/rea/decomp_{jpg,arc,png,gif,jp2,pdf}/functions/*.c`（Ghidra 12.2 伪代码），并对 PE 导出表/字符串表/导入表做交叉验证。所有结论均给出函数地址或数据地址以便复核。
>
> **深浅标注**：
> - 🟢 **精读**：完整读过该函数及其调用链，结论可靠。
> - 🟡 **部分精读**：读过入口与关键分支，库内部算法（LZW/DCT/小波/Huffman 等）未逐行跟，但语义边界已明确。
> - 🔴 **仅旁证**：由字符串/导出表/数据结构推断，已在文中说明依据。
>
> **核心判断（先给结论）**：6 个 DLL 全部是 **Susie 插件 ABI** 的实现（`GetPluginInfo` 第 0 项字符串 `"00IN"`/`"00AM"` 即 Susie 插件类型码，见 §1.2；仓库自带 `original/SusiePlugin/` 目录亦为旁证）。Rust 版的重头戏不是重实现编解码，而是**复现 Susie 胶水层 + 少数格式/动画/配置规则**；IJL/libpng/libjpeg2000/Xpdf 的算法细节全部可交给现代 crate。

---

## 1. 统一 ABI（Susie Plugin Interface）—— 最关键、必须复现

### 1.1 六 DLL 的插件身份与版本（🟢）

版本函数全部为常量返回，已逐一核对：

| DLL | 版本函数与地址 | 返回值 | 类型码（`GetPluginInfo[0]`） | 验证来源 |
|---|---|---|---|---|
| `jpg.dll` | `ijlGetLibVersion` `0x10013aa0`（返回结构体指针 `DAT_100ad290`） | IJL 库版本 | `"00IN"`（图像） | 主程序仅验证 `ijlInit/Read/Write/Free` 四符号存在（既有报告 §6.2） |
| `png.dll` | `GetDllVersion` `0x100010b0` | `1` | `"00IN"` | 主程序校验 `==1` |
| `gif.dll` | `GetDllVersion` `0x10005570` | `1` | `"00IN"` | 同上 |
| `jp2.dll` | `GetDllVersion` `0x10011df0` | `1` | `"00IN"` | 同上 |
| `pdf.dll` | `PdfGetVersion` `0x10037170` | `1` | `"00AM"`（**归档型**） | 主程序校验 `==1` |
| `arc.dll` | `ArcGetVersion` `0x10001480` | `4` | `"00AM"`（**归档型**） | 主程序校验 `==4` |

**重要**：`pdf.dll` 的类型码是 `"00AM"` 而非 `"00IN"`，即 PDF 在主程序眼里是「归档」（多页文档 = 多条目），与 `arc.dll` 同类。这解释了为何 PDF 走 `GetArchiveInfo/GetFileInfo/GetFile` 而非 `GetPicture*`（见 §7）。

### 1.2 `GetPluginInfo` —— 插件描述字符串表（🟢）

统一实现（以 png `0x10003f90` 为例）：`GetPluginInfo(index, buf, buflen)`，`index` 越界返回 0，否则 `lstrcpynA(buf, PTR_TABLE[index], buflen)` 并返回长度。各 DLL 的字符串表已从 PE 静态数据解出（表地址见下）：

| DLL | 表地址 | `[0]` 类型码 | `[1]` 名称 | `[2]` 扩展名过滤 | `[3]` 短名 | 条目数 |
|---|---|---|---|---|---|---|
| jpg | `0x100ad2d0` | `"00IN"` | `jpg susie plugin` | `*.jpg;*.jpeg` | `JPG` | 4 |
| png | `0x1002f060` | `"00IN"` | `png susie plugin` | `*.png` | `PNG` | 4 |
| gif | `0x1001a248` | `"00IN"` | `gif susie plugin` | `*.gif` | `GIF` | 4 |
| jp2 | `0x100bd2bc` | `"00IN"` | `jp2 susie plugin` | `*.jp2;*.j2k` | `JPEG2000` | 4 |
| pdf | `0x100630d8` | `"00AM"` | `pdf susie plugin` | `*.pdf` | `pdf` | 4 |
| arc | `0x100320c8` | `"00AM"` | `archive susie plugin` | `*.zip;*.cbz` / `*.rar;*.cbr` / `*.lzh;*.cbl` | `zip`/`rar`/`lzh` | **8**（3 组） |

**结论**：CBZ/CBR/CBL 只是 ZIP/RAR/LZH 的扩展名别名，不是独立格式（arc 字符串表 `[2]`/`[4]`/`[6]` 直接证实）。

### 1.3 统一导出函数签名与数据流（🟢）

图像插件共同的 5 个 Susie 标准入口（以 png 为例，地址见括号）；`arc/pdf` 因是归档型走各自的扩展 API。

```
int  GetPluginInfo(uint index, LPSTR buf, int buflen);          // png 0x10003f90
BOOL IsSupported  (void* source, uint flag);                    // jpg 0x10020270 / arc 0x100063f0 / pdf 0x1000d030
void CheckPicture (IStream* stream);                            // png 0x10002f90 / gif 0x1000baa0 / jp2 0x10010a00
byte GetPictureInfo(void* buf, long len, uint flag, PICFILEINFO* out); // png 0x100040c0 / jpg 0x100202f0 / gif 0x1000c1c0 / jp2 0x10012820
void GetPicture    (void* buf, long len, uint flag, HANDLE* pInfo, HANDLE* pPixels, ...); // png 0x100041c0 / jpg 0x10020430
int  GetPreview    (...);                                       // 全部返回 -1（见下）
```

**输入源二义性（胶水，必须复现）**：所有 `buf/len/flag` 入口都用 `if ((flag & 7)==0)` 区分两种模式：

- `flag & 7 == 0` → `buf` 是**文件名字符串**（jpg `0x100202f0:34-51`、jp2 `0x10012820:34-42` 保留 `buf` 并把 `ijlRead` 模式设为 IJL_READ_FILE / 构造文件流）。
- `flag & 7 != 0` → `buf` 是**内存中的整个文件字节**，`len` 是长度（构造「内存流」：png `FUN_10001d50` `0x10001d50:30-49`，`piVar3[8]=buf 指针, [2]=len`，vtable `PTR_FUN_1002517c`）。
- **坑**：png/gif 在 `flag&7==0` 时把 `buf/len` 直接清零（`png 0x100040c0:34-38`、`gif 0x1000c1c0:26-30`），即**不支持文件名模式**；jpg/jp2 支持。Rust 兼容层至少要正确处理主程序实际使用的「内存模式」。
- 另有特例：`IsSupported/CheckPicture` 的输入若高 16 位为 0 则被当作 **Win32 HANDLE**，用 `ReadFile(h, buf, 0x800)` 读前 2 KB 再检测（jpg `0x10020270:37-43`、arc `0x100063f0:39-48`、pdf `0x1000d030:...`）；否则当作内存指针。

**`GetPreview` 全部是空桩**：`jpg 0x100206c0`、`png 0x10004400`、`gif 0x1000c570`、`jp2 0x10012c30` 的函数体都只有 `return 0xffffffff`。Susie 标准要求实现但主程序并不依赖 → Rust 层直接返回失败即可（胶水，必须复现「返回 -1」而非报错）。

**错误码约定（胶水，必须复现）**：
- `GetPictureInfo` 成功返回 `0`，失败返回 `8`（`return -(iVar3!=0) & 8`，见 png `0x100040c0:72` / jp2 `0x10012820`）。
- `GetPicture` 在 png 侧返回 `0`（成功）/ `8`（分配失败）/ `4`（其它）；`jpg GetPicture` 返回 `byte` 错误码（4/8 等）。
- 内部 `FUN_10003060`（png）返回 `0` 成功，`0xfffffefe`（png 版本对象创建失败）、`0xfffffefd`、`0xfffffefc`（尺寸不匹配）、`99`（进度回调取消）等。

### 1.4 三个核心结构体的字段布局（🟢，逐字段由写入偏移推导）

#### (A) `PICFILEINFO` —— `GetPictureInfo` 的输出（26 字节，packed）

由 jpg `0x100202f0:54-76`、png `0x100040c0:54-62`、gif `FUN_1000c23b 0x1000c23b:32-44`、jp2 `0x10012820:54-62` 四处独立互证：

| 偏移 | 类型 | 含义 | 证据 |
|---|---|---|---|
| `0x00` | DWORD | 恒 0（保留） | `*param_4 = 0` |
| `0x04` | DWORD | 恒 0（保留） | `param_4[1] = 0` |
| `0x08` | DWORD | **宽度**（像素） | `param_4[2] = local_28`（aux[0]=width） |
| `0x0C` | DWORD | **高度**（像素） | `param_4[3] = local_24`（aux[1]=height） |
| `0x10` | WORD | 恒 0 | `*(undefined2*)(param_4+4)=0` |
| `0x12` | WORD | 恒 0 | `*(undefined2*)((int)param_4+0x12)=0` |
| `0x14` | WORD | **每像素位数 bpp**（8/24/32） | jpg switch：`case1/2/3→0x18, case4→8, case5/6→0x20` |
| `0x16` | DWORD | 附加指针（png 为注释 buffer 指针；jpg 恒 0） | `*(undefined4*)((int)param_4+0x16)=local_1c` |

#### (B) `PICINFO` —— `GetPicture` 的输出（**0x428 字节**：0x28 头 + 256×4 调色板）

由 `jpg GetPicture 0x10020430`、`png FUN_10004234 0x10004234:29-72`、`png FUN_10003060 0x10003060:253-265` 互证。头 0x28 字节布局：

| 偏移 | 类型 | 含义 | 证据 |
|---|---|---|---|
| `0x00` | DWORD | `dwSize = 0x28`（40） | `*puVar6 = 0x28`（jpg）/`*param_4=0x28`（png） |
| `0x04` | DWORD | 宽度（由 stride×8/bpp 反算） | `puVar6[1] = ((uVar3&~3)/bytesPerPixel)` |
| `0x08` | DWORD | 高度 | `puVar6[2] = local_1b44` |
| `0x0C` | WORD | 恒 1 | `*(undefined2*)(puVar6+3)=1` |
| `0x0E` | WORD | **bpp**（8/16/24/32 = `bytesPerPixel×8`） | `*(short*)((int)puVar6+0xe)=(short)local_1b60*8` |
| `0x10..0x24` | ... | 保留/灰度 palette 前的字段，全 0 | `param_4[4..9]=0` |
| `0x28..0x427` | 256×RGBA | 调色板（256 项×4B，正好填满 0x400） | `LocalAlloc(2,0x428)`；灰度图在 `0x29..0x2b` 填梯度 |

**关键 ABI 事实**：`GetPicture` 返回**两个 `LocalAlloc` 句柄**：`*pInfo` = 上面的 0x428 字节 PICINFO，`*pPixels` = 像素数据（png `0x10004234:29-30,56-57`，步幅 `stride = ((bpp×width+7)>>3 + 3) & ~3` 按 4 字节对齐）。Rust 版必须自己分配并返回这两个句柄（用 LocalAlloc 或兼容的内存），这是纯胶水。

#### (C) Aux `FILEINFO`（`LoadPictureInfo` 的第 3 出参，16 字节）

由 `png FUN_10003060 0x10003060:229-251`、`gif FUN_1000c23b:29-43` 推导：

| 偏移 | 类型 | 含义 |
|---|---|---|
| `0x00` | DWORD | 宽度（libpng `info[0]`） |
| `0x04` | DWORD | 高度（libpng `info[1]`） |
| `0x08` | DWORD | 格式标志（如 `0x40000020`/`0x10000001`/`0x18`/`0x20`，由色深/alpha 决定） |
| `0x0C` | DWORD | 注释字符串指针（`LocalAlloc` 复制，`local_1c[0xc]` 长度、`[0xe]` 数据） |

### 1.5 公共流对象（胶水内部，Rust 不必复现但需理解调用约定）（🟡）

5 个 DLL 都用一个 C++ 风格流对象：vtable 在 `[0]`、引用计数在 `[1]`、虚方法 `[+0x04]`=ReadByte、`[+0x10]`=??、`[+0x18]`=Read(buf,n)、`[+0x1c]`=Write、`[+0x20]`=??、`[+0x28]`=GetSize、`[+0xcc]`=render。所有导出函数开头都 `refcount++`、结尾 `refcount--`，归零调用 `(*vtable)()` 析构（遍布所有函数，例：`png GetPictureInfo 0x100040c0:45-51,64-70`）。**这是库内部 RAII 模式，Rust 直接用 RAII/Drop 自然等价，不必逐函数复现。**

---

## 2. `jpg.dll` —— Intel IJL 薄封装（🟡）

- **定位**：导出 `ijlInit 0x10011b70 / ijlFree 0x100122d0 / ijlRead 0x10012a60 / ijlWrite 0x100132d0 / ijlGetLibVersion 0x10013aa0 / ijlErrorStr 0x10013ab0` 全部是 IJL API 原样转发（函数体即是 IJL 实现，约 0x10011b70–0x10013ab0 连续代码）。主程序只检查这 4 个符号是否存在（既有报告 §6.2）。
- **数据流**：`GetPictureInfo`（`0x100202f0`）→ `ijlInit(&jpgcore)` → 按 flag 设 filename 或 memory 字段 → `ijlRead(core, IJL_READ_FILE=0 或 IJL_READ_MEMORY=1)` → 读 `core.width/height/colorspace` → 填 `PICFILEINFO`（bpp 由 IJL colorspace 枚举映射）；`ijlFree` 收尾。
- `GetPicture`（`0x10020430`）额外用 `param_6/param_7` 作为 region 参数（设 `ijlRead` flag `|=0x200`），输出像素字节序为 IJL 的 BGR/BGRA（库内部，可忽略）。
- **胶水 vs 库内部**：唯一必须复现的胶水是「扩展名 `*.jpg;*.jpeg`、SOI 检测 `FF D8`（`IsSupported 0x10020270:45-48`）、`PICFILEINFO` bpp 映射」。JPEG 解码本身（DCT/Huffman/颜色转换）交 crate。
- **Rust**：`zune-jpeg` 或 `image` 的 jpeg 解码；IJL 的 region 参数用 `zune-jpeg` 的缩放/ROI 或外部 resize 替代。

---

## 3. `png.dll` —— libpng + zlib（🟡）

- **签名检测**：`CheckPicture`（`0x10002f90`）从流读 8 字节 → `FUN_10004410(0x10004410:36-43)` 与硬编码 `89 50 4E 47 0D 0A 1A 0A` 做逐字节比较，不相等走 `memcmp` 风格返回非 0。胶水，必须复现「8 字节 PNG 魔数」。
- **核心 `FUN_10003060`**（`0x10003060`，🟢 精读）：
  - 调 `FUN_10005780("1.2.5",...)` 创建 libpng 对象（`"1.2.5"` 是**调用方编译时 png.h 声明版本**；**第八轮 30 报告实证内嵌 libpng 实为 1.2.6**——库内版本检查串在 `png_functions/0x10004a80.c:52` 为 `"1.2.6"`，传入 1.2.5 因同属 1.2.x 兼容分支放行；本处原"内嵌 1.2.5"归因已更正）。
  - gamma 处理：`0.45455`/`2.2` 常量（`0x10003060:93-109`），`if (0.05 < |gamma*2.2-1|)` 时对每个调色板项做 gamma 校正（`FUN_10018fe0/FUN_10018f1c`）。
  - 透明度：`local_1c[0x19] & 1/2/4` 三种位（tRNS / alpha / palette alpha），分别调用 `FUN_10005e90/FUN_10005ea0/FUN_10005870` 设置。
  - 调色板：按位深 `local_20 ∈ {1,2,4,8}` 生成 `2^bitdepth` 项梯度（`0x10003060:158-167`），或读取 PNG palette（`0x10003060:185-200`）。
  - 尺寸校验：`*picinfo[+0xe] != bpp || picinfo[+4] < width || picinfo[+8] < height` → 返回 `0xfffffefc`（`0x10003060:267-270`）。
  - 逐行输出：**从下往上**拷贝（`((height - y - 1)*stride + dst)`，`0x10003060:281-283`），即输出为 bottom-up DIB 布局。
  - 回调 `param_6`（进度/取消）每行使 `(*callback)(y, height, ctx)`，非 0 → 返回 99（取消）。
- **Rust**：`png` crate。必须自己复现的胶水：PNG 魔数检测、`PICFILEINFO/PICINFO` 结构填充、**bottom-up 行序**、stride 4 字节对齐、gamma 与 tRNS 语义（png crate 输出 RGBA8 后自行处理）、取消回调。libpng 内部（CRC/zlib）可忽略。

---

## 4. `gif.dll` —— 自实现 GIF（🟢 精读，动画是重点）

### 4.1 块解析器（胶水，必须复现）（`FUN_100046b0` `0x100046b0`）

按 GIF 规范读块首字节并分派：

| 块首字节 | 处理 | 证据 |
|---|---|---|
| `0x21 '!'` 扩展引头 | 再读 label：`0xF9`→GCE(`FUN_10003fd0 0x10003fd0`)、`0xFE`→注释(CommentBlock)、`0xFF`→应用扩展(`FUN_10004320 0x10004320`，NETSCAPE 循环)、`0x01`→纯文本(`FUN_100044e0`) | `0x100046b0:33-...` switch |
| `0x2C ','` 图像分隔符 | 分配 **0x428 字节 ImageBlock**，`vftable=ImageBlock::vftable`，字段清零 | `0x100046b0:...` |
| `0x3B ';'` trailer | 终止块 | 同上 |

### 4.2 帧存储与帧数（🟢）

- 帧记录定长 **0x458 字节**，连续存放在一个动态数组里：`GifGetFrameNum` 的底层 `FUN_1000b3d0`（`0x1000b3d0`）计算 `frameCount = (*(end) - *(start)) / 0x458`（`this+0x418`=start，`this+0x41c`=end，`this+0x414`=数组基址）。
- `GifGetFrameNum`（`0x1000bdb0`）→ `FUN_1000b330`（Open）→ `FUN_1000b3d0`（取帧数）→ `FUN_10009d00`（Close）。
- **Rust**：用 `gif` crate 的 `GifDecoder::num_frames()` 等价替代；「0x458 记录」是库内部，不必复现。

### 4.3 帧延迟 `GifGetDelayTime`（🟢）

- `GifGetDelayTime(handle, frameIndex)`（`0x1000be30`）→ `FUN_1000b4b0`（`0x1000b4b0`）→ `FUN_10005e80`（`0x10005e80`）：边界检查 `0 <= index < frameCount`，然后 `return *(uint16*)(frameRecord + 0x434)`。
- **直接返回 GIF GCE 中的 uint16 延迟值（单位 1/100 秒）**，`FUN_10005e80` 中未做任何 ×10 换算（已核对整函数）。越界/失败返回 0。
- **Rust 胶水**：`gif` crate 的 `Frame::delay()` 返回 `Delay::Cs(n)`，直接取 `n` 即可；这就是必须复现的「延迟单位」。

### 4.4 透明色 / 隔行 / 局部色表 / 处置方法（🟢）

帧记录（0x458）关键偏移：`+0x08` left、`+0x0A` top（`ushort`），`+0x0C` height、`+0x0E` width（`ushort`），`+0x10` 调色板颜色数，`+0x14` 起 RGBA 调色板；`+0x420` 标志字节；`+0x434` 延迟；`+0x436` 透明色索引；`+0x437` 标志字节。

- **局部色表**：`FUN_100065e0`（`0x100065e0`）`if (*(byte*)(frame+0x420) & 0x80) pvVar4 = frameRecord;` —— 该位置为 1 时**改用本帧调色板**而非全局（全局在 `this+0x10`）。
- **隔行**：`FUN_10005aa0`（`0x10005aa0`）`if ((*(byte*)(this+0x420) & 0x40)==0)` 走普通路径 `FUN_10004fb0`；否则用 4 趟交织表 `starts={0,4,2,1}, steps={8,8,4,2}`（`aiStack_2c9a8[4..7]` 与 `[0..3]`，`0x10005aa0` 中 `for puVar12<4` 循环）——**标准 GIF interlace**，胶水必须复现（crate 已自动处理）。
- **透明色**：`FUN_10005aa0` `if ((*(byte*)(this+0x437) & 1)!=0)`，透明索引 `= *(byte*)(this+0x436)`；在 `else` 分支逐像素比较，透明像素**不写入**（保留背景）(`0x10005aa0` 透明分支)。
- **处置方法（disposal）**：`FUN_100065e0` `switch (*(byte*)(prevFrame+0x437) >> 2 & 7)`：`case 0/1` 不处理（叠加）；`case 2` 恢复背景色；`case 3` 恢复前一帧（递归 `FUN_100065e0(this, ..., index-2)`）。这是动画正确合成的核心胶水（🟢）。

### 4.5 `LoadPicture` 与动画写入 API（🟢）

- `LoadPicture(handle, PICINFO*, pixels, frameInfo)`（`0x1000bf40`）→ `FUN_1000b700`（`0x1000b700`）：从 `frameInfo+8` 取帧索引；硬约束 **`PICINFO[+0xe] == 0x20`（必须 32bpp 输出）**，且 GIF 画布宽高 ≤ 输出 buffer，否则返回 `-0x105`（`0x1000b700:... uVar3==0x20 检查`）；帧索引越界返回 `-0x104`。
- `GifAddFrame`（写入侧，`0x1000bfd0` → `FUN_1000b8b0 0x1000b8b0`）：把 24/32bpp 帧转成索引色 —— 先用 `FUN_10002740` 统计颜色，再循环 `iVar4=2; while ((1<<depth) <= paletteCount) depth++`（上限 8），动态选择 **2..8 位色深**，最后 `FUN_1000aaf0` 做 LZW 编码。
- `GifWriteOpen/WriteClose`（`0x10009bd0/0x10009b50`）管理写入上下文（`&DAT_1001afdc`）。
- **`CheckArchive`（`0x1000bba0`）**：解析 GIF 后 `(end-start)/0x458 < 2 → 非归档；>=2 → 视作归档`（`0x1000bba0` 中两次分支）。**即多帧 GIF 被当作「书库」（多页）暴露给主程序** —— 这是必须在 Rust 层复现的高层语义：动画 GIF 要提供「帧数=N」的归档接口。
- **Rust**：`gif` crate（`GifDecoder` + `Frame`）。必须自己写的胶水：多帧 GIF→归档语义、`GifGetDelayTime` 返回 Cs 数值、32bpp 输出约束、disposal 合成（crate 的 `Frame::buffer` 需按 disposal 手动合成）、GifAddFrame 的自动色深量化。LZW 本身交 crate。

---

## 5. `arc.dll` —— 7-Zip + bzip2 + zlib 封装（🟢 胶水精读 / 🟡 库内部）

### 5.1 支持的格式与实现构成（🟢）

- 内部注册 3 个格式处理器，ID 由 `GetFileInfo`（`0x10006e80`）写死：`local_474[0]==1→"ZIP"`, `==2→"RAR"`, `==3→"LHA"`（`0x10006e80` 中 `lpString2` 赋值段）。CBZ/CBR/CBL 只是扩展名别名（§1.2）。
- 字符串与导入表取证：
  - **LZH 方法**：`-lh0-` 到 `-lh7-`、`-lz4-`、`-lz5-`、`-lzs-`、`-lhd-`（LHA 各种压缩法）。
  - **bzip2**：`bzip2/libbzip2 ... jseward@bzip.org`（Julian Seward 的 libbzip2，1.0.x 时代）。
  - **zlib**：`deflate 1.2.1 Copyright 1995-2003 Jean-loup Gailly` / `inflate 1.2.1 ... Mark Adler`（内嵌 zlib 1.2.1）。
  - **7-Zip**：字符串 `7zip.dll`、PDB 路径 `c:\Documents and Settings\admin\My Documents\MyProgram\7zip\Release\7zip.pdb`；导入表含 `LoadLibraryA/GetProcAddress/GetModuleHandleA` → **运行时动态加载 `7zip.dll`** 处理 ZIP/RAR（该 DLL 未随本次制品提供）。
- `CheckArchive`（`0x10004d50`）→ `FUN_10004380`（`0x10004380`=Open+探测）；`IsSupported`（`0x100063f0`）构造流后调 `CheckArchive`。探测通过遍历注册的处理器虚方法完成（`FUN_100035e0 0x100035e0`：遍历 `this+4` 数组、`count=(this+8 - this+4)>>2`，逐个 vtable 探测）。**具体魔数判断（PK\x03\x04 / Rar! / LZH 头）在处理器虚方法内，属库内部，可用 crate 自行判断**。
- **Rust**：`zip` + `sevenz-rust`（7z）+ 自写 RAR 解码（`rar` crate 不成熟，5.0 可考虑外部工具/rarfile 绑定）+ LZH 需自实现或绑定（如 `lzh-rs` 稀缺，可 FFI `unlha`）。CBZ/CBR/CBL 按 ZIP/RAR/LZH 处理。

### 5.2 文件信息结构与输出（🟢）

- `ArcGetFileInfo`（`0x10004ef0`）从内部 0x468 结构拷贝 **14 个 DWORD（56 字节）** 到输出，再 `lstrcpynA(out+0x38, filename, 0x400)` —— 即 `ARC_FILEINFO` = `{14 dwords; char name[1024]}`。
- `GetFileInfo`（Susie 用，`0x10006e80`）输出 `FILEINFO`：`+0x00` 格式名 `"ZIP"/"RAR"/"LHA"`、`+0x08` 档案内路径指针、`+0x0C/+0x10` 尺寸、`+0x14` **Unix 时间戳**（`__aulldiv((FILETIME-116444736000000000), 10^7)`）、`+0x18` 截断到 200 字符的文件名。`flag & 0x80` 切换 `lstrcmpiA`（不区分大小写）/ `lstrcmpA`。
- `GetArchiveInfo`（`0x10007530`）输出数组，每项 **0x1ac 字节**，内部条目 0x458 字节；`LocalAlloc` 返回。
- `ArcGetComment`（`0x100052e0`）→ `FUN_10004170`（`0x10004170`）调虚拟方法 `(*vtable+0x14)` 取注释，用 `LocalAlloc(len+1)` 复制返回 —— 注释存在架构里（ZIP 注释等）。**Rust 胶水**：需从各格式读取注释并返回。
- `ArcExtractFile`（`0x100050d0`）按 0x1000 字节块循环读并写到输出流（`(*out_vtable+0x1c)(buf)`），`param_4+8` 为进度/取消回调（返回非 0 中止，输出 `0x40`）。

### 5.3 「书库内书库」（嵌套压缩包）—— 在主程序而非 arc.dll（🔴，重要结论）

- 在 `arc.dll` 全部 865 个函数的伪代码中**未发现** `GetTempPath/CreateFile/DeleteFile` 等临时文件 API（仅 `ReadFile/WriteFile/GetFileSize/SetFilePointer`）；arc.dll 只提供「枚举 + 取流 + 提取」。
- 反证在主程序 `MangaMeeya.exe`：字符串含 **`MangaMeeya_Temp`**、`(extracts to temp. directory first)`、`GetTempPathA`、`save.tmp`（已用 PE 字符串提取核实），与既有报告 §4.2 的文档结论一致。
- **实现路径**：主程序先用 `GetTempPathA` 得到临时目录，建 `MangaMeeya_Temp`，把压缩包内容解到该目录；当目录里仍含压缩包时递归解开，直到得到图像。
- **Rust 胶水（必须复现）**：实现递归解压到临时目录（名 `MangaMeeya_Temp`）、循环直到无归档、清理策略。这是主程序层逻辑，不是某个 crate 能直接提供的。

---

## 6. `jp2.dll` —— 自实现 JPEG2000（🟢 边界精读 / 🟡 小波内部）

### 6.1 支持的 codestream 标记（🟢）

`FUN_10010310`（`0x10010310`）是标记白名单 switch，返回被识别的 marker：

```
SOC FF4F | SIZ FF51 | COD FF52 | COC FF53 | TLM FF55 | PLM FF57 | PLT FF58
QCD FF5C | QCC FF5D | RGN FF5E | POC FF5F | PPM FF60 | PPT FF61 | CRG FF63
COM FF64 | SOT FF90 | SOP FF91 | EPB FF92 | SOD FF93 | EOC FFD9
```

### 6.2 **识别但忽略**的标记（🟢，关键能力边界）

主 codestream 解析器 `FUN_1000bca0`（`0x1000bca0`）的 switch：

- **main header**（到 SOT 前）：真正解析 `0xFF52 COD→FUN_100068c0`、`0xFF53 COC→FUN_10006c80`、`0xFF5C QCD→FUN_100071a0`、`0xFF5D QCC→FUN_100076c0`、`0xFF64 COM→FUN_10007770`；而 **`0xFF55 TLM / 0xFF57 PLM / 0xFF5E RGN / 0xFF5F POC / 0xFF60 PPM / 0xFF63 CRG` 被 `break` 空跳过**（`0x1000bca0` 的 `case 0xff55: ... case 0xff63: break;`）。
- **tile-part header**（SOD 前）：解析 COD/COC/QCD/QCC/COM；`0xFF58 PLT / 0xFF5E RGN / 0xFF5F POC` 忽略；`0xFF61 PPT→FUN_100061f0`；其它 marker → 抛异常。
- 强制检查：main header 未出现 COD/QCD 分别抛错误 `0x19`/`0x23`（`0x1000bca0` 中 `this+0x1912c`/`+0x1a4da` 检查）。
- **结论**：**不支持 ROI（RGN）、渐进顺序变更（POC）、分量配准（CRG）、包长/片长标记（PLM/TLM/PLT）**；只支持每 tile 固定 progression order。**多 tile-part 支持有限**（伪代码在解码第 2 个 tile-part 后跳到 `LAB_1000bfe8` 抛错误 6，可能是 Ghidra 循环展开假象，需实测）。
- JP2 容器支持：字符串 `ERROR: JP2 Header Super box was not found before Codestream box.`、`Brand field ... incompatible with JP2 mode.`、`Minor version field in FileType box is not equal zero.` → 解析 `ftyp/jp2h/jp2c` box，校验 brand 与 minor version；`JP2UnsuppDecodeException` 表明不支持特性会抛异常。

### 6.3 COD 字段校验（`FUN_100068c0` `0x100068c0`，🟢）

| COD 字段 | 存储偏移 | 约束 |
|---|---|---|
| progression order | `this+0x1912e` | `<=4`，即 5 种标准顺序全部支持 |
| layers | `this+0x19130` | `!=0` |
| MCT | `this+0x19132` | `<2`（0/1） |
| decomposition levels | `this+0x19133` | `<=0x20`（≤32） |
| code-block w/h 指数 | `+0x19134/+0x19135` | 各 `(x&0xf)<9`（≤8） |
| **transform** | `this+0x19137` | `<2` → **0=9/7 不可逆，1=5/3 可逆都支持** |
| precincts | `+0x19138...` | 若 SOP 标志且分解层数>0，逐层读取 |

- 签名检测 `CheckPicture`（`0x10010a00`）分配 **0x28128 字节**解码上下文，`FUN_1000c120(this, stream)` 探测；支持文件名/内存两种模式（§1.3）。
- **Rust**：`openjpeg` crate（支持 9/7、5/3、多 progression、JP2 box）。胶水：用 `GetPictureInfo` 的 `PICFILEINFO`（bpp 填 8/16/24/32）对接；若需「严格复现不支持 RGN/POC/CRG 时报错」的行为，需在调用前扫描 codestream marker 主动拒绝（一般不需要，openjpeg 更宽容是超集）。

---

## 7. `pdf.dll` —— Xpdf（🟢 胶水精读 / 🔴 Xpdf 内部）

### 7.1 版本与身份

- 插件版本 `PdfGetVersion()==1`（`0x10037170`）；类型码 `"00AM"`（归档型）。
- Xpdf 版本：无明确版本字符串；字符串 `"-- the config file format has changed since Xpdf 0.9x"` 表明 **≥ Xpdf 1.0 系列**；结合 2005 年制品与安全处理器风格，推测 **Xpdf 3.0x 定制分支**。该分支带主程序私有扩展 `displayFontGDI/loadType/loadScale`（非标准 Xpdf 选项）。**这是诚实的标注：精确小版本无法从现有制品确定。**
- 格式检测 `IsSupported`（`0x1000d030`）`_strncmp(buf, "%PDF", 4)==0`（胶水，必须复现）。

### 7.2 `xpdfrc` 配置（🟢，必须复现）

随制品提供 `original/xpdfrc`（Shift-JIS），有效条目：

```
cMapDir Adobe-Japan1 "C:\Program Files\Adobe\Acrobat 7.0\Resource\CMap"   # CMap 字体目录
displayFontGDI MS-Gothic "..." / 其他 3 条                                  # GDI 字体替换（私有扩展）
loadType   0        # 0=按页渲染；1=按内嵌图像提取（私有扩展，仅 Susie 模式有效）
loadScale  100      # 读取缩放百分比（私有扩展，仅 Susie 模式有效）
```

- `loadType` 分支在 `PdfLoadImageInfo` 底层 `FUN_1000c4e0`（`0x1000c4e0`）：`loadType==0` → 生成 `page%04d.bmp`，取页宽高写 `out+0x104/+0x108`；`loadType==1` → 枚举页内图像（读 `Width/Height/BitsPerComponent/Length` 字典项），用图像名做文件名。
- **Rust 胶水**：必须自己解析这个扩展的 xpdfrc（尤其 loadType/loadScale 和 GDI 字体映射的语义）；Xpdf 本身的配置解析（标准选项）可由 crate 或忽略。

### 7.3 `PdfLoadImagePage` 的 DPI / 缩放（🟢，关键数学）

`PdfLoadImagePage(handle, page, double scale, ...)`（`0x1000cfa0`）→ `FUN_1000cc40`（`0x1000cc40`）：

1. 取页宽/高（point）：`FUN_10005f50`=getWidth、`FUN_10005f10`=getHeight；**旋转 90°/270°（页面 rotation=0x5a/0x10e）时交换宽高**（`0x1000cc40:... iVar4==0x5a||0x10e 分支`）。
2. `w = ROUND(pageW × scale)`、`h = ROUND(pageH × scale)`（`FUN_10001050` = `(int)ROUND(double)`，`0x10001050` 已核对）。
3. **像素上限**：若 `w*h > 4,000,000`，则 `scale = sqrt(4e6/(pageW*pageH))` 并重算 `w,h`（`0x1000cc40` 的 `if (4000000 < iVar3*iVar2)` 分支）——**硬编码 400 万像素封顶**。
4. 输出 `*param_7=w, *param_8=h`；渲染 DPI = `scale × 72`（`FUN_10034d20(..., param_3*72.0, ...)`）。
5. 结论：`scale` 实为「相对 72 DPI 的倍数」（xpdfrc `loadScale 100` → scale=1.0 → 72 DPI → 像素数=页 point 数）。**胶水必须复现：宽高=round(point×scale)、400 万像素封顶、90/270 旋转交换、DPI=scale×72**。

### 7.4 其它导出与数据流

- `PdfOpen 0x1000cf20 → FUN_1000bcb0`（`0x1000bcb0`）：按文件名在缓存中查找/新建 PDF 文档对象，内部传入 `xpdfrc` 路径（`param_3[0]/[1]` 两个字符串：配置文件与全局配置），失败返回负错误码。
- `PdfClose 0x1000cf50`、`PdfLoadImageInfo 0x1000cf60`、`PdfLoadImageFile 0x1000cf70`、`PdfGetOutline 0x1000cfe0`、`PdfWriteOpen/Close 0x1000b4c0/0x1000bca0`、`PdfSaveImageFile 0x1000b4d0`、`PdfSetOutline 0x1000b4e0` —— 大纲/写回/保存的扩展 API（🟡 入口已读，Xpdf 内部未逐行跟）。
- **Rust**：`pdfium-render`/`mupdf-rs`/`lopdf`+自渲染。胶水：`%PDF` 检测、归档型多页接口、xpdfrc 扩展解析、上述 DPI/封顶/旋转数学、大纲与写回（按需要）。Xpdf 解析/渲染内部交 crate。

---

## 8. Rust 替代方案对照表（DLL → crate + 必写胶水）

| DLL | 推荐 crate | **必须自己写的胶水** | 可忽略（库内部） |
|---|---|---|---|
| `jpg.dll` | `zune-jpeg` / `image` | `FF D8` 检测、`*.jpg;*.jpeg`、`PICFILEINFO` bpp 映射、region 参数语义 | IJL DCT/Huffman/颜色转换、IJL 结构布局 |
| `png.dll` | `png` | 8 字节魔数检测、bottom-up 行序、stride 4 对齐、gamma/tRNS、`PICINFO` 0x428 布局、取消回调 | libpng 1.2.6 + zlib 1.1.4 内部（30 报告更正原 1.2.5/1.2.1）、CRC |
| `gif.dll` | `gif` | **多帧→归档语义**、`GifGetDelayTime`(Cs 原值)、32bpp 输出约束、disposal 合成、GifAddFrame 自动色深量化 | LZW、块解析内部、0x458 记录布局 |
| `arc.dll` | `zip`+`sevenz-rust`+（RAR/LZH 绑定或自实现） | 扩展名别名 CBZ/CBR/CBL、`ARC_FILEINFO`/`FILEINFO` 布局、注释、Unix 时间戳、**书库内书库递归解压到 `MangaMeeya_Temp`** | 7-Zip/bzip2/zlib 内部、处理器 vtable |
| `jp2.dll` | `openjpeg` | marker 白名单（可选严格拒绝 RGN/POC/CRG）、`PICFILEINFO` 对接、JP2 box brand 校验 | 小波 9/7 & 5/3、EBCOT、码块 |
| `pdf.dll` | `pdfium-render`/`mupdf-rs`/`lopdf` | `%PDF` 检测、归档型多页接口、**xpdfrc 扩展解析(loadType/loadScale/displayFontGDI)**、**DPI/400万像素封顶/旋转交换**、大纲/写回 | Xpdf 解析/渲染/字体、安全处理器 |

---

## 9. 「库内部」与「胶水逻辑」总清单

### 9.1 必须复现（胶水，Rust 层自己写）
1. **Susie ABI 全层**：`GetPluginInfo`（类型码/扩展名）、版本校验、`GetPictureInfo`→`PICFILEINFO`(26B)、`GetPicture`→双 `LocalAlloc` 句柄(PICINFO 0x428 + 像素)、错误码（GetPictureInfo 失败=8）、`GetPreview` 恒返回 -1、flag&7 输入二义性、流引用计数 RAII（用 Rust Drop 自然等价）。
2. **格式识别**：JPEG `FF D8`、PNG 8 字节魔数、GIF 块解析、JP2 brand、PDF `%PDF`。
3. **GIF 动画**：帧数、延迟(Cs)、透明/隔行/disposal、多帧→归档、32bpp 硬约束。
4. **arc**：ZIP/RAR/LZH(+CBZ/CBR/CBL) 识别、`ARC_FILEINFO`/`FILEINFO` 布局、注释、时间戳、**书库内书库递归临时解压（`MangaMeeya_Temp` + `GetTempPathA`）**。
5. **PDF**：xpdfrc 扩展项、`loadType` 双模式、`scale×72` DPI、400 万像素封顶、90/270 旋转交换。
6. **jp2（可选严格模式）**：识别但忽略 RGN/POC/CRG/TLM/PLM；COD 字段校验边界。

### 9.2 可忽略（交给 crate）
- 所有 DCT/LZW/PNG filter/zlib/DEFLATE/bzip2/小波/EBCOT/Huffman/Xpdf 解析算法。
- 各库内部对象布局（IJL JPGCORE、libpng info_struct、GIF 0x458 帧记录、arc 0x458 条目/0x1ac 输出、JP2 0x28128 上下文、Xpdf 文档对象）——Rust 用 crate 自己的类型即可。
- 引用计数 vtable、临界区、SEH 异常框架 —— Rust 用所有权/RAII/Result 自然替代。

---

## 10. 证据索引（地址速查）

| 主题 | 函数/数据地址 |
|---|---|
| Susie 类型码字符串表 | jpg `0x100ad2d0` / png `0x1002f060` / gif `0x1001a248` / jp2 `0x100bd2bc` / pdf `0x100630d8` / arc `0x100320c8` |
| `PICFILEINFO` 布局 | jpg `0x100202f0:54-76` / png `0x100040c0:54-62` / gif `0x1000c23b:32-44` / jp2 `0x10012820` |
| `PICINFO`(0x428) 布局 | jpg `0x10020430` / png `0x10004234:29-72` / png `0x10003060:253-265` |
| 流构造（内存/文件二义） | png `FUN_10001d50 0x10001d50:30-49`；png `GetPictureInfo 0x100040c0:34-40` |
| PNG 魔数检测 | png `FUN_10004410 0x10004410:36-43` / `CheckPicture 0x10002f90` |
| JPEG SOI 检测 | jpg `IsSupported 0x10020270:45-48` |
| GIF 块解析 | gif `FUN_100046b0 0x100046b0` |
| GIF 帧数/延迟 | gif `FUN_1000b3d0 0x1000b3d0` / `FUN_10005e80 0x10005e80` |
| GIF 透明/隔行/处置 | gif `FUN_10005aa0 0x10005aa0` / `FUN_100065e0 0x100065e0` |
| GIF 多帧→归档 | gif `CheckArchive 0x1000bba0` |
| GIF 32bpp 约束 | gif `FUN_1000b700 0x1000b700` |
| 格式 ID 1/2/3 | arc `GetFileInfo 0x10006e80` |
| arc 格式分派 | arc `FUN_100035e0 0x100035e0` |
| arc 注释 | arc `ArcGetComment 0x100052e0` / `FUN_10004170 0x10004170` |
| 书库内书库（主程序） | EXE 字符串 `MangaMeeya_Temp` / `GetTempPathA`（PE 取证） |
| jp2 marker 白名单 | jp2 `FUN_10010310 0x10010310` |
| jp2 忽略 RGN/POC/CRG | jp2 `FUN_1000bca0 0x1000bca0` |
| jp2 COD 校验 | jp2 `FUN_100068c0 0x100068c0` |
| Xpdf config 变化提示 | pdf 字符串 `"...changed since Xpdf 0.9x"` |
| PDF `%PDF` 检测 | pdf `IsSupported 0x1000d030` |
| PDF DPI/封顶数学 | pdf `FUN_1000cc40 0x1000cc40` / `FUN_10001050 0x10001050` |
| PDF xpdfrc loadType | pdf `FUN_1000c4e0 0x1000c4e0` / 文件 `original/xpdfrc` |

---
*本报告基于本机 Ghidra 12.2 反编译伪代码 + PE 静态取证；伪代码非原始源码，库内部算法细节以现代 crate 等价替代为前提，未逐行复现。所有地址可在本机 REA 会话中复核。*
