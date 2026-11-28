# 24 — PDF 双未明攻坚：Xpdf 精确版本与 `PDFOptionalScale` 程序默认值

> 第六轮攻坚 · 纯知识取证，不阻塞 Rust 重写（pdfium-render 方案不变）
> 标注规则：**【实证】**＝直接语句/字节可复核（给出文件:行或地址）；**【推断】**＝多证据收敛；**【未明】**＝静态不足。
> 本轮新证据来源：`original/pdf.dll`、`original/MangaMeeya*.exe`、Ghidra 反编译产物、Xpdf 官方历史源码。

---

## 0. 结论速览

| 未明项 | 先前记录 | 本报告结论 | 等级 |
|---|---|---|---|
| Xpdf 精确小版本 | 「≥1.0，推测 3.0x」【未明】（`research/04:265`、`research/21:273`） | **Xpdf 2.02**（含 2.02pl1，静态不可区分） | 【实证】 |
| `PDFOptionalScale` 程序默认 | `iVar9` 占位符【未明】（`research/13:121`、`research/21:337`） | **100**（＝1.00×，由 `round(1.0f×100)` 得出，非裸立即数） | 【实证】 |

**一句话结论**：pdf.dll 是 **Xpdf 2.02 代码基线 + 主程序私有 GDI/加载扩展**；`PDFOptionalScale` 出厂默认 **100%**，与随附 `MangaMeeya.ini` 实测值相同，原厂 profile 的 139 是用户侧改动。

---

## 1. 目标 1：Xpdf 精确小版本

### 1.1 问题起点

`research/04-DLL核心算法语义.md:264-265` 原文：

> Xpdf 版本：无明确版本字符串；字符串 `"-- the config file format has changed since Xpdf 0.9x"` 表明 **≥ Xpdf 1.0 系列**；结合 2005 年制品与安全处理器风格，推测 **Xpdf 3.0x 定制分支**。……**这是诚实的标注：精确小版本无法从现有制品确定。**

`research/21-双版本与配置取证.md:273` 表第 6 行维持该【未明】。本轮推翻「3.0x」推测，给出精确版本。

### 1.2 PE 直接字符串取证（不依赖 Ghidra）

用 Python 解析 PE 节表（`ImageBase=0x10000000`，`.text` VA/RVA `0x1000`，`.rdata` VA `0x53000`），把字符串文件偏移映射为 VA，得到版本相关字符串全集：

| VA | 字节串 | 解释 | 等级 |
|---|---|---|---|
| `0x10053444` | `%PDF-1.2` | PDF 头模板/`PDFDoc` 写入默认头 | 【实证】 |
| `0x10053480` | `xpdfrc` | 配置文件名（`config.h: xpdfUserConfigFile/xpdfSysConfigFile`） | 【实证】 |
| `0x1005994c` | `-- the config file format has changed since Xpdf 0.9x` | 旧 `fontpath/fontmap` 指令的过时报错 → **≥1.0** | 【实证】 |
| `0x1005a384` | `PDF version %s -- xpdf supports version %s (continuing anyway)` | `PDFDoc::checkHeader()` 报错格式串 | 【实证】 |
| `0x1005a3c4` | `1.4` | 紧邻上串之后，偏移差 `0x40`＝格式串长度（63+1）；即 `supportedPDFVersionStr` | 【实证】 |
| `0x1005b288` | `Unsupported version/revision (%d/%d) of Standard security handler` | 安全处理器版本检查 | 【实证】 |
| — | 无 `ObjStm` / `xref stream` / `AES` / `V4` 版本串 | 排除 PDF 1.5（Xpdf 3.00）与 AES（Xpdf 3.02）特性 | 【实证】 |

**【实证】交叉引用验证**：REA `xrefs original/pdf.dll 0x1005a3c4 --provider ghidra` 返回 `["0x10034a7c"]`；`0x10034a7c` 落在 `FUN_100349a0` 的第二代码块（`0x100349f0–0x10034aac`），即 `checkHeader` 的报错分支。故 `1.4` 确为该函数的第二个 `%s` 实参，不是无关数据。

**误判排除【实证】**：字符串 `001.000`/`001.001`/`001.002`/`001.003`（VA `0x10055a64/5c/54/4c`）曾被怀疑是版本串。查其引用点 `0x1006ed1c/20/24/28` 为连续指针表，表内相邻项为 `Black`、`Bold`、`Book`、`Light`、`Medium`、`Regular`、`Roman`、`Semibold`（字体权重名），故这是**字体名映射表**，与版本无关。

### 1.3 反编译与 Xpdf 2.02 源码逐语句对照（决定性证据 1）

`research/r5-work/decomp-dll/pdf_functions/0x100349a0.c:35-64` 的反编译代码，与 Xpdf 官方源码 `xpdf-2.02/xpdf/PDFDoc.cc:171-197` 的 `PDFDoc::checkHeader()` **逐语句一一对应**：

| 源码（xpdf 2.02 `PDFDoc.cc`） | 反编译（`0x100349a0.c`） | 等级 |
|---|---|---|
| `#define headerSearchSize 1024`（L39）、`char hdrBuf[1025]`（L173） | `char acStack_408 [1024]`（L27）、`iVar4 < 0x400` 读 1024 字符（L35-39） | 【实证】 |
| `for (i=0; i<headerSearchSize-5; ++i) if(!strncmp(&hdrBuf[i],"%PDF-",5)) break;`（L182-185） | `_strncmp(acStack_408+iVar4,"%PDF-",5)` + `if (0x3fa < iVar4)`（L43-47）；`0x3fa`=1018 ⇔ `i>=1019` 越界 | 【实证】 |
| `error("May not be a PDF file ...")`（L187） | 同串（L47、L52） | 【实证】 |
| `str->moveStart(i)`（L190） | 虚表调用 `(**(code **)(**(int **)(param_1+8)+0x50))(iVar4)`（L55） | 【实证】 |
| `p = strtok(&hdrBuf[i+5], " \t\n\r")`；**实际 `DAT_10055ac0` 字节＝`" \t\n\r"`**（PE 直读） | `FUN_10042009(acStack_408+iVar4+1, &DAT_10055ac0)`（L56）；`FUN_10042009`（`0x10042009.c`）行为＝MSVCRT `strtok` | 【实证】 |
| `pdfVersion = atof(p)`（L192） | `dVar5 = _atof(_String)`（L57） | 【实证】 |
| `if (!(hdrBuf[i+5] >= '0' && <= '9') \|\| pdfVersion > supportedPDFVersionNum + 0.0001)`（L193-194） | `if ((('/' < bVar1) && (bVar1 < ':')) && (dVar5 <= 1.4001)) return;`（L60-62）取反后完全一致 | 【实证】 |
| `supportedPDFVersionNum` = `1.4`（`xpdf-2.02/xpdf/config.h:26`）；`+0.0001` | **`1.4001`** —— 该常量只能由 `1.4 + 0.0001` 产生 | 【实证】 |
| `error(..., p, supportedPDFVersionStr)`（L195-196） | 格式串＋`_String`＋`1.4`（L63-64；xref 见 §1.2） | 【实证】 |

**【实证】** `xpdf-2.02/xpdf/config.h:17,25-26`：

```
#define xpdfVersion          "2.02"
#define supportedPDFVersionStr "1.4"
#define supportedPDFVersionNum  1.4
```

源码与反编译在「`1.4+0.0001 = 1.4001`」这个非整数容差上完全重合，这不是通用代码能碰巧产生的常数，是版本指纹。

### 1.4 xpdfrc 指令集指纹（决定性证据 2）

**方法**【实证】：从 Xpdf 官方历史源码（`https://dl.xpdfreader.com/old/xpdf-{1.01,2.00,2.01,2.02,2.03,3.00}.tar.gz`，本轮下载核对）各版本 `xpdf/GlobalParams.cc` 的 `parseFile()` 中提取全部 `cmd->cmp("...")` 指令名，与 `pdf.dll` 二进制做子串命中比对。

| Xpdf 版本 | `parseFile` 指令数 | DLL 命中 | DLL 缺失 |
|---|---|---|---|
| 1.01 | 35 | 35 | 0（但 DLL 多出 7 条，排除） |
| 2.00 | 38 | 38 | 0（DLL 多出 4 条，排除） |
| 2.01 | 40 | 40 | 0（DLL 多出 2 条，排除） |
| **2.02** | **42** | **42** | **0** |
| 2.03 | 44 | 42 | `textPageBreaks`, `unicodeToUnicode` |
| 3.00 | 52 | 42 | `antialias`, `enableFreeType`, `enableT1lib`, `psCenter`, `psCrop`, `psExpandSmaller`, `psImageableArea`, `psShrinkLarger`, `textPageBreaks`, `unicodeToUnicode` |

版本间指令增量链（源码实证）：

- 1.01→2.00：`movieCommand`、`printCommands`、`textKeepTinyChars`
- 2.00→2.01：`displayCIDFontT1`、`displayNamedCIDFontT1`
- 2.01→2.02：`displayCIDFontTT`、`displayNamedCIDFontTT`
- 2.02→2.03：`textPageBreaks`、`unicodeToUnicode`
- 2.03→3.00：上表 8 条渲染/PS 指令

DLL 中命中 42 条，恰好包含 2.02 才引入的 `displayCIDFontTT`/`displayNamedCIDFontTT`，又恰好缺失 2.03 才引入的两条与 3.00 才引入的八条。**二进制直接计数**【实证】：`textPageBreaks`=0、`unicodeToUnicode`=0、`t1libControl`=1、`freetypeControl`=1、`fontpath`=1、`fontmap`=1。

定制者的私有扩展（`displayFontGDI`、`loadType`、`loadScale`、`loadColor`）是**新增**而非删除，因此「恰好等于 2.02 全集」不是裁剪造成的巧合。

**【实证】** 反编译侧对应：`0x10029650.c:156-311` 的分派链逐条 `FUN_10001000(...,"<指令>")`；`FUN_10001000`＝`GString::cmp`（大小写敏感），与源码 `cmd->cmp()` 语义一致；`0x10029650.c:393` 的过时报错串与源码一致。

### 1.5 旁证：安全处理器与 PDF 版本能力

`research/r5-work/decomp-dll/pdf_functions/0x1003f640.c:101`【实证】：

```c
if ((((local_8 < 1) || (2 < local_8)) || (local_28 < 2)) || (3 < local_28)) {
    FUN_10012610(-1, L"Unsupported version/revision (%d/%d) of Standard security handler", ...);
}
```

即仅接受 Standard handler **V∈[1,2]、R∈[2,3]**，不接受 V4/R4（AES，Xpdf 3.02 引入）。与 2.02 的 `SecurityHandler.cc` 能力一致，排除 3.02+。配合 §1.2 的「无 ObjStm/AES 串」，排除 3.00+。

### 1.6 结论与仍存疑处

**【实证】结论**：`pdf.dll` 内嵌的是 **Xpdf 2.02** 代码基线（`xpdfVersion "2.02"`、`supportedPDFVersionStr "1.4"`、`PDFDoc::checkHeader` 含 `1.4+0.0001` 容差、xpdfrc 指令集恰为 42 条 2.02 全集）。先前「≥1.0，推测 3.0x」的推断**应更正为 2.02**。

**【推断】** `2.02pl1` 无法与本制品静态区分：官方 pl1 补丁只改 `XPDFCore.cc`（查看器的 URL 引号过滤），不入 DLL，对本证据集无影响。故更严谨的表述是「**Xpdf 2.02 / 2.02pl1**」。

**【未明】** 不能 100% 排除「定制者以 2.03/3.00 为底、主动删去新增指令并回改 `supportedPDFVersionStr`」这一人为可能；但需同时改多处常量与指令表且无动机，无证据支持，属极低概率。

**对 Rust 重写的含义**：不改变 `research/21 §2.4` 的实现口径；pdfium-render 自带 PDF 1.5+ 能力，属于超集。仅「xpdfrc 兼容层」应参照 **2.02** 指令集（42 条标准指令）而非 3.x。

---

## 2. 目标 2：`PDFOptionalScale` 程序默认值

### 2.1 字符串引用定位

`research/r5-work/decomp-main/decomp/functions/0x498760.c:311`【实证】：

```c
iVar7 = FUN_004442e0(auStack_104e0,"Config","PDFOptionalScale",iVar9,piVar20,(char)iVar7);
```

同一加载函数中的兄弟键（`0x498760.c:296-313`）全部是「键名 + 立即数默认值」形态，唯独 `PDFOptionalScale` 传的是变量 `iVar9`——这正是 `research/13:121` 与 `research/21:337` 记成占位符的原因。

**【实证】函数签名确认**：`0x4442e0.c` 中 `FUN_004442e0(this,section,key,param_3,param_4,param_5)`，当键缺失时 `if (param_5 != '\0') *param_4 = param_3; return 1;`。故 `param_3`（即 `iVar9`）就是**默认值**，`piVar20` 是输出缓冲。

### 2.2 逆出 `iVar9` 的实际值

`0x498760.c:307-313`【实证】：

```c
pUStack_10574 = (UUID *)(_DAT_004ff078 * 100.0);
piVar20 = aiStack_10534;
iVar7 = param_3;
iVar9 = FUN_00467c80((float)pUStack_10574);
iVar7 = FUN_004442e0(auStack_104e0,"Config","PDFOptionalScale",iVar9,piVar20,(char)iVar7);
if ((iVar7 == 0) || (cVar31 != '\0')) {
    _DAT_004ff078 = (float)aiStack_10534[0] / 100.0;
}
```

1. **【实证】** `FUN_00467c80`（`0x467c80.c:15-17`）＝ `return (int)ROUND(param_1);` —— 即四舍五入取整。
2. **【实证】** 所以 `iVar9 = round(_DAT_004ff078 × 100.0f)`，**不是裸立即数**，而是从浮点全局派生的计算值。
3. **【实证】** `_DAT_004ff078` 的 PE 原始数据（VA `0x4ff078` → RVA `0xff078` → 文件偏移 `0xff078`，`.data` 段）：

   | 文件 | 原始 4 字节 | float 值 |
   |---|---|---|
   | `original/MangaMeeya.exe` | `00 00 80 3f` | **1.0f** |
   | `original/MangaMeeya-JP.exe` | `00 00 80 3f` | **1.0f** |

   两版 EXE 一致（国际版/日版共享该默认值）。
4. **【实证】** REA `xrefs original/MangaMeeya.exe 0x4ff078 --provider ghidra` 返回 11 处引用：`0x479356, 0x49923c, 0x49928b, 0x4a0090, 0x4a01fb, 0x4a02eb, 0x4a0854, 0x4bf12f, 0x4bf178, 0x4bf1e2, 0x4c00dc`。除加载函数 `0x498760` 自身的读取/回写（`0x49923c/49928b`）和 `0x49fe30` 系列的运行时更新外，无启动前置写入；故加载时刻该全局保持 `.data` 初值 1.0f。

**计算**【实证】：`round(1.0f × 100) = 100`。

**对称验证**【实证】：保存函数 `0x478df0.c:153-155`：

```c
fStack_10248 = _DAT_004ff078 * 100.0;
uVar6 = FUN_00467c80(fStack_10248);
FUN_004446c0(auStack_1023c,"PDFOptionalScale",uVar6);
```

读/写完全对称，证明 ini 中该键的单位就是「百分数整数」，内部以 `值/100` 存 float。

### 2.3 三方数值对照

| 来源 | `PDFOptionalScale` | `PDFLoadScale` | 证据 |
|---|---|---|---|
| **程序默认（本轮解出）** | **100** | 3 | `0x498760.c:307-311` + PE 初值 1.0f |
| 原厂 profile `research/r5-work/C-manga-profile.ini:16-17` | 139 | 11 | 文件实测 |
| 随附样本 `original/MangaMeeya.ini:60-61` | 100 | 3 | 文件实测 |
| `research/r5-work/H-recommended-config.ini` | 无此键 | 无此键 | 该文件为建议配置文档，非 ini 键值表 |

**【实证】** 解出的程序默认 100 与 `MangaMeeya.ini` 一致；原厂 C profile 的 139 是用例侧调大（1.39×），并非程序默认。`research/21:337` 表中「程序默认 `iVar9`」应替换为 **100**；`research/13:121` 的占位符同理。

### 2.4 语义与单位

- **【实证】** 内部 float `_DAT_004ff078` 以 `value/100` 存储：`100 → 1.0×`、`139 → 1.39×`（`0x498760.c:313`、`0x49fe30.c:254,293,313`）。
- **【推断】** 用 float 而非 int 存储，是为了让多处缩放计算（`0x4bce80.c:2118,2620,2629`）直接乘系数，避免反复除 100。
- **【实证】** 与 xpdfrc 的 `loadScale`（`[1,400]` 钳制、仅 Susie 插件模式）是**两条独立路径**：`PDFOptionalScale` 来自 `[Config]` ini，走主程序缩放；`loadScale` 来自 xpdfrc，走 pdf.dll 的 Susie 接口（`0x10028800.c`、`0x1000d3c0.c`）。二者不可混同。
- **【未明】** 该键读取路径未见显式范围钳制（`FUN_004442e0` 只做 `strtol` 系解析）；异常值（如 0 或极大值）的边界行为需动态验证。

### 2.5 仍存疑处

- **【未明】** 原厂 profile 选 139（1.39×）的产品意图——可能是为低分辨率扫描页补偿，但无文档佐证。
- **【未明】** `PDFOptionalScale` 与 `PDFLoadScale` 在渲染管线中如何叠加（相乘/取一/分场景），本轮只定位了配置层，未追到消费点。
- **【未明】** 上一版备注「`OptionalScale` 程序默认 100」与本项同名易混：前者是 `[Config] OptionalScale`（普通图片缩放，`DAT_00505c4c`，`0x498760.c:302` 立即数 100），后者是 PDF 专用键，二者默认值恰好都是 100 但存储变量不同。

---

## 3. 对既有报告的修订建议（本轮不改动其它文件）

| 报告位置 | 原记录 | 建议改为 | 等级 |
|---|---|---|---|
| `research/04:265` | Xpdf「推测 3.0x」【未明】 | Xpdf **2.02**（含 2.02pl1）【实证】，依据 §1.3/§1.4 | 【实证】 |
| `research/21:273` | 表第 6 行「维持 ≥1.0 推断」【未明】 | 同上，附指令集指纹 | 【实证】 |
| `research/13:121` | `PDFOptionalScale` 默认 `iVar9`【未明】 | **100**（＝`round(1.0f×100)`）【实证】 | 【实证】 |
| `research/21:337` | 表「程序默认 `iVar9`」【未明】 | **100**；原厂 C=139、实测 root=100 | 【实证】 |
| `research/21:378` | 「默认值冲突无法判定」 | `PDFOptionalScale` 项可判定：程序默认 100 ＝ 实测 100，无冲突；原厂 139 为偏离 | 【实证】 |
| `research/21:448-449` | 两项列入未明清单 | 均已定案，可移出 | 【实证】 |

---

## 4. 方法与复现

```bash
# 字符串与 PE 数据直读
strings -a -n 4 original/pdf.dll | grep -iE 'xpdf|version|1\.4|0\.9x'
# Python: PE 节表映射 VA→文件偏移，读 0x1005a3c4 / 0x10055ac0 / 0x4ff078

# REA 交叉引用（需 source REA环境配置.sh）
$NODE $REA xrefs original/pdf.dll 0x1005a3c4 --provider ghidra --format json   # → 0x10034a7c
$NODE $REA xrefs original/MangaMeeya.exe 0x4ff078 --provider ghidra --format json
$NODE $REA decompile original/pdf.dll 0x10034a7c --provider ghidra --format json

# 指令集指纹（官方源码）
curl -fsSL https://dl.xpdfreader.com/old/xpdf-2.02.tar.gz | tar xz
grep -o 'cmd->cmp("[A-Za-z0-9]*")' xpdf-2.02/xpdf/GlobalParams.cc | sort -u
```

**证据索引**：

- `research/r5-work/decomp-dll/pdf_functions/0x100349a0.c:27,35-64`（checkHeader 反编译）
- `research/r5-work/decomp-dll/pdf_functions/0x10042009.c:20-45`（strtok）
- `research/r5-work/decomp-dll/pdf_functions/0x10029650.c:156-311,393`（xpdfrc 分派）
- `research/r5-work/decomp-dll/pdf_functions/0x1003f640.c:101`（安全处理器版本范围）
- `research/r5-work/decomp-main/decomp/functions/0x498760.c:302-313`（配置加载）
- `research/r5-work/decomp-main/decomp/functions/0x467c80.c:15-17`（ROUND）
- `research/r5-work/decomp-main/decomp/functions/0x478df0.c:153-155`（配置保存）
- `research/r5-work/decomp-main/decomp/functions/0x4442e0.c`（GetPrivateProfileInt 封装）
- `original/MangaMeeya.ini:60-61`、`original/xpdfrc:10-14`
- Xpdf 官方源码 `xpdf-2.02/xpdf/{config.h,PDFDoc.cc,GlobalParams.cc}`（本轮下载至 `/tmp/xpdfsrc/`，未写入工作区）

---

## 5. 标注清单

| 结论 | 等级 | 复核点 |
|---|---|---|
| DLL 支持 PDF 版本上限 1.4（`supportedPDFVersionStr="1.4"`） | 【实证】 | `0x1005a3c4` 字节 + `0x10034a7c` xref + `dVar5<=1.4001` |
| `checkHeader` 与 Xpdf 2.02 源码逐语句一致（`1.4+0.0001`） | 【实证】 | `0x100349a0.c` vs `xpdf-2.02/xpdf/PDFDoc.cc:171-197` |
| xpdfrc 指令集＝Xpdf 2.02 的 42 条全集 | 【实证】 | 6 版本源码指令差集 + DLL 二进制计数 |
| 安全处理器仅 V1~2/R2~3 | 【实证】 | `0x1003f640.c:101` |
| `001.000`~`001.003` 是字体名表，非版本串 | 【实证】 | `0x1006ed1c` 指针表邻居项 |
| 版本为 2.02pl1 变体无法区分 | 【推断】 | pl1 补丁只涉及 `XPDFCore.cc` |
| 定制者删改 3.x 指令伪装成 2.02 | 【未明】 | 无证据，极低概率 |
| `PDFOptionalScale` 默认值＝100 | 【实证】 | `iVar9=round(1.0f×100)` + `.data` 初值 `00 00 80 3f` + 读写对称 |
| float 存储是为了复用缩放系数 | 【推断】 | 多处消费点直接乘 float |
| 原厂 profile 139 的产品意图 | 【未明】 | 无文档 |
| 与 `PDFLoadScale` 的叠加规则 | 【未明】 | 未追到渲染消费点 |
