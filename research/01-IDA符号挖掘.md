# 01 - IDA 符号挖掘报告

> 目标：从 `MangaMeeya.i64`（IDA Pro 数据库）中挖出可用于给 3198 份匿名 Ghidra 伪代码（`FUN_xxxx`）命名的符号映射。
> 对象：`/tmp/mm_extract/MangaMeeya-master/original/MangaMeeya.i64`（7,668,072 B）
> 日期：2026-11-19　结论一句话：**该库能被开源库成功解析，但库内几乎没有任何人工符号；仅 6 个命名地址且全是自动名/编译器符号，无法给 Ghidra 函数命名。**

---

## 一、尝试的方法与结果

| # | 方法 | 结果 | 说明 / 证据 |
|---|------|------|-------------|
| 1 | 查找正版 IDA / idalib / Hex-Rays | **失败（环境所限）** | `which ida idat ida64 idat64 idalib` 全部 not found；`find / -maxdepth 5 -iname 'idat64' -o -iname 'ida64' …` 无结果；`/opt/ida*`、`/opt/hexrays*` 不存在。 |
| 2 | 文件头格式识别 | **成功** | `file` 仅返回 `data`；`od -A x -t x1z -N 64` 见 `49 44 41 32` = ASCII `IDA2`，为 IDA 7.x 数据库签名（非 PE）。 |
| 3 | 开源库 `python-idb` 解析 | **成功（关键）** | `pip install python-idb==0.8.0` 后 `idb.from_file()` 成功打开，识别为 64 位库（`wordsize=8`），`_version=6`。库作者声明支持 IDA 5.0–7.5 `.idb/.i64` 只读解析。 |
| 4 | 导出命名地址（NAM） | **成功，但结果极少** | `api.idautils.Names()` 全库仅 **6** 条（见第三节）。 |
| 5 | 导出函数 / 注释 / 结构体 / Entries | **成功** | 1082 个函数；函数级注释 0；结构体 0；入口 0；TIL 类型 8 个（均为内建）。 |
| 6 | 深度 `strings` + 二进制扫描 | **成功，但无业务符号** | 9528 条字符串，绝大多数是 IDA 内部元数据、自动生成的栈变量名、`jumptable … default case` 自动注释（34 条）。详细见第三节。 |
| 7 | 与 Ghidra 伪代码地址交叉匹配 | **成功** | IDB 函数地址 + `0x400000` 与 Ghidra 地址 **1074/1082** 精确吻合（99.3%），证实了同一二进制与基址换算关系。见第四节。 |

复现命令（在沙盒中）：

```bash
pip install python-idb==0.8.0
F=/tmp/mm_extract/MangaMeeya-master/original/MangaMeeya.i64
od -A x -t x1z -N 64 "$F"
strings -a -n 5 "$F" | wc -l        # 9528
python3 - "$F" <<'PY'
import sys, idb, idb.analysis as A
with idb.from_file(sys.argv[1]) as db:
    api = idb.IDAPython(db)
    print("wordsize", db.wordsize)           # 8
    print("NAMES", list(api.idautils.Names()))  # 仅 6 条
    print("FUNCS", len(A.Functions(db).functions))  # 1082
PY
```

---

## 二、数据库格式实证

文件头（`od -A x -t x1z -N 64`，十六进制偏移 `0x00` 起）：

```
000000 49 44 41 32 00 00 fc 00 00 00 00 00 00 00 05 21  >IDA2...........!<
000010 2e 00 00 00 00 00 00 00 00 00 dd cc bb aa 06 00  >................<
000020 0e c1 74 00 00 00 00 00 00 00 00 00 00 00 00 00  >..t.............<
000030 17 01 75 00 00 00 00 00 9f 3b 1a 8c 81 b2 78 7f  >..u......;....x..<
000040 72 e5 87 4d 00 00 00 00 6f 33 4c 40 00 00 00 00  >r..M....o3L@....<
000050 00 00 00 00 00 00 00 00 7c 00 00 00 00 00 00 00   ........|.......
```

`python-idb` 解析出的 `FileHeader` 字段（可复核）：

```
signature  = 0x49444132  ("IDA2")
unk04      = 0
offset1    = 252 (0xFC)
offset2    = 3023109 (0x2E2105)
sig2       = 2864434397 (0xAABBCCDD)
_version   = 6
offset3    = 7651598
offset5    = 7667991  (接近文件尾 7668072)
```

- `signature=IDA2` + `_version=6` → 该库由 **IDA 7.0** 创建（`Root.version=0x2BC`=700 亦印证）。`python-idb` 的声明支持上限为 7.5，因此可被完整只读解析。
- 库内部为 `B-tree v2`（strings 中可见 `B-tree v2`、`Root Node`），包含 `ID0/ID1/ID2/NAM/TIL` 等标准节区。
- `sig2=0xAABBCCDD` 是 IDA 校验魔数，库中校验和字段齐全，文件结构完整、未损坏。

**注意**：`.i64` 是 64 位数据库格式，但被分析目标是 PE32（imagebase `0x400000`）。IDB 内函数 EA 为「相对 imagebase 的偏移」，需 `+0x400000` 才是 Ghidra/PE 虚拟地址（第四节验证）。

---

## 三、提取到的符号 / 命名 / 结构信息

### 3.1 全库命名地址：仅 6 条

`api.idautils.Names()` 结果（已加 `0x400000` 换算为 VA，并附 IDB 内原始字节）：

| IDB EA | VA | 名称 | IDB 内字节（hex） | 性质判定 |
|---|---|---|---|---|
| `0x0000EB40` | `0x0040EB40` | `aHhgn` | `68 68 67 4e 00 8b ce e8 …` | IDA 对 ASCII 数据的自动命名（"hhgN"，`a` 前缀） |
| `0x00020398` | `0x00420398` | `aTn` | `3d 28 54 4e 00 6a 00 6a …` | 同上（"=(TN"） |
| `0x0002039D` | `0x0042039D` | `aJ` | `6a 00 6a 00 6a 0e 68 fc …` | 同上（"j"） |
| `0x000CD380` | `0x004CD380` | `__alloca_probe` | `51 8d 4c 24 04 2b c8 1b …` | MSVC CRT `_alloca_probe` 编译器运行时 |
| `0x000DA4E0` | `0x004DA4E0` | `__alloca_probe_16` | `51 8d 4c 24 08 2b c8 83 …` | MSVC CRT 运行时 |
| `0x000DA4F6` | `0x004DA4F6` | `__alloca_probe_8` | `51 8d 4c 24 08 2b c8 83 …` | MSVC CRT 运行时 |

**这 6 条无一是业务函数名**，且全部是数据/运行时地址，在 `rea/decomp/functions/` 中均无对应伪代码文件（已逐一验证 `0x0040eb40.c` 等均不存在）。即：**对 3198 个 `FUN_xxxx` 零命中。**

### 3.2 函数与注释

- IDA 识别函数：**1082** 个（Ghidra 为 3198 个，见第四节）。
- 函数级注释（`C`/`R` tag）：**0** 条。
- 指令级人工注释：`strings` 中仅见 **34** 条 `jumptable XXXXX default case`，这是 IDA 对 switch 跳转表的**自动生成**注释（例：`jumptable 00001E23 default case`），非人工分析成果。
- 结构体：**0** 个；Entries：**0**；TIL 类型：**8** 个且均为内建占位（非项目自定义类型）。

### 3.3 strings 中的证据：全是 IDA 内部元数据

`strings -a -n 5 MangaMeeya.i64 | wc -l` = **9528**。代表性内容：

- 数据库节区名：`B-tree v2`、`Root Node`、`Structures`、`IDA View-A`、`Hex View-1`、`vmm functions`、`rareas`、`fileregions`、`entry points`、`hidden_ranges`、`tryblks`、`imports`、`patches`、`curlocs`、`type callees` 等。
- 自动栈变量名：`arg_0`、`arg_4`、`arg_8`、`var_10`、`var_1003C`、`var_29C`、`__alloca_probe` 等。
- UI 布局 XML：`<d n="Functions window" b="1" m="0" />`、`GraphDisplayOverview`、`ProximityView`、`Geom2`、`ScreenHeight`。
- 分析机路径：`C:\Users\stanl\OneDrive\Desktop\MangaMeeya\MangaMeeya.exe`（说明前人在此机上做过一次自动分析，未做命名整理）。
- 自动跳转表注释：`jumptable 0000A738 default case` 等 34 条。

**未发现任何**形如 `sub_XXXX` 的业务名，或 `Manga*/Zip*/Image*/Thread*` 之类有意义的函数/结构体名。

---

## 四、与 Ghidra 伪代码的地址交叉映射

### 4.1 地址换算关系（已证实）

IDB 函数 EA + `0x400000` = Ghidra 虚拟地址。例如 IDB `0x1040` ↔ Ghidra `0x401040`（`0x401040.c`）。巧合的是 Ghidra 目录文件名恰为 VA，故换算后可直接比较。

### 4.2 函数级重合统计

```
IDA functions:                 1082
Ghidra funcs:                  3198
交集(IDA起点==Ghidra起点):    1074   <- 99.3% 吻合，确认同一二进制
IDA 独有(未被 Ghidra 识别):       8
Ghidra 独有(IDA 未识别):       2124
```

IDA 独有的 8 个函数起点：`0x4CDAA0`、`0x4CECA9`、`0x4D0687`、`0x4D1784`、`0x4D3DCE`、`0x4D5B90`、`0x4D65BF`、`0x4D6822`（均为 CRT 尾段附近的函数边界切分差异，非业务符号）。

### 4.3 映射表

由于 IDA 库中**没有任何人工函数名**，无法产出「具名函数 → FUN_xxxx」的映射。唯一可产出的映射是「IDA 函数边界 → Ghidra 函数边界」，且 Ghidra 已覆盖其中 99.3%，**对命名无增益**。示例（前若干条交集，均已由 Ghidra 同名文件覆盖）：

| IDB EA | Ghidra VA / 文件 | 可获得的名称 |
|---|---|---|
| `0x1040` | `0x401040.c` | `FUN_00401040`（无变化） |
| `0x10D0` | `0x4010d0.c` | `FUN_004010d0` |
| `0x1100` | `0x401100.c` | `FUN_00401100` |
| `0x1150` | `0x401150.c` | `FUN_00401150` |
| …（共 1074 条） | … | 均为 `FUN_` 默认名 |

结论：**本库不能为任何 `FUN_xxxx` 补上业务名称。**

---

## 五、诚实结论

### 这个 `.i64` 还有多少可利用价值？

**符号命名价值：接近于零。** 经 `python-idb` 完整只读解析证实，该库是一次 IDA 7.0 自动分析后直接保存的结果，前人**没有做任何命名、注释、结构体定义或类型标注**工作：

- 命名地址仅 6 条，且全是 `a*` 自动数据名与 MSVC `_alloca_probe` 运行时符号；
- 函数 1082 个但 0 注释、0 结构体、0 自定义类型；
- 全部 strings 为 IDA 内部元数据与自动生成的栈变量/跳转表文本。

因此先前「含大量逆向符号」的假设**不成立**。相对于已有的 3198 份 Ghidra 伪代码，本库唯一额外信息是「IDA 的函数边界与跳转表自动注释」，且 99.3% 与 Ghidra 重合，边际增益极低。

### 要完全利用需要什么条件？

1. **正版 IDA Pro + Hex-Rays**（最好 7.0 或更高以匹配本库）：可打开原数据库，查看其保存的窗口布局、跳转表视图、并借助 F5 伪代码与人工再分析；但即便如此，**库里本就没有人工符号可供导出**——换工具也变不出不存在的命名。
2. 若目标是**给 `FUN_xxxx` 命名**，正确路径不是解析 `.i64`，而是：
   - 基于 Ghidra 伪代码 + 导入表/字符串引用/Win32 API 调用做**语义推断**（现有报告第六节已用此法定位了 WinMain、窗口过程、插件 ABI 等）；
   - 结合 x64dbg 动态调试验证（README 即采用此工作流）；
   - 对插件导出表（`Pdf*`、`Gif*`、`Arc*`、`ijl*` 等已实证符号）做交叉引用回溯。
3. 唯一可保留的 `.i64` 用途：作为「同一二进制、imagebase=0x400000、IDA 识别 1082 个函数」的**独立旁证**，以及若将来有人用正版 IDA 打开它并补做命名时，本报告中 `python-idb` 的解析脚本可作为快速批量导出符号的基础。

### 一句话总结

`.i64` 是「未被人工标注的自动分析库」——能被开源库完整解析是本次唯一实质发现，但它**无法为 3198 个匿名 Ghidra 函数提供任何业务名称**；要真正命名，必须回到基于伪代码/导入表/动态调试的语义分析路线。

---

## 附：可复核性说明

- 所有数字与字节均来自上述命令的**实际输出**，未臆测。
- 地址换算关系由 1074/1082 的函数起点精确重合独立验证。
- 仅修改了本报告文件 `/workspace/research/01-IDA符号挖掘.md`，未触碰其他文件。
