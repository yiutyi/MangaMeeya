# 27 · `.def` 滤镜 API 全量规格（8 份定义文件逐参数精读）

> 研究日期：2026-11-28　｜　第七轮首份报告
> 素材：`research/r7-work/*.def`（8 份，UTF-8 转码，共 394 行）；`original/AvisynthPlugin/定義ファイル説明.txt`（Shift-JIS，**实为 53 行含空行/38 非空行**，原写"32 行"系沿袭 08 §4.1 误记、第八轮 31 报告已订正，本轮首次完整转码）；`MangaMeeya.dll` / `warpsharp.dll` / `ColorYUY2.dll` 等 Avisynth 注册串（本轮首次从二进制提取）；`research/r5-work/decomp-main/decomp/functions/0x4129b0.c`（`.def` 解析器）；参照 07 §3–§5、08 §4、12 §2、15 §2、19 §4。
> 需求口径：Rust 重写只要求**功能语义等价**，不追求像素级一致；`.def` 是滤镜参数契约的"活体 API 文档"。
> 证据等级：**【实证】**＝def 原文 / 解析器 / 注册串可复核（本报告一律给行号或地址）；**【推断】**＝由实证外推；**【未明】**＝现有材料无法确定。

---

## 0. 一句话结论

**【实证】** `.def` 只有 **5 种控件**（`Edit` / `Track` / `Check` / `Radio` / `Hide`），`Group`/`Label`/`Scale`/`Width`/`Measure`/`Hint` 都是控件的**属性字段**，不是控件类型；字段顺序由解析器 `0x4129b0:133-332` 的 schema 钉死，且**具名式、位置式、两者混写三种写法都被接受**。8 份 def 共 **32 段滤镜、257 个控件**，其中 `MangaMeeya.def` 20 段 160 个控件与 DLL 注册串的参数个数**逐段完全相等**。**【实证】** 07 §4.2 悬置的"7 种模式与 `param_21=0x8/0xc/0x10/0x18/0x20` 对应"这个命题本身是错的：`param_21` 是**像素格式码（低字节＝每像素位数）**，`param_22` 才是滤镜模式号，15 已定案，本报告补齐像素格式表。**【实证】** 本轮新提取的 DLL 注册串为所有**匿名控件**补出了参数名，并揭示 `テキスト表示` 的 7 个 `オプションN` 与两组 Radio / 抗锯齿 Check 的精确对应。

---

## 1. 证据来源与方法

| 来源 | 本报告用途 | 复核方式 |
|---|---|---|
| `research/r7-work/*.def` | 参数名 / 控件 / 默认 / Min / Max / Scale / Measure / Hint 全文 | 直接读文件行号 |
| `original/AvisynthPlugin/ÆÞï\`âtâ@âCâïÉÓû¥.txt`（文件名 mojibake，内容即《定義ファイル説明》） | 官方 `.def` 语法规格 | `python3` 以 `cp932` 解码，全文见 §2.1 |
| `research/r5-work/decomp-main/decomp/functions/0x4129b0.c` | 解析器接受的 token、5 套字段 schema、具名/位置混写、默认值表达式求值 | Ghidra 伪代码行号 |
| `original/AvisynthPlugin/MangaMeeya.dll` 等 8 个 DLL | Avisynth `AddFunction` 注册串 → 匿名控件的参数名与类型 `i/f/b/s/c` | Python 扫描 NUL 串并以 `cp932` 解码；偏移见各表 |
| `research/15-滤镜编号定案.md` §2、`07` §4、`12` §2、`19` §4 | 交叉验证 | 报告内地址 |

> **【实证】** 注册串提取示例：`MangaMeeya.dll+0x3ac60` = `c[center]i[left_range]i[...]i[cut]b[disp_graph]b`，与 `MangaMeeya.def:186-211` 的 25 个匿名控件一一对应。这是把"匿名控件"翻译成参数名的唯一可靠依据（08 §4.2 未做这一步）。

---

## 2. `.def` 语法与控件类型完整清单

### 2.1 官方《定義ファイル説明》全文中译【实证】

> 原文件 **53 行**（含 15 空行、38 非空行；原写"32 行"系沿袭 08 §4.1 误记，第八轮 31 报告字节级核实订正），Shift-JIS；08 §4.1 已有摘要，此处给逐条中译并补上此前未引的"未指定参数默认 Edit"与 `@パラメータ名` 规则。第八轮 31 报告已核实本中译与原文**逐字一致**，并订正表格行号在原文行 33 后偏移 3–4 行。

| 原文行 | 原文要点 | 中文 |
|---|---|---|
| 1-2 | `#定義するフィルタの指定　...[]で囲ってフィルタ名を指定` | 定义滤镜时必须先用 `[]` 包围指定滤镜名 |
| 5 | `エディットコントロール(指定しないパラメータすべてにエディットコントロールがつきます)` | 编辑框控件：**所有未指定控件的参数都会自动获得 Edit 控件** |
| 6 | `パラメータ名 = Edit(Default="",Width=120,Line=1,Hint="")` | Edit 语法；Default=初始字符串，Width=宽度，Line=行数，Hint=工具提示 |
| 12 | `Track(Default=0,Min=0,Max=255,Scale=1,Measure=0,Hint="")` | Track 语法；Min/Max=范围，Scale=一格步长，Measure=格数 |
| 14 | `MeasureとScale両方指定してある場合はMeasureが優先` | **Measure 与 Scale 同时给出时 Measure 优先** |
| 20 | `Check(Default=0,Label="",Hint="")` | 复选框 |
| 23 | `Radio(Default=0,Label="",Group=0,Hint="")` | 单选按钮；Group=组号，**同组互斥** |
| 28 | `Hide(Default)` | 不显示控件（参数仍存在、仍可传值） |
| 32 | `パラメータ名は省略可能です。省略した場合はフィルタで定義された順番に適用` | **参数名可省略**；省略时按滤镜定义（注册）顺序应用 |
| 35-46 | 定義済み変数 | `@page/@totalpage/@name/@size/@time/@width/@height/@wndwidth/@wndheight`、`@param[n]`（1 起）、**`@パラメータ名`（在参数名前加 `@` 按名引用）** |
| 48 | `@@` | 转义开头的 `@`；传字符串 `"@page"` 要写 `"@@page"` |

### 2.2 解析器的 5 套字段 schema【实证】

`FUN_004129b0`（0x4129b0）在 `0x4129b0.c:133-137` 写入控件名表 `Edit / Track / Check / Radio / Hide`；随后为每种控件构造字段描述表：

| 控件 | 字段顺序（schema 顺序＝位置式参数顺序） | 各字段 schema 默认值 | 代码证据 |
|---|---|---|---|
| `Edit` | `Default, Width, Line, Hint` | `""`, `120`, `1`, `""` | `0x4129b0.c:141-144`；字符串常量 `0x4e68d0`=`Line`、`0x4e68e0`=`Hint`、`0x4e68cc`=`120`、`0x4e68c8`=`1`（EXE `.rdata`） |
| `Track` | `Default, Min, Max, Scale, Measure, Hint` | `0`, `0`, `255`, `1`, `0`, `""` | `0x4129b0.c:185-190`；`0x4e68c0`=`Min`、`0x4e68bc`=`Max`、`0x4e68a8`=`255`、`0x4e68c4`=`0` |
| `Check` | `Default, Label, Hint` | `0`, `""`, `""` | `0x4129b0.c:251-253` |
| `Radio` | `Default, Label, Group, Hint` | `0`, `""`, `0`, `""` | `0x4129b0.c:284-287` |
| `Hide` | `Default` | `0` | `0x4129b0.c:328-332` |

**要点**：① `Group`/`Label`/`Scale`/`Width`/`Line`/`Measure`/`Hint`/`Default` 均为**字段名**，不要当成控件种类；② `Hide` 是第 5 种控件，不是属性；③ 缺省字段取 schema 默认值——例如 `ColorYUY2.def:17-18` 的 `Hide();`＝`Hide(Default=0)`，`_2DCleanYUY2.def:4-5` 的 `Track(Min=0,Max=256,...)`＝`Default=0`。

### 2.3 三种写法并存（本轮重点）【实证】

解析器在 `0x4129b0.c:520-570` 对括号内每个 token 做如下处理：

1. 若 token 是标识符（token 2）且能在当前控件字段表中按名字命中，**并且下一 token 是 `=`（0x3c）**，则把"当前字段下标"设为该字段的序号（`pcStack_20394 = uVar10`，0 起），再读下一个 token 作为值；
2. 若未命中或后面不是 `=`，则把标识符原文（如 `true`/`false`/`@width`）当作值；
3. 每个 `,`（0x14）或最外层 `)`（0x1a）提交当前值到字段下标，然后**下标自增 1**（`pcStack_20394 + 1`）；
4. `@`（0x15）会把紧随的标识符并入同一 token（`0x4129b0.c:597-602`），所以 `@width` / `@DstWidth` 是**一个** token；
5. 双引号串（0x1e）走 `FUN_004651f0` 的转义：`\n`→CRLF、`\\`、`\"`、`\'`（12 报告 §2.2）。

由此产生三种合法写法，**同一文件里混用**：

| 写法 | 例子（def 行号） | 字段赋值结果 |
|---|---|---|
| 具名式 | `Track(Default=0,Min=0,Max=@width,Scale=4,Hint="…")`（`MangaMeeya.def:6`） | 按字段名赋值，顺序可任意 |
| 位置式 | `Track(0,0,@width,4,,"…")`（`MangaMeeya.def:16`） | `Default=0, Min=0, Max=@width, Scale=4, Measure=空, Hint=…` |
| 混合式 | `Track(0.0,0,1,0.05,20,Hint="P1(始点) y座標")`（`MangaMeeya.def:124`） | 前 5 个按位置 → `Default=0.0, Min=0, Max=1, Scale=0.05, Measure=20`；第 6 个具名 `Hint` 恰好落在同一位置 |
| 混合式（缺 Hint=） | `Check(Default=false,Label="アンチエイリアシング処理","アンチエイリアシングを行い…")`（`MangaMeeya.def:104`） | 第 3 个无名字，按自增下标落到 `Hint`——能工作，但属原文件不规范写法 |
| 省略 Default | `Track(Min=0,Max=2048,Scale=1,Hint="…")`（`MangaMeeya.def:71`） | `Default` 取 schema 默认 `0` |
| 空字段 | `Track(64,0,255, ,, "強さ")`（`MangaMeeya.def:143`） | `Scale`/`Measure` 为空串，GUI 退化为默认步长；功能语义无影响 |

### 2.4 默认值本身是表达式【实证】

`0x4129b0.c:650-689`：解析器把 `Default` 字段（位置 0）取出的字符串交给脚本求值器 `FUN_0044d540`，再按参数声明类型强制转换：

- `0x62` bool → `FUN_0040afa0` 真值；`0x69` int → `FUN_0040b010`；`0x66` float → `FUN_0040cad0`；`0x73` string → 原文。
- 因此 `@width/2`（`MangaMeeya.def:35`）、`@wndheight`（`:72`）、`@page`（`:76,116`）、`(@low+@high+1)/2`（`:217`）都是**求值后的默认值**，不是字面文本。

**`@low`/`@high`/`@DstWidth`/`@DstHeight`/`@grid_space` 不是新的内建变量**，而是官方说明的 `@パラメータ名` 按名引用（同一滤镜的其他参数——名字可来自 def 具名或 DLL 注册串；第八轮 31 报告据原文行 50 收紧此措辞）；19 §3.4 把这些列为"新见变量"应降级（见 §6 补正 8）。原文行 50 白纸黑字区分 `@param[n]`（按位置）与 `@参数名`（按名），31 报告已实证本判断。

### 2.5 原文件不规范之处【实证】

| 位置 | 现象 | 影响 |
|---|---|---|
| `MangaMeeya.def:13` | `blackpaint` 与 `auto_clip` 两个定义挤在同一物理行（缺换行） | 解析器按 token 流工作，仍能正确读成两个参数；人工阅读易漏（08 §4.2 已注） |
| `MangaMeeya.def:104` | 第 3 参数缺 `Hint=` 标签 | 按位置落位，仍能工作（§2.3） |
| `MangaMeeya.def:9` | `bottom` 的 Hint 写 `右上Y座標` | 应为"右下Y坐标"，原文笔误 |
| `ColorYUY2.def:2` | Hint 里出现孤立转义引号 `輝度\"` | `\"` 经词法器还原为 `"`，GUI 提示会多一个引号，纯显示问题 |
| `warpsharp.def:4` | 原文 `効き目が鋭くなるなります` | 应为 `鋭くなります`，笔误 |
| `_2DCleanYUY2.def:8-12` | Hint 跨 5 行，含 `1/2` 字面 | 翻译时按原样保留公式 |

---

## 3. `MangaMeeya.def` 20 段逐参数全表

> **证据约定**：以下每张表若无特殊标注，均为【实证】，证据即"段/行号"列所示的 `MangaMeeya.def` 行；参数名列来自本节标题给出的 DLL 注册串（偏移见 §1）。`T`=Track、`C`=Check、`R`=Radio、`E`=Edit、`H`=Hide。`S`=Scale、`M`=Measure。Hint 为**完整**中文翻译（`\n` 用 `／` 表示换行）。

### 3.1 `[クリッピング]`（裁剪）9 参数，具名式 — `MangaMeeya.dll+0x3b418`

注册串：`c[left]i[top]i[right]i[bottom]i[align]b[align_width]i[align_height]i[blackpaint]b[auto_clip]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 日文 Hint 完整中译 |
|---|---|---|---|---|---|---|
| 6 | left | T | 0 | 0/@width | 4 | 左上X坐标／之后如果还需要其他滤镜处理，建议以 4 像素为单位变化（确保 4 字节边界）。（行尾原注释：以 4 点为单位） |
| 7 | top | T | 0 | 0/@height | 1 | 左上Y坐标 |
| 8 | right | T | 0 | 0/@width | 1 | 右上X坐标 |
| 9 | bottom | T | 0 | 0/@height | 1 | 右上Y坐标（原文如此，应为"右下Y坐标"） |
| 10 | align | C | 1 | — | — | 标签"自动对齐"：自动裁剪使宽度成为指定倍数／请在 YUY2 转换之前，或要求图像尺寸为偶数的滤镜之前等场合使用 |
| 11 | align_width | T | 2 | 1/512 | 1 | 裁剪使宽度成为 `[align_width]` 的倍数 |
| 12 | align_height | T | 2 | 1/512 | 1 | 裁剪使高度成为 `[align_height]` 的倍数 |
| 13 | blackpaint | C | 0 | — | — | 标签"填充"：用黑色填充裁剪框 |
| 13 | auto_clip | C | 0 | — | — | 标签"自动裁剪"：搜索无效部分并裁剪／`left,top,right,bottom` 参数成为搜索范围／设得足够大即可，但搜索范围越大负载越高 |

### 3.2 `[Crop]`（裁剪，别名）9 参数，位置式＋具名混用 — `MangaMeeya.dll+0x3b3b8`

注册串：`c[left]i[top]i[width]i[height]i[align]b[align_width]i[align_height]i[blackpaint]b[auto_clip]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 日文 Hint 完整中译 |
|---|---|---|---|---|---|---|
| 16 | left | T | 0 | 0/@width | 4 | 同 3.1 left（含 4 像素建议） |
| 17 | top | T | 0 | 0/@height | 1 | 左上Y坐标 |
| 18 | width | T | @width | 0/@width | 1 | 裁剪后的宽度 |
| 19 | height | T | @height | 0/@height | 1 | 裁剪后的高度 |
| 20 | align | C | true | — | — | 标签"自动对齐"：自动裁剪使宽度成为指定倍数（比 3.1 少一行 YUY2 提示） |
| 21 | align_width | T | 2 | 1/512 | 1 | 裁剪使宽度成为 `[align_width]` 的倍数 |
| 22 | align_height | T | **1** | 1/512 | 1 | 裁剪使高度成为 `[align_height]` 的倍数（默认与 `クリッピング` 的 2 不同） |
| 23 | blackpaint | C | false | — | — | 标签"填充"：用黑色填充裁剪框 |
| 24 | auto_clip | C | 0 | — | — | 标签"自动裁剪"：同 3.1（三行完整提示） |

### 3.3 `[回転]`（旋转）15 参数，全匿名 — `MangaMeeya.dll+0x3b290`

注册串：`c[angle0]b[angle90]b[angle180]b[angle270]b[flip_horizontal]b[flip_vertical]b[comp_angle]f[center_x]i[center_y]i[nearest]b[linear]b[cubic]b[grid]b[grid_space]i[grid_offset]i`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 日文 Hint 完整中译 |
|---|---|---|---|---|---|---|
| 28 | angle0 | R(G0) | true | — | — | 不旋转 |
| 29 | angle90 | R(G0) | false | — | — | 右转 90 度 |
| 30 | angle180 | R(G0) | false | — | — | 旋转 180 度 |
| 31 | angle270 | R(G0) | false | — | — | 左转 90 度 |
| 32 | flip_horizontal | C | false | — | — | 左右翻转（无 Hint） |
| 33 | flip_vertical | C | false | — | — | 上下翻转（无 Hint） |
| 34 | comp_angle | T | 0 | -45/45 | 0.5 | 补正角度（单位 degree[度]） |
| 35 | center_x | T | @width/2 | 0/@width | 1 | 补正旋转中心X坐标 |
| 36 | center_y | T | @height/2 | 0/@height | 1 | 补正旋转中心Y坐标 |
| 37 | nearest | R(G1) | true | — | — | 最近邻法 |
| 38 | linear | R(G1) | false | — | — | 线性插值 |
| 39 | cubic | R(G1) | false | — | — | 双三次法 |
| 40 | grid | C | false | — | — | 显示网格线（无 Hint） |
| 41 | grid_space | T | 50 | 8/200 | 1 | 网格线间隔 |
| 42 | grid_offset | T | 0 | 0/@grid_space | 1 | 网格线显示位置（`@grid_space`＝按名引用上一参数） |

> **【实证】** 两组 Radio 的 `Group` 字段分别为 0（行 28-31）与 1（行 37-39），注册串证实它们各自落成 4 个 / 3 个独立 bool，而不是一个枚举。

### 3.4 `[リサイズ]`（缩放）9 参数，全匿名 — `MangaMeeya.dll+0x3b178`

注册串：`c[リサイズ後の幅]i[リサイズ後の高さ]i[平均画素法]b[Lanczos3リサイズ]b[バイキュービック法]b[線形補間]b[最近傍法]b[平均画素+シャープネス弱]b[平均画素+シャープネス強]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 中文 Hint |
|---|---|---|---|---|---|---|
| 46 | リサイズ後の幅 | T | @width | 4/4096 | 2 | 缩放后的宽度（行尾注释：以 2 像素为单位变化） |
| 47 | リサイズ後の高さ | T | @height | 4/4096 | 2 | 缩放后的高度（同上） |
| 48 | 平均画素法 | R(G0) | **true** | — | — | 像素平均法 |
| 49 | Lanczos3リサイズ | R(G0) | false | — | — | Lanczos3 缩放 |
| 50 | バイキュービック法 | R(G0) | false | — | — | 双三次法 |
| 51 | 線形補間 | R(G0) | false | — | — | 线性插值 |
| 52 | 最近傍法 | R(G0) | false | — | — | 最近邻法（**DLL 未接线，见 §4.1**） |
| 53 | 平均画素+シャープネス弱 | R(G0) | false | — | — | 像素平均＋弱锐化 |
| 54 | 平均画素+シャープネス強 | R(G0) | false | — | — | 像素平均＋强锐化 |

### 3.5 `[縦横比固定リサイズ]`（固定纵横比缩放）10 参数，全匿名 — 创建函数 `FUN_6100f590`（15 §2.3）

注册串（`MangaMeeya.dll+0x3b0b8`）：`c[スケール指定リサイズ]f[幅指定リサイズ]i[高さ指定リサイズ]i[平均画素法]b[Lanczos3リサイズ]b[バイキュービック法]b[線形補間]b[最近傍法]b[平均画素+シャープネス弱]b[平均画素+シャープネス強]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 中文 Hint |
|---|---|---|---|---|---|---|
| 58 | スケール指定リサイズ | T | 1.0 | 0/4 | 0.1 | 指定缩放比例。1.0=100%　0.5=50%／仅当宽、高指定为 0 时该参数有效 |
| 59 | 幅指定リサイズ | T | 0 | 0/4096 | 2 | 指定宽度进行缩放／仅当高度指定为 0 时该参数有效（行尾注释：2 像素步进） |
| 60 | 高さ指定リサイズ | T | 0 | 0/4096 | 2 | 指定高度进行缩放 |
| 61-67 | 7 个 Radio | R(G0) | **最近傍法=true** | — | — | 选项同 3.4 的 7 档；默认档与 `[リサイズ]` 不同 |

### 3.6 `[複数枚表示]`（多页并排）4 参数 — `MangaMeeya.dll+0x3b07c`

注册串：`c[幅]i[高さ]i[表示ページ]s[基準ページ]i`（`表示ページ` 为字符串）

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 中文 Hint |
|---|---|---|---|---|---|---|
| 71 | 幅 | T | **0**（未写 Default，取 schema 默认） | 0/2048 | 1 | 宽、高只需其中一个填 1 以上的值／以输入的其中一边（宽或高）为基准缩放后显示 |
| 72 | 高さ | T | @wndheight | 0/2048 | 1 | 同上 |
| 73-75 | 表示ページ | E | `""` | Width=280, Line=3 | — | 指定相对当前页的增量／当前显示第 5 页时输入 `-1 0 1`，则第 4、5、6 页横向排成一行／要分行显示时请换行 |
| 76 | 基準ページ | H | @page | — | — | 无 Hint（隐藏控件，仍传值） |

### 3.7 `[テキスト表示]`（文字叠加）25 参数，前 18 匿名＋后 7 有具名 — `MangaMeeya.dll+0x3af30`

注册串：`c[X]i[Y]i[テキスト]s[色(文字)]i[色(縁)]i[背景色]i[背景透過]b[フォント]s[フォントサイズ]i[フォントの太さ]i[斜体]b[アンダーライン]b[取り消し線]b[出力品質]i[固定ピッチ]b[縦書き]b[影(縁)のXオフセット]i[影(縁)のYオフセット]i[オプション1]b[オプション2]b[オプション3]b[オプション4]b[オプション5]b[オプション6]b[オプション7]b`

> **【实证，本轮新发现】** `オプション1..3`＝混合模式 Radio（行 98-100），`オプション4..6`＝文字装饰 Radio（行 101-103），`オプション7`＝抗锯齿 Check（行 104）。08 §4.2 只列了控件未点破这层对应。

| 行 | 参数 | 控件 | 默认 | Min/Max | S | 中文 Hint（完整） |
|---|---|---|---|---|---|---|
| 80 | X | T | 0 | 0/@width | 1 | 显示文本的左上X坐标／竖排时为右上X坐标 |
| 81 | Y | T | 0 | 0/@height | 1 | 显示文本的左上Y坐标／竖排时为右上Y坐标 |
| 82 | テキスト | E | `""` | Width=280, Line=3 | — | 显示文本 |
| 83 | 色(文字) | E | `0xffffff` | — | — | 以 RGB 指定文字颜色（各 8bit）／`0xff0000` 是红色 |
| 84 | 色(縁) | E | `0x000000` | — | — | 以 RGB24 指定文字缘色／不进行缘、影处理时忽略 |
| 85 | 背景色 | E | `0x406080` | — | — | 背景色。背景透明时此色即透过色 |
| 86 | 背景透過 | C | true | — | — | 将背景色透明化 |
| 87 | フォント | E | `ＭＳ ゴシック` | — | — | 指定绘制文字使用的字体 |
| 88 | フォントサイズ | T | 24 | 8/96 | 1 | 指定字体的高度 |
| 89 | フォントの太さ | T | 400 | 0/1000 | 100 | 指定字体的粗细 |
| 90 | 斜体 | C | false | — | — | 是否设为斜体 |
| 91 | アンダーライン | C | false | — | — | 是否加下划线 |
| 92 | 取り消し線 | C | false | — | — | 是否加删除线 |
| 93 | 出力品質 | T | 2 | 0/4 | 1 | 输出品质（无 Hint） |
| 94 | 固定ピッチ | C | true | — | — | 是否固定字体各字符的宽度 |
| 95 | 縦書き | C | false | — | — | 指定竖排 |
| 96 | 影(縁)のXオフセット | T | 1 | -64/64 | 1 | 文字到阴影的 X 轴偏移距离／有描边时为描边尺寸 |
| 97 | 影(縁)のYオフセット | T | 1 | -64/64 | 1 | 文字到阴影的 Y 轴偏移距离／有描边时为描边尺寸 |
| 98 | オプション1 | R(G0) | true | — | — | 标签"覆盖"：不进行特殊混合处理 |
| 99 | オプション2 | R(G0) | false | — | — | 标签"加算混合"：进行饱和加算混合处理 |
| 100 | オプション3 | R(G0) | false | — | — | 标签"Alpha混合"：进行 Alpha 混合／此处 alpha 值即文字图像的不透明度(0～255)／该不透明度由颜色数值的最高位字节指定／要把图像与白色文字各半混合，指定 `0x7fffffff` |
| 101 | オプション4 | R(G1) | true | — | — | 标签"无文字装饰"：不进行特殊文字装饰 |
| 102 | オプション5 | R(G1) | false | — | — | 标签"有缘"：用缘色指定的颜色给文字描边 |
| 103 | オプション6 | R(G1) | false | — | — | 标签"有影"：用缘色指定的颜色给文字加阴影 |
| 104 | オプション7 | C | false | — | — | 标签"抗锯齿处理"：进行抗锯齿处理，降低文字锯齿（原行缺 `Hint=` 标签） |

### 3.8 `[モノクロ化_2諧調]`（二值化）1 参数 — `MangaMeeya.dll+0x3af0c`

注册串：`c[しきい値]i`

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint |
|---|---|---|---|---|---|
| 108 | しきい値 | T | 128 | 0/255 | 亮度大于此值变白，小于此值变黑（等于时的行为【未明】） |

### 3.9 `[矩形転送]`（矩形拷贝）9 参数，全匿名 — `MangaMeeya.dll+0x3b230`

注册串：`c[DstX]i[DstY]i[DstWidth]i[DstHeight]i[SrcPage]i[SrcX]i[SrcY]i[SrcWidth]i[SrcHeight]i`

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint |
|---|---|---|---|---|---|
| 112 | DstX | T | 0 | 0/@width | 目标矩形左上角的 x 坐标 |
| 113 | DstY | T | 0 | 0/@height | 目标矩形左上角的 y 坐标 |
| 114 | DstWidth | T | 0 | 0/@width | 目标矩形的宽度 |
| 115 | DstHeight | T | 0 | 0/@height | 目标矩形的高度 |
| 116 | SrcPage | T | @page | 1/@totalpage | 拷贝源页 |
| 117 | SrcX | T | 0 | 0/@width | 源矩形左上角的 x 坐标 |
| 118 | SrcY | T | 0 | 0/@height | 源矩形左上角的 y 坐标 |
| 119 | SrcWidth | T | @DstWidth | 0/@width | 源矩形的宽度（`@DstWidth`＝按名引用目标宽） |
| 120 | SrcHeight | T | @DstHeight | 0/@height | 源矩形的高度（同上） |

### 3.10 `[トーンカーブ]`（色调曲线）6 参数，全匿名 — `MangaMeeya.dll+0x3aeb4`

注册串：`c[P1]f[P2]f[P3]f[P4]f[P5]f[グラフ]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S | M | 中文 Hint |
|---|---|---|---|---|---|---|---|
| 124 | P1 | T | 0.0 | 0/1 | 0.05 | 20 | P1（起点）y 坐标 |
| 125 | P2 | T | 0.25 | 0/1 | 0.05 | 20 | P2 y 坐标 |
| 126 | P3 | T | 0.5 | 0/1 | 0.05 | 20 | P3 y 坐标 |
| 127 | P4 | T | 0.75 | 0/1 | 0.05 | 20 | P4 y 坐标 |
| 128 | P5 | T | 1.0 | 0/1 | 0.05 | 20 | P5（终点）y 坐标 |
| 129 | グラフ | C | false | — | — | — | 标签"图形显示"：在左下显示色调曲线图（256×256） |

> **【实证】** 只有 5 个 **y** 值可变；x 坐标由滤镜内部固定为 0 / 0.25 / 0.5 / 0.75 / 1（注册串只有 5 个 float）。`S=0.05` 与 `M=20` 同时在场，按官方规则 Measure 优先，效果同为 20 等分。

### 3.11 `[減色]`（减色）7 参数，全匿名 — `MangaMeeya.dll+0x3ae28`

注册串：`c[色数]i[速度重視(低画質)]b[精度重視(中画質)]b[Padieルーチン(高画質)]b[ディザ強度]i[固定パレット]b[使われている色数表示]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint（完整） |
|---|---|---|---|---|---|
| 133 | 色数 | T | 256 | 2/256 | 指定颜色数(调色板数)[2-256]。 |
| 134 | 速度重視(低画質) | R(G0) | true | — | 通过中位切割法决定调色板，利用分割色空间得到的二叉树进行映射／不保证选到最近的调色板，因此画质下降。 |
| 135 | 精度重視(中画質) | R(G0) | false | — | 通过中位切割法决定调色板，映射到距离最近的调色板值。 |
| 136 | Padieルーチン(高画質) | R(G0) | false | — | 使用 Padie（多摩川源五郎氏制作的减色软件）例程／耗时但可高质量减色。 |
| 137 | ディザ強度 | T | 0 | 0/10 | 数值越大抖动强度越高／过大会因误差累积而配置出意料之外的颜色／设为 0 则禁用抖动。 |
| 138 | 固定パレット | C | false | — | 标签"使用固定调色板"：使用 216 色 Web 安全调色板。 |
| 139 | 使われている色数表示 | C | false | — | 标签"显示颜色数"：显示原图颜色数与减色后颜色数。 |

### 3.12 `[アンシャープマスク]`（USM）3 参数 — `MangaMeeya.dll+0x3adf8`

注册串：`c[strength]i[radius]i[threshold]i`

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint |
|---|---|---|---|---|---|
| 143 | strength | T | 64 | 0/255 | 强度 |
| 144 | radius | T | **1** | 1/5 | 模糊范围 |
| 145 | threshold | T | 8 | 0/255 | 阈值 |

> 注意 `warpsharp.def:9-11` 的同名 `UnsharpMask` 默认 radius=**3**、strength=64、threshold=8：两个 def 的 `radius` 默认值不同（见 §5.2）。

### 3.13–3.16 四个色彩空间转换各 1 参数 — `MangaMeeya.dll+0x3b3a4`（`c[Scale]b`）

| 段（行） | 控件 | 默认 | 日文 Hint 完整中译 |
|---|---|---|---|
| `[YUY2へ変換]` `148-149` | C | false | 标签"PC->TV 尺度转换"：按 ITU-R BT.601 规定尺度转换。Y[16-235] Cb,Cr[16-240] |
| `[YV12へ変換]` `152-153` | C | false | 同上 |
| `[RGB24へ変換]` `156-157` | C | false | 标签"TV=>PC 尺度转换"：进行 YC 拉伸。R,G,B[0-255] |
| `[RGB32へ変換]` `160-161` | C | false | 同上 |

### 3.17 `[グレースケールへ変換]`（灰度化）10 参数，全匿名 — `MangaMeeya.dll+0x3b340`

注册串：`c[Detect]b[CbLow]i[CbHigh]i[CrLow]i[CrHigh]i[Freq]f[R]f[G]f[B]f[Normalize]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S/M | 中文 Hint（完整） |
|---|---|---|---|---|---|---|
| 164 | Detect | C | false | — | — | 标签"灰度检测"：仅把判定为灰度的图像作为转换对象 |
| 165 | CbLow | T | 120 | 0/255 | — | 判定为灰度时 Cb(蓝色差)的下限值 |
| 166 | CbHigh | T | 136 | 0/255 | — | 判定为灰度时 Cb(蓝色差)的上限值 |
| 167 | CrLow | T | 120 | 0/255 | — | 判定为灰度时 Cr(红色差)的下限值 |
| 168 | CrHigh | T | 136 | 0/255 | — | 判定为灰度时 Cr(红色差)的上限值 |
| 169 | Freq | T | 0.2 | 0/100 | 0.1 | 频率阈值(%)／超出色差上下限的像素数比例／超过指定阈值时判定为灰度 |
| 170 | R | T | **0.299** | 0/1 | M=50 | 灰度转换时的(红)成分比例 |
| 171 | G | T | **0.587** | 0/1 | M=50 | 灰度转换时的(绿)成分比例 |
| 172 | B | T | **0.114** | 0/1 | M=50 | 灰度转换时的(蓝)成分比例 |
| 173 | Normalize | C | **true** | — | — | 标签"正规化"：归一化，使 RGB 各成分总和为 1.0 |

> **【实证】** 三权重注册类型均为 `f`（float），默认和恰为 1.0，因此默认开启的"正规化"不改变结果；仅当用户改动权重时才按总和除法归一。权重进入 DLL 后经 `FUN_6102d2b0` 转 15 位定点（07 §3.2，已与本节互相印证）。R/G/B 的 `Scale` 为空、`Measure=50` 生效。

### 3.18 `[スペース追加]`（加边/镜像）7 参数 — `MangaMeeya.dll+0x3ada8`

注册串：`c[left]i[top]i[right]i[bottom]i[solid]b[mirror]b[color]i`（注意 `color` 注册为 int）

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint（完整） |
|---|---|---|---|---|---|
| 177 | left | T | 0 | 0/1024 | 左端追加空间尺寸（单位像素） |
| 178 | top | T | 0 | 0/1024 | 上端追加空间尺寸（单位像素） |
| 179 | right | T | 0 | 0/1024 | 右端追加空间尺寸（单位像素） |
| 180 | bottom | T | 0 | 0/1024 | 下端追加空间尺寸（单位像素） |
| 181 | solid | R(G0) | true | — | 标签"单色空间"：追加的空间范围用单色填充／颜色由 `color` 参数设置 |
| 182 | mirror | R(G0) | false | — | 标签"镜像复制"：追加的空间范围是从图像边缘反转复制得到的图像 |
| 183 | color | E | `0xffffff` | — | 设置填充空间的颜色／以 RGB 指定(各 8bit)／`0xff0000` 是红色 |

### 3.19 `[ゆがみ補正]`（书页弯曲矫正）25 参数，全匿名 — `MangaMeeya.dll+0x3ac60`

注册串给出参数全名（本轮新提取，08 §4.2 未列）：
`c[center]i[left_range]i[right_range]i[depth_left]f[depth_2]f[depth_3]f[depth_4]f[depth_5]f[depth_6]f[depth_center]f[depth_8]f[depth_9]f[depth_10]f[depth_11]f[depth_12]f[depth_right]f[light_dir]f[diffuse_left]f[diffuse_right]f[ambient_left]f[ambient_right]f[specular_left]f[specular_right]f[cut]b[disp_graph]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | S/M | 中文 Hint |
|---|---|---|---|---|---|---|
| 187 | center | T | @width/2 | 0/@width | — | 中心位置 |
| 188 | left_range | T | 100 | 0/@width | — | 左侧补正范围 |
| 189 | right_range | T | 100 | 0/@width | — | 右侧补正范围 |
| 190 | depth_left | T | 0.00 | 0/1 | M=40 | 深度 |
| 191 | depth_2 | T | 0.03 | 0/1 | M=40 | 深度 |
| 192 | depth_3 | T | 0.07 | 0/1 | M=40 | 深度 |
| 193 | depth_4 | T | 0.12 | 0/1 | M=40 | 深度 |
| 194 | depth_5 | T | 0.25 | 0/1 | M=40 | 深度 |
| 195 | depth_6 | T | 0.50 | 0/1 | M=40 | 深度 |
| 196 | depth_center | T | 1.00 | 0/1 | M=40 | 深度 |
| 197 | depth_8 | T | 0.50 | 0/1 | M=40 | 深度 |
| 198 | depth_9 | T | 0.25 | 0/1 | M=40 | 深度 |
| 199 | depth_10 | T | 0.12 | 0/1 | M=40 | 深度 |
| 200 | depth_11 | T | 0.07 | 0/1 | M=40 | 深度 |
| 201 | depth_12 | T | 0.03 | 0/1 | M=40 | 深度 |
| 202 | depth_right | T | 0.00 | 0/1 | M=40 | 深度 |
| 203 | light_dir | T | 0.5 | 0/1 | M=40 | 光源角度 |
| 204 | diffuse_left | T | 1.0 | 0/1 | M=40 | 扩散反射率(左补正范围) |
| 205 | diffuse_right | T | 1.0 | 0/1 | M=40 | 扩散反射率(右补正范围) |
| 206 | ambient_left | T | 0.0 | -1/1 | S=0.05, M=40 | 环境光(左补正范围) |
| 207 | ambient_right | T | 0.0 | -1/1 | S=0.05, M=40 | 环境光(右补正范围) |
| 208 | specular_left | T | 0.0 | 0/1 | M=40 | 镜面反射率(左补正范围) |
| 209 | specular_right | T | 0.0 | 0/1 | M=40 | 镜面反射率(右补正范围) |
| 210 | cut | C | false | — | — | 标签"补正范围剪切"：不进行补正而删除指定范围／用于裁掉装订边 |
| 211 | disp_graph | C | false | — | — | 标签"图形显示"：在上方显示图表 |

> **【实证】** 深度剖面是**对称 13 抽头**：`0.00,0.03,0.07,0.12,0.25,0.50,1.00,0.50,0.25,0.12,0.07,0.03,0.00`，中心 `depth_center=1.00` 位于第 7 项。**08 §4.2 写"14 个深度 Track"是数错，实际 13 个**（`MangaMeeya.def:190-202` 共 13 行）。光照模型参数共 7 个（1 光源角＋2 漫反射＋2 环境光＋2 镜面反射）。

### 3.20 `[レベル補正]`（色阶调整）7 参数 — `MangaMeeya.dll+0x3ac24`

注册串：`c[low]i[high]i[middle]i[dither]b[min]i[max]i[graph]b`

| 行 | 参数 | 控件 | 默认 | Min/Max | 中文 Hint |
|---|---|---|---|---|---|
| 215 | low | T | 0 | 0/254 | 输入电平(Low) |
| 216 | high | T | 255 | 1/255 | 输入电平(High) |
| 217 | middle | T | `(@low+@high+1)/2` → 128 | 1/255 | 输入电平(Middle)（`@low`/`@high` 为按名引用；+1 使中点上偏） |
| 218 | dither | C | false | — | 标签"阶调补正"：用误差扩散法进行阶调补正 |
| 219 | min | T | 0 | 0/254 | 输出电平(Min) |
| 220 | max | T | 255 | 1/255 | 输出电平(Max) |
| 221 | graph | C | false | — | 标签"直方图显示"：显示亮度直方图 |

---

## 4. 攻克 07 报告标【推断】的几处

### 4.1 リサイズ 7 模式 ↔ `param_21`：**命题本身需推翻**【实证】

1. **【实证】** `param_21` 不是模式号。`research/15-滤镜编号定案.md:76` 已修正 07 §1.2/§4.2：`0x4562d0.c:1099-1101` 把 `param_10`（ScaleFilter）作为**最后**一参传给 `ResizeProc2`，即 `param_22`；`local_f4c = (void*)(uVar25 & 0xff)` 才是 `param_21`。`0x6101c6d0.c:89-92` 的 `if (param_22==6 || param_22==7) local_88=2` 直接坐实 `param_22` 是滤镜编号。
2. **【实证，本轮新增】** `param_21` 的精确语义＝**像素格式码的低字节，即每像素位数**。主程序用完整 32 位格式码：`0x20000008` (GRAY8)、`0x2000000c` (YV12,12bpp)、`0x20000010` (YUY2,16bpp)、`0x20000018` (YUV24)、`0x10000018` (RGB24)、`0x10000020`/`0x40000020` (RGB32)，见 `0x44f280.c:96-303` 与 `0x4562d0.c:826`；`& 0xff` 后恰为 `0x08/0x0c/0x10/0x18/0x20`。函数指针表见 `0x44ef30.c:64-78`（`DAT_00503e50..88`）。07 §4.2 说的"`0x18/0x20` 用两维独立 1D 表、其他用多重表"正确反映了 RGB 平面与 YUV 平面的分派差异，但把它们解释成"七档模式"是错的。

| `param_21` | 完整格式码例 | 像素格式 | 证据 |
|---|---|---|---|
| `0x08` | `0x20000008` | GRAY8（8bpp，写 U/V=0x80） | `0x44f280.c:99-137` |
| `0x0c` | `0x2000000c` | YV12（12bpp，平面） | `0x44f280.c:139-155`，转 `DAT_00503e54`=`ConvertYV12toYUY2` |
| `0x10` | `0x20000010` | YUY2（16bpp） | `0x44f280.c:139-148`；`DAT_00503e70`=`ConvertYUY2toBGR24`、`DAT_00503e7c`=`ConvertYUY2toGRAY` |
| `0x18` | `0x20000018` / `0x10000018` | YUV24 / RGB24 | `0x44f280.c:262-303` |
| `0x20` | `0x10000020` / `0x40000020` | RGB32 | `0x44f280.c:303` |

3. **【实证】** 真正的七档映射来自 `.def` Radio 顺序 + DLL 注册串 + 15 §2.3 的机器码瀑布（`FUN_6100ad50`，`0x6100ada0..0x6100ae0e`）：

| def 行 | Radio 文案 | 注册串参数 | 写入 `this+0x40`（＝`param_22`） | 与菜单 `ScaleFilter` |
|---|---|---|---|---|
| 48 | 平均画素法 | 平均画素法(b) | 2 | 2（放大退化为双三次） |
| 49 | Lanczos3リサイズ | Lanczos3リサイズ(b) | 3 | 3 |
| 50 | バイキュービック法 | バイキュービック法(b) | 4 | 4（默认） |
| 51 | 線形補間 | 線形補間(b) | 5 | 5 |
| 52 | 最近傍法 | 最近傍法(b) | **未被读取（死代码）** | 无；菜单档 1 是 GDI HALFTONE |
| 53 | 平均+シャープネス弱 | …弱(b) | 6（系数表强制降为 2，锐化强度 0x40） | 6 |
| 54 | 平均+シャープネス強 | …強(b) | 7（同上，强度 0x80） | 7 |

> **【实证】** `MangaMeeya.def:48` 的 `Radio(true,"平均画素法",0)` 是脚本默认档，但**主程序缩放默认 `ScaleFilter=4`＝双三次**（15 §2.1，`0x498760.c:155`）——二者属于不同入口（脚本滤镜 vs 显示缩放），不可混用。07 §4.2 的【推断】应整体替换为本节。

### 4.2 `トーンカーブ` 参数个数与语义【实证】

`MangaMeeya.def:123-129` 共 **6** 参数，注册串 `MangaMeeya.dll+0x3aeb4`＝`c[P1]f[P2]f[P3]f[P4]f[P5]f[グラフ]b`：5 个 float 曲线 y 值 + 1 个 bool 显示开关。**x 坐标不在参数里**，隐含等距 0/0.25/0.5/0.75/1。示例（19 §3.4 Script15/18）`トーンカーブ(0,0.1,0.6,0.85,1.0,false)` 与 `トーンカーブ(1,1,1,1,0,false)` 完全对齐 6 参。Rust 侧用 `[f32;5]` + `show_graph: bool` 即可。

### 4.3 `減色` 参数个数与语义【实证】

`MangaMeeya.def:132-139` 共 **7** 参数，注册串 `MangaMeeya.dll+0x3ae28` 给出全名：`色数(i) / 速度重視(低画質)(b) / 精度重視(中画質)(b) / Padieルーチン(高画質)(b) / ディザ強度(i) / 固定パレット(b) / 使われている色数表示(b)`。三种算法是**三个独立 bool**（Radio Group=0 互斥），不是单个 enum——脚本兼容层需保留 7 参形态；Rust 内部可归一化为 `enum QuantMethod { MedianTree, MedianNearest, Padie }` + `dither: u8` + 两个 bool。

### 4.4 `レベル補正` 参数个数与语义【实证】

`MangaMeeya.def:214-221` 共 **7** 参数，注册串 `MangaMeeya.dll+0x3ac24`：`low(i), high(i), middle(i), dither(b), min(i), max(i), graph(b)`。`middle` 默认表达式 `(@low+@high+1)/2` 是**按名引用 + 表达式**，在 def 解析期即被求值（`0x4129b0.c:656-663`），对默认值 0/255 得到 128。输入/输出各占 3+2 个字段，`dither` 夹在中间——这是脚本参数顺序的坑，Rust 结构体字段顺序应与注册串一致以便兼容。

### 4.5 `ゆがみ補正` 参数个数与语义【实证】

`MangaMeeya.def:186-211` 共 **25** 参数（08 §4.2 未给总数且深度数错）：`center + left_range + right_range + 13×depth + light_dir + diffuse×2 + ambient×2 + specular×2 + cut + disp_graph`。注册串证实深度字段命名为 `depth_left / depth_2..depth_6 / depth_center / depth_8..depth_12 / depth_right`，即对称 13 抽头；光照 7 参中 `ambient` 范围为 -1..1（其余为 0..1），注册类型全为 `f`（float），`cut`/`disp_graph` 为 `b`。【推断】光照模型只是给矫正后的形变图加明暗提示，Rust 功能等价可先只做几何矫正 + 可选 cut。

### 4.6 `グレースケールへ変換` 权重与正规化【实证】

`MangaMeeya.def:170-173` 与注册串 `c[Detect]b[...]i[Freq]f[R]f[G]f[B]f[Normalize]b`：

- R/G/B 默认 **0.299 / 0.587 / 0.114**（BT.601 luma），注册类型 `f`，Min=0 Max=1，Measure=50（Scale 空）。
- `Normalize` 默认 `true`：使 RGB 各成分总和为 1.0。默认和已为 1.0，故默认无变化；改权重后生效。
- 与 07 §3.2 的 DLL 定点实现 `gray = clamp((R*wR + G*wG + B*wB + 0x4000) >> 15)` 完全咬合；权重经 `FUN_6102d2b0` 转 15 位定点。
- 灰度**检测**（Detect=true 时）用 Cb/Cr 各 [120,136] 与 Freq=0.2% 判定，与灰度**转换**权重是两套独立逻辑，Rust 不要合并。

---

## 5. 其余 7 份 def 精读与 07 §5 对照

### 5.1 `waveletReducer.def`（2 段，24 参数）【实证】

`waveletReducer.dll+0xd24c` 注册串与 `waveletReducer.def:1-36` 的 16 控件逐一同名同序：`levelX, levelY, func, threshold1..5, type, mode, rate, debug, d2nr, d2range, d2Threshold, autoThreshold`。`wavelet2DNR.dll` 注册串（`+0xd1e0`）：`level, func, threshold1..5, type`（8 参）对应 `waveletReducer.def:40-58`。

**6 种母小波完整中译**（`waveletReducer.def:12-19` 与 `:49-58`，两处文案相同）：

| type | 原文 | 中文 |
|---|---|---|
| 0 | Haar(2Block分) | Haar（2 个块） |
| 1 | N=2のDaubechies(4Block分) | N=2 Daubechies（4 块） |
| 2 | N=3のDaubechies(6Block分) | N=3 Daubechies（6 块） |
| 3 | N=2のCoiflet(6Block分) | N=2 Coiflet（6 块） |
| 4 | N=4のDaubechies(8Block分) | N=4 Daubechies（8 块） |
| 5 | N=6のDaubechies(12Block分) | N=6 Daubechies（12 块） |

> 首段尾注完整中译：数值越大越重，但轮廓变粗糙的方式不同。Haar 最轻，但 Wavelet 缩退容易产生块噪声，建议不用；多重分辨率解析分解 2DNR 时 Haar 仍可用。数值越大，即使提高阈值也越不容易使轮廓变成方形。次段尾注：数值越大越重；与 Wavelet 缩退 NR 不同，本段 NR 手法是传统 2DNR，用 Haar 也几乎不会异常，但 level 4/5 阈值很大时会出现块噪声，此时请增大 type。

**5 种 NR 模式完整中译**（`waveletReducer.def:21-26`）：

| mode | 原文 | 中文 |
|---|---|---|
| 0 | Wavelet縮退によるNR | 基于 Wavelet 缩退的 NR（**原文未写"硬阈值"**） |
| 1 | 多重解像度解析分解2DNR | 多重分辨率解析分解 2DNR |
| 2 | Wavelet縮退によるNR(SoftThreshold) | 缩退 NR（软阈值） |
| 3 | Wavelet縮退によるNR(分布対応SoftThreshold) | 缩退 NR（分布自适应软阈值） |
| 4 | Wavelet縮退によるNR(割り算縮退) | 缩退 NR（除法缩退） |

| 参数 | 行 | 默认 | 范围 | 中文 Hint 完整中译 |
|---|---|---|---|---|
| levelX / levelY | 2-3 | 5/5 | 0..5 | 横向 / 纵向解析次数 |
| func | 4 | 0 | 0..2 | 设置要展开的平面。0:亮度 / 1:Cb / 2:Cr |
| threshold1..5 | 6-10 | 20/20/20/35/40 | 0..255 | 各级别的阈值。过高会使轮廓粗糙。虽无上限，平时应设为 20 左右。 |
| rate | 28-29 | 100 | 0..100 | mode 2/3 的软阈值中，设置对通常画面施加 Threshold 值的强度(0～100)。mode 4 改为缩退强度设置（0 以上，无上限）。 |
| debug | 31 | false | — | 调试用标志。平时请用 0。可查看 wavelet 展开值，对参数调整有帮助。 |
| d2nr | 32-33 | 0 | 0..3 | 如何处理 2DNR 结果？0:不做 / 1:取平均 / 2:取中值 / 3:不做 Wavelet 展开(仅 2DNR 模式) |
| d2range | 34 | 2 | 1..255 | 2DNR 范围 |
| d2Threshold | 35 | 30 | 0..255 | 2DNR 用阈值 |
| autoThreshold | 36 | false | — | 阈值自动设置模式标志 |

`wavelet2DNR` 的 `threshold1..5` 默认 25/60/70/75/70，Hint 中译：各级别阈值。过高轮廓会变薄。几乎不会模糊扩散到周围，但会变得平板质感，请适度。无上限。（`waveletReducer.def:43-47`）

**与 07 §5.3 对照**：07 的"6 种母小波 + 5 种 NR 模式"结论**正确**；但把 mode 0 称为"硬阈值"属【推断】——def 只写"Wavelet 缩退 NR"，应改标。07"Rust 只需 Haar + 软阈值即可视觉等价"是合理的简化建议【推断】，保留。

### 5.2 `warpsharp.def`（6 段，18 参数）【实证】

| 段（行） | 参数 | 控件 | 默认 | Min/Max | S/M | 中文 Hint（完整） |
|---|---|---|---|---|---|---|
| WarpSharp:2 | depth | T | 128 | -256/256 | — | 扭曲深度 |
| :3 | blur | T | 3 | 1/8 | — | 凹凸模糊次数。增加会变慢 |
| :4 | bump | T | 128 | 0/255 | — | 凹凸检测时的阈值。增大会使效果变锐利（原文"鋭くなるなります"系笔误） |
| :5 | cubic | T | -0.6 | -10.0/-0.1 | M=198 | 三次插值系数。（行尾注释：0.05 单位；用 Scale=0.05 也行，但浮点误差会让显示变化） |
| UnsharpMask:9 | strength | T | 64 | 0/255 | — | 强度 |
| :10 | radius | T | 3 | 1/8 | — | 模糊范围 |
| :11 | threshold | T | 8 | 0/255 | — | 阈值 |
| Xsharpen:15 | strength | T | 128 | 0/255 | — | 强度 |
| :16 | threshold | T | 8 | 0/255 | — | 阈值 |
| UVTimingH:20-22 | u/v/edge | T,T,C | 0/0/false | -16/16 | M=128 | U / V / 标签"轮廓填充"：是否填充轮廓 |
| UVTimingV:25-27 | 同上 | 同上 | 同上 | 同上 | 同上 | 同上 |
| KenKunNR:31 | strength | T | 256 | 0/256 | — | 强度 |
| :32 | radius | T | 2 | 1/3 | — | 范围 |
| :33 | threshold | T | 6 | 0/256 | — | 阈值 |

> **【实证】** `warpsharp.dll+0x24398` 注册串 `c[u]f[v]f[edge]b` 表明 UVTiming 的 u/v 是 **float**；def 的 `Track(0,-16,16, ,128, "U")` 第 5 位是 Measure=128，故滑块实际以 0.25 步进。07 §5.1 列出的 13 个注册滤镜中只有 6 段有 def（`WarpSharp/UnsharpMask/Xsharpen/UVTimingH/UVTimingV/KenKunNR`），`WarpSharpBlur(pass)`、`WarpSharpBump(threshold)`、`KenKunNRT` 等无 def 定义（注册串见 `warpsharp.dll+0x233dc..0x24404`），参数走插件默认值（D 文档 §4.5）。

### 5.3 `ColorYUY2.def`（32 参数）【实证】

`ColorYUY2.dll+0x1382c` 注册串：`c[gain_y]f[off_y]f[gamma_y]f[cont_y]f[... 每通道 4 项 × 6 通道 ...][levels]s[opt]s[matrix]s[debug]i[hscale]i[x]i[y]i[interpolation]s[convert]s[interlaced]b`。

> **【实证，本轮新发现】** def 的控件顺序（gain 全组 → cont 全组 → gamma 全组 → off 全组）与注册串顺序（每通道 gain/off/gamma/cont 交错）**不同**。因为 `ColorYUY2.def` 所有参数都写了名字（具名式），解析器按字段名落位，顺序无关。这是"具名式"存在的直接理由；若把此 def 改成匿名式，脚本参数会全部错位。

| 组（行） | 参数 | 控件 | 默认 | Min/Max | 中文 Hint 完整中译 |
|---|---|---|---|---|---|
| 2-7 | gain_y/u/v/r/g/b | T ×6 | 0 | -256/256 | 亮度"（以值=0 为基点放大缩小（比率 ±256 为 2 倍））／其余 5 条分别为 色差(Cb)／色差(Cr)／R 成分／G 成分／B 成分（首条原文 `輝度\"` 有多余转义引号，系笔误） |
| 9-14 | cont_y/u/v/r/g/b | T ×6 | 0 | -256/256 | 亮度／色差(Cb)／色差(Cr)／R/G/B 成分／对比度指定，以中心(128)为基点放大缩小（比率 ±256 为 2 倍） |
| 16,19-21 | gamma_y/r/g/b | T ×4 | 0 | 0/256 | 亮度 / R / G / B 成分的 gamma 值（0 为等倍） |
| 17-18 | gamma_u/v | H | 0 | — | 隐藏（无 U/V gamma 参数） |
| 23-28 | off_y/u/v/r/g/b | T ×6 | 0 | -255/255 | 亮度 / 色差(Cb) / 色差(Cr) / R / G / B 成分偏移，按指定值平移(-255～255) |
| 30 | levels | E | `""` | — | 尺度补正 = `"TV->PC"` / `"PC->TV"` / `"PC->TV.Y"` / `""`／（在 YUV 的 gain、off、cont、gamma **之前**应用） |
| 31 | opt | E | `""` | — | `"coring"`：把输出按 ITU-R BT.601 饱和指定（Y 超出 16～235 取 16 或 235；UV 超出 16～240 取 16 或 240） |
| 32 | matrix | E | `""` | — | `"rec.709"`：调试消息的 RGB 值按 Rec. BT.709 显示（默认 Rec. BT.601）——**仅影响调试输出** |
| 33-38 | debug | E | 0 | — | 0(默认):无 / 1:输出信息到调试消息 / 2:显示 YUV 直方图 / 3:YUV 直方图+调试消息 / 4:显示 RGB 直方图 / 5:RGB 直方图+调试消息 |
| 39 | hscale | E | 70 | — | 默认=70：直方图的 scale 指定(10-100 %) |
| 40-41 | x | E | `""` | — | 显示坐标 (x,y),(x+1,y),(x+2,y),(x+3,y)／(x,y+1),…,(x+3,y+1) 的 yuv 值（有直方图时有效） |
| 42-43 | y | E | `""` | — | 同上 |
| 44-46 | interpolation | E | `""` | — | YUY2 每 4 像素从前后 UV 值插值，width 须为 4 的倍数／= `"411->422"`：对象为 pixel 4,5,8,9,12,13,…,(w-4),(w-3)，插值式 `((n-1)+(n+1))/2`／= `"411->422R"`：对象为 pixel 2,3,6,7,…,(w-6),(w-5)，插值式 `((n-1)+(n+1)+1)/2` |

> 与 07 §5.4 对照：07 关于 `levels` 先于 gain/off/cont/gamma、`opt=coring` 钳位、gamma=0 等倍三点均被 def 逐字证实；本报告补充"def 顺序 ≠ 注册顺序"与"U/V gamma 被 Hide 隐藏"。

### 5.4 `AdjustColor.def`（12 参数）【实证】

`AdjustColor.dll+0x6978` 注册串 `c[low1]i[high1]i[low2]i[high2]i[low3]i[high3]i[loose]i[looseUV]i[center]i[centerUV]i[selectmax]b[UV]b` 与 def 逐一同名同序。

| 行 | 参数 | 默认 | 范围 | 中文 Hint 完整中译 |
|---|---|---|---|---|
| 2-3 | low1/high1 | 0/255 | 0..255 | 补正最小值／最大值（YUY2 时为 Y，RGB24/32 时为 B） |
| 4-5 | low2/high2 | 0/255 | 0..255 | 补正最小值／最大值（YUY2 时为 U，RGB24/32 时为 G） |
| 6-7 | low3/high3 | 0/255 | 0..255 | 补正最小值／最大值（YUY2 时为 V，RGB24/32 时为 R） |
| 9 | loose | 2000 | 0..65535 | 从数据最大最小范围丢弃的像素数(RGB, YUV) |
| 10 | looseUV | 2000 | 0..65535 | 子设置：UV 的丢弃像素数与 Y 分别指定 |
| 12 | center | -1 | -1..255 | 指定基准（中央）点（-1 表示无基准点） |
| 13 | centerUV | -1 | -1..255 | 子设置：UV 的基准点（-1 表示同 center） |
| 15 | selectmax | false | — | 标签"center 时用前后 MAX 计算尺度"（false 时用 MIN 计算）；原文含半角片假名 `ｽｹｰﾙ` |
| 16 | UV | true | — | 标签"UV 补正有效(YUY2)"：YUY2 时不只补正 Y 也补正 UV |

### 5.5 `_2DCleanYUY2.def`（7 参数）【实证】

| 行 | 参数 | 控件 | 默认 | 范围 | 中文 Hint 完整中译 |
|---|---|---|---|---|---|
| 2 | interlaced | C | **0**（未写 Default） | — | 标签"隔行用"：隔行时比较对象行每隔 1 行 |
| 3 | thresholdY | T | 9 | 0..256 | 亮度信息的阈值 |
| 4 | thresholdU | T | **0**（未写 Default） | 0..256 | 色差信息(Cb, B-Y)的阈值 |
| 5 | thresholdV | T | **0**（未写 Default） | 0..256 | 色差信息(Cr, R-Y)的阈值 |
| 6 | radiusX | T | 2 | 0..3 | 比较点的范围 |
| 7 | radiusY | T | 2 | 0..9 | 比较点的范围 |
| 8-12 | dmode | T | 0 | 0..4 | `=0` 通常／`=1` 边缘显示为黑／`=2` 边缘黑、其他白／`=3` 边缘取原值和处理值的平均 `new=(current+new+1/2)/2`／`=4` 边缘保持原值，即不处理 `new=current` |

> 07 未覆盖该插件；本表补齐。08 §4.2 已指出 thresholdU/V 无默认值——本报告进一步用解析器 schema（`0x4129b0.c:185-190`）确认缺省为 0。

### 5.6 `lanczos3.def` / `SimpleResize.def`（各 2 参数）【实证】

| 文件:行 | 段 | 参数 | 默认 | Min/Max | S | 中文 Hint |
|---|---|---|---|---|---|---|
| `lanczos3.def:1-3` | `[Lanczos3Resize]` | 幅 / 高 | @width / @height | 4/2048 | 2 | 缩放后的宽度／高度（行尾注释：2 像素单位变化） |
| `SimpleResize.def:1-3` | `[SimpleResize]` | 幅 / 高 | @width / @height | 4/2048 | 2 | 同上 |

注册串分别为 `lanczos3.dll+0x131fc` / `SimpleResize.dll` 的 `c[width]i[height]i`。与 `MangaMeeya.def:46-47` 的 Max=4096 不同（此处 2048）。07 §5.2 的 Lanczos3 核结论不受影响；§5.4 对 `SimpleResize` 标的【未明】仍在——def 只给宽高，核函数未定位。

---

## 6. 对 07 报告的补正清单

| # | 07 原文位置 | 原表述 | 本报告结论 | 等级 |
|---|---|---|---|---|
| 1 | §1.2、§4.2 | `param_21`＝模式、`param_22`＝核类型 | **反了**：`param_22`＝滤镜模式(ScaleFilter)，`param_21`＝像素格式码低字节。15 §2 已修正；本报告 §4.1 给出 5 种格式码表 | 【实证】 |
| 2 | §4.2 | "`param_21` 的 0x8/0xc/0x10/0x18/0x20 对应七种 Radio" | 命题作废；七档模式值见 `FUN_6100ad50` 机器码（2/3/4/5/死代码/6/7），菜单另有 HALFTONE=1 占位 | 【实证】 |
| 3 | §4.2 | "0x18/0x20 用两维独立 1D 表，0x8/0xc/0x10 用多重表" | 分派现象保留，但解释改为"RGB(24/32bpp) 与 YUV/GRAY 平面架构差异"，非档位差异 | 【实证】 |
| 4 | §5.3 | "mode 0＝硬阈值" | def 原文只写「Wavelet縮退によるNR」，无"硬"字；降为【推断】，Rust 实现不必假定硬阈值 | 【实证】原文／【推断】语义 |
| 5 | §5.1 | warpsharp 注册约 13 个滤镜 | def 只定义 6 段；`WarpSharpBlur/WarpSharpBump/KenKunNRT` 等无 def，参数走插件默认 | 【实证】 |
| 6 | §5.4、`§3.4` | ColorYUY2 的 `levels` 先于 gain 等 / matrix 仅调试 | 两点被 `ColorYUY2.def:30,32` 逐字证实；补充 def 顺序≠注册顺序（具名式规避） | 【实证】 |
| 7 | §3.4 / §6 | 灰度权重 0.299/0.587/0.114 可配 + 归一 | `MangaMeeya.def:170-173` 实证；默认和=1.0 使 Normalize 默认无实际变化；三项注册类型 `f` | 【实证】 |
| 8 | 关联 19 §3.4 | `@DstWidth/@DstHeight` 被列为"新见变量" | 实为官方 `@パラメータ名` 按名引用（D 文档 §4.2 已载）；同类还有 `@low/@high/@grid_space` | 【实证】 |
| 9 | 关联 08 §4.2 | ゆがみ補正"14 个深度 Track" | 实际 13 个（`MangaMeeya.def:190-202`）；总参数 25 | 【实证】 |
| 10 | 关联 08 §4.2 | テキスト表示 25 参数未说明后 7 项 | 注册串实证：`オプション1..3`=混合 Radio、`4..6`=装饰 Radio、`7`=抗锯齿 | 【实证】 |
| 11 | §6 | `ScaleFilter` 建议枚举沿用 09 的 1..5 错位表 | 以 15 定案为准（1=HALFTONE/2=平均/3=Lanczos/4=双三次/5=线性/6=7=锐化），09/07 的旧枚举作废 | 【实证】 |

---

## 7. Rust 滤镜参数结构建议

### 7.1 三层分离【实证依据 → 推断设计】

```
DefParam          { name: String, kind: ControlKind, default: DefaultExpr,
                    min: Option<f64>, max: Option<f64>, scale: Option<f64>,
                    measure: Option<u32>, label: Option<String>, group: Option<u32>,
                    hint: Option<String>, width: Option<u32>, line: Option<u32> }
ControlKind       = Edit | Track | Check | Radio | Hide
DefaultExpr       = Literal(Value) | Expr(String)   // @width/2, (@low+@high+1)/2 求值期展开
RuntimeParam      = Value::{Bool, Int(i32), Float(f32), Str(String)}
FilterSpec        { av_name: String, params: Vec<DefParam>, arg_types: Vec<ArgType> }
```

- **【实证】** `ControlKind` 只能有 5 个变体（`0x4129b0.c:133-137`）；`Default/Min/Max/Scale/Measure/Hint/Label/Group/Width/Line` 是字段。
- **【实证】** `ArgType` 取注册串的 `b/i/f/s/c`，决定默认值强制转换（`0x4129b0.c:666-689`）。
- **【推断】** GUI 专属字段（Scale/Measure/Hint/Width/Line/Group/Label）不必进入运行时算子结构——它们只影响滑块步长和提示；功能等价只保留 `Default/Min/Max`。

### 7.2 各滤镜结构草图【推断】

```rust
// 脚本兼容层：Radio 保持"多个 bool"，不要压成 enum（否则 7 参脚本会错位）
struct ResizeArgs { width: i32, height: i32, modes: [bool; 7] }  // 实际只处理 idx 0,1,2,3,5,6
struct ToneCurve   { p: [f32; 5], show_graph: bool }
struct ReduceColor { colors: u32, method: [bool; 3], dither: u32, web_safe: bool, show_colors: bool }
struct Levels      { low: i32, high: i32, middle: i32, dither: bool, out_min: i32, out_max: i32, histogram: bool }
struct WarpArgs    { center: i32, left: i32, right: i32, depth: [f32; 13], light_dir: f32,
                     diffuse: [f32; 2], ambient: [f32; 2], specular: [f32; 2], cut: bool, graph: bool }
struct GrayArgs    { detect: bool, cb: (u8,u8), cr: (u8,u8), freq: f32,
                     rgb_weight: [f32; 3], normalize: bool }
```

其余：`UnsharpMask{strength,radius,threshold}`（注意两个 def 的 radius 默认 1/3 要分开）；`ColorYUY2` 用 6 通道 `[f32;4]` 数组 + 8 个字符串/整数选项（**字段顺序按注册串的每通道交错序**，不按 def 的分组序）；`waveletReducer` 用 `level:[u8;2]`, `threshold:[u8;5]`, `type:u8`, `mode:u8` + d2nr 四参；`warpsharp` 的 `cubic` 用 f32 + Measure=198 对应 0.05 步长。

### 7.3 若实现"薄 def 加载器"【推断】

1. 词法器复用脚本引擎的 token 规则（`12` §2.2）：`[`/`]` 段头、`=`具名、`(`/`)` 嵌套、`,` 分隔、双引号串、`@` 合并标识符、`true/false`。
2. 每个控件维护"当前字段下标"，具名赋值显式设置下标、每次提交后自增（`0x4129b0.c:520-570`）——这就同时支持 §2.3 的三种写法。
3. 缺字段取 schema 默认：`Edit=("" ,120,1,"")`、`Track=(0,0,255,1,0,"")`、`Check=(0,"","")`、`Radio=(0,"",0,"")`、`Hide=(0)`。
4. Default 串必须先跑表达式求值器再按 `ArgType` 转型；`@参数名` 引用要求同段内参数已解析，故求值放在**整段解析完成后**（`0x4129b0.c:650-689` 是在 `)` 收尾时统一处理的）。
5. 参数名省略时按段内控件顺序与 `arg_types` 对齐；具名段（ColorYUY2 等）顺序可与注册串不同，不要据 def 顺序重建 Avisynth 调用。

---

## 8. 证据与可复核性

- def 行号均指 `research/r7-work/*.def`（UTF-8 转码版）；原始 Shift-JIS 版在 `original/AvisynthPlugin/`，内容一致。
- 《定義ファイル説明》转码命令：`python3 -c "print(open(p,'rb').read().decode('cp932'))"`；文件名因 mojibake 含反引号，须用 glob 取路径。
- 注册串提取：对 DLL 原始字节做 `[\x20-\x7e\x81-\x9f\xe0-\xfc]...` 正则扫描后 `cp932` 解码；已在本报告标注文件内偏移。
- EXE 字符串常量：`0x4e68c0`=`Min`、`0x4e68bc`=`Max`、`0x4e68c4`=`0`、`0x4e68c8`=`1`、`0x4e68a8`=`255`、`0x4e68cc`=`120`、`0x4e68d0`=`Line`、`0x4e68e0`=`Hint`、`0x4e5be5`=空串；按 PE 节表 RVA→raw 偏移换算。
- **未明残留**：`モノクロ化_2諧調` 阈值等于判定；`SimpleResize` 的核函数；`[縦横比固定リサイズ]` 7 Radio 在 `FUN_6100f590` 中的逐档机器码（15 未覆盖该创建函数）；warpsharp 中无 def 的 7 个滤镜的参数默认值。以上均不影响本报告已给参数契约的正确性。

*（报告完）*
