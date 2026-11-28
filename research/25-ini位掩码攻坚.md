# ini 位掩码攻坚：`[Config] SubFolder` 与 `[ThumbNailN] Name`

> 第六轮攻坚。目标：闭合 `research/13 §4 #4`、`research/19 §5`、`research/21 §5` 标注的两项【未明】。
> 证据等级：**【实证】**＝反编译伪代码语句、原始字节反汇编或 ini 键值可直接复核（给出文件:行 / VA）；**【推断】**＝多处实证收敛但无单一直接语句；**【未明】**＝证据仍不足。
> 结论先行：**两项均已定案**。
> - `SubFolder` 是 **3 组"读入确认模式"的打包位掩码**：`bits0-1`＝子文件夹三态（0=询问/1=读入/2=不读入），`bit2`＝读入文件夹内书库，`bit3`＝读入书库内书库。`14=0b1110` 经归一化后等价于 `2`（不读入子文件夹）。
> - `[ThumbNailN] Name` **不是 regex 字符串，而是"缩略图下方显示文件名的行数"**：`0`＝不显示，`1`＝显示 1 行，`2`＝显示 2 行（每行 12 px）。13 报告的 `string(regex)` 标注确属误植。

---

## 1. 攻坚背景与方法

### 1.1 前序报告留下的口子

| 项 | 前序结论 | 出处 |
|---|---|---|
| `SubFolder=14` | 【实证】14=0b1110 为位掩码组合；逐位语义【未明】 | `research/13-ini全量与Susie取证.md:126`、`:1064` |
| `SubFolder` 高位 | 【未明】 | `research/19-日文原厂规格.md:752`、`research/21-双版本与配置取证.md:450` |
| `[ThumbNailN] Name` | 13 报告标 `string(regex)`；19 报告疑小整数枚举，标【未明】 | `research/13-ini全量与Susie取证.md:309/325/341/357/373`、`research/19-日文原厂规格.md:278` |

### 1.2 本轮采用的方法

1. **伪代码层**：在 `research/r5-work/decomp-main/decomp/functions/*.c`（3198 份）中先搜 ini 键名字面量，再沿全局变量的全部引用点追踪数据流。
2. **字节层**：对于 Ghidra 未覆盖的函数间隙（本轮恰好命中关键函数 `0x408d30` 线程体），直接对 `original/MangaMeeya.exe` 用 `objdump -D -b binary -m i386` 反汇编原始字节，以 `ImageBase=0x400000`、`.text VA 0x401000@Raw 0x1000`、`.rdata VA 0x4e5000@Raw 0xe5000` 做 VA↔文件偏移换算（PE 头实读）。
3. **交叉验证**：用 `original/MangaMeeya.ini`（实测）、`research/r5-work/C-manga-profile.ini`（原厂样本）、`research/r5-work/H-recommended-config.ini`（原厂推荐配置）及日文原厂文档的字面字符串锚定位测试分支。
4. 所有关键结论均落到 **VA + 字节序列 / 伪代码文件:行**，可独立复核。

---

## 2. 目标 1：`[Config] SubFolder=14` 逐位语义

### 2.1 值的读取、保存与内存落点（实证）

配置加载器 `FUN_004...`（`0x498760.c`）以默认值 `0` 读入 `SubFolder`：

```c
// research/r5-work/decomp-main/decomp/functions/0x498760.c:300
FUN_004442e0(auStack_104e0,"Config","SubFolder",0,&DAT_00505c18,cVar31);
```

配置保存器 `0x478df0.c` 把同一全局变量写回 ini：

```c
// research/r5-work/decomp-main/decomp/functions/0x478df0.c:160
FUN_004446c0(auStack_1023c,"SubFolder",DAT_00505c18);
```

**【实证】** 因此 `DAT_00505c18` 是 `SubFolder` 的唯一权威内存映像，默认 `0`，实测 ini 为 `14`（`original/MangaMeeya.ini:66`），原厂样本为 `2`（`research/r5-work/C-manga-profile.ini:18`）。

`DAT_00505c18` 的全部写入/读取引用（grep 全量，6 处）：

| 位置 | 动作 |
|---|---|
| `0x498760.c:300` | ini → 全局（默认 0） |
| `0x478df0.c:160` | 全局 → ini |
| `0x4a5390.c:320, :363` | `iVar10 = DAT_00505c18` → `DAT_00504d8c[9] = iVar10` |
| `0x429d70.c:163`、`0x4a8ef0.c:2501` | `FUN_00426df0(obj+0xfc, DAT_00505c18)`：格式化为十进制串写入枚举对象的 `+0xfc` 字符串字段 |
| `0x49cde0.c:216` | `lVar14 = FUN_00424cc0(DAT_00503658 + 0xfc)`：`FUN_00424cc0` 内为 `_atol`（`0x424cc0.c:19-22`），把字符串还原为整数 |
| `0x4bce80.c:1346-1374` | 临时用收藏夹条目的子文件夹标志覆盖全局，调用 `FUN_00429d70` 后恢复 |

**【实证】** 关键落点是 `DAT_00504d8c[9]`（`0x4a5390.c:363`）——因为 `DAT_00504d8c` 是 `int *`，索引 9 即字节偏移 `9*4 = 0x24`。这个 `+0x24` 偏移正是后文位测试现场读取的字段，形成闭环。

### 2.2 位测试现场：`0x408d86`–`0x408df3`（实证，原始字节）

`FUN_00429d70` 创建的枚举线程以 `0x408d30` 为入口（`0x4098d0.c:116` 的 `FUN_004cd5d2(..., &DAT_00408d30, ...)` 即 `CreateThread`）。该线程体不在 Ghidra 导出的 3198 份伪代码中（分析间隙），故直接反汇编原始字节。**VA 0x408d70 起关键反汇编**（`objdump -D -b binary -m i386 --start-address=0x8d70 original/MangaMeeya.exe`）：

```asm
8d86: 8b 46 24        mov  eax, [esi+0x24]     ; eax = 条目子文件夹标志（即 SubFolder 值）
8d89: a8 01           test al, 1               ; 测 bit0
8d8b: 89 5d fc        mov  [ebp-0x4], ebx      ; 三个模式变量清零
8d8e: 89 5d c4        mov  [ebp-0x3c], ebx
8d91: 89 5d c8        mov  [ebp-0x38], ebx
8d94: 89 5d cc        mov  [ebp-0x34], ebx
8d97: c7 45 98 70 5c 4e 00  movl $0x4e5c70,[ebp-0x68]  ; "Read subfolders as well?"
8d9e: c7 45 9c 50 5c 4e 00  movl $0x4e5c50,[ebp-0x64]  ; "Read inside archives as well?"
8da5: c7 45 a0 08 5c 4e 00  movl $0x4e5c08,[ebp-0x60]  ; "Also read in Archives? (extracts to temp. directory first)"
8dac: 74 24           je   0x8dd2               ; bit0==0 → 另一分支
; ---- bit0==1 分支 ----
8dae: 8a c8           mov  cl, al
8db0: 80 e1 04        and  cl, 4               ; 测 bit2
8db3: f6 d9           neg  cl                  ; CF = (bit2!=0)
8db5: 8a d0           mov  dl, al
8db7: c7 45 c4 01 00 00 00 movl $0x1,[ebp-0x3c] ; 子文件夹模式 = 1（读入）
8dbe: 1b c9           sbb  ecx, ecx            ; ecx = bit2 ? -1 : 0
8dc0: 80 e2 08        and  dl, 8               ; 测 bit3
8dc3: 83 c1 02        add  ecx, 2              ; ecx = bit2 ? 1 : 2
8dc6: f6 da           neg  dl                  ; CF = (bit3!=0)
8dc8: 1b d2           sbb  edx, edx            ; edx = bit3 ? -1 : 0
8dca: 83 c2 02        add  edx, 2              ; edx = bit3 ? 1 : 2
8dcd: 89 55 cc        mov  [ebp-0x34], edx     ; 书库内书库模式 = bit3 ? 1 : 2
8dd0: eb 0f           jmp  0x8de1
; ---- bit0==0 分支 ----
8dd2: b9 02 00 00 00  mov  ecx, 2
8dd7: 84 c1           test al, cl              ; 测 bit1
8dd9: 74 09           je   0x8de4               ; bit1==0 → 三模式保持 0（询问）
8ddb: 89 4d c4        mov  [ebp-0x3c], ecx      ; =2
8dde: 89 4d cc        mov  [ebp-0x34], ecx      ; =2
8de1: 89 4d c8        mov  [ebp-0x38], ecx      ; =2
8de4: a8 03           test al, 3
8de6: 75 0c           jne  0x8df4
8de8: 89 5e 24        mov  [esi+0x24], ebx      ; bit0=bit1=0 → 标志清零（询问态）
```

**【实证】** 三个模式值 `0/1/2` 与三个字符串一一对应，且 `0/1/2` 语义与 `.lst` 第 9 列原厂文档一致（`research/r5-work/B-favorite-list-format.txt:42-45`、`research/19-日文原厂规格.md:143`）：**0=弹确认对话框 / 1=直接读入 / 2=直接不读入**。

字符串字面量实读（`MangaMeeya.exe` 文件偏移→VA，`python3` 解码 Shift-JIS/ASCII）：

| VA | 内容 |
|---|---|
| `0x4e5c08` | `Also read in Archives?\r\n(extracts to temp. directory first)` |
| `0x4e5c50` | `Read inside archives as well?` |
| `0x4e5c70` | `Read subfolders as well?` |
| `0x4e5c98` | `Check`（对话框标题） |
| `0x4e5ca0` | `Numerating`（进度提示） |

### 2.3 打包回写：模式值重新压回 `+0x24`（实证）

同一线程在后段把三个模式变量重新打包并写回结构体的 `+0x24`（`objdump --start-address=0x9374`）：

```asm
9374: 8b 45 cc        mov  eax, [ebp-0x34]      ; 书库内书库模式
9377: 8b 4d c8        mov  ecx, [ebp-0x38]      ; 文件夹内书库模式
937a: 83 e0 01        and  eax, 1
937d: 03 c0           add  eax, eax             ; <<1
937f: 83 e1 01        and  ecx, 1
9382: 0b c1           or   eax, ecx
9384: 8b 4d d4        mov  ecx, [ebp-0x2c]       ; 条目结构指针
9387: 03 c0           add  eax, eax             ; <<2
9389: 03 c0           add  eax, eax             ; <<3（合计 <<4 于 eax 初值）
938b: 0b 45 c4        or   eax, [ebp-0x3c]       ; OR 子文件夹模式（bits0-1）
938e: 80 b9 a8 00 00 00 00 cmpb $0, [ecx+0xa8]
9395: 89 41 24        mov  [ecx+0x24], eax       ; 回写打包后的位掩码
```

由 `((m3 & 1)<<1 | (m2 & 1)) << 2 | m1` 得打包公式：

```
packed = (m3 & 1) << 3 | (m2 & 1) << 2 | (m1 & 0x3)
```

其中 `m1`＝子文件夹模式（0/1/2，占 bits0-1），`m2`＝文件夹内书库读入标志（bit2），`m3`＝书库内书库读入标志（bit3）。这与 `0x408d86` 读取的 `+0x24` 是**同一字段、同一编码**——闭环成立。

**【实证】** 结构体身份核对：`0x491010.c:70-71` 对 `DAT_00504d8c + 0xac` 做 `SendMessageA(hwnd,0x111,2,0)`；汇编 `0x8f8a` 后有 `mov 0xac(%ecx),%edx; ... call *0x4e54c0`（`PostMessageA`），字段布局完全一致，确认 `[ecx+0x24]` 即 `DAT_00504d8c[9]`。

### 2.4 位→语义表（结论）

| 位 | 掩码 | 控制对象 | 取值语义（实证） |
|---|---|---|---|
| bit0 | `0x1` | 子文件夹读入三态**高位** | 置 1：子文件夹模式=`1`（直接读入子文件夹） |
| bit1 | `0x2` | 子文件夹读入三态**低位** | bit0=0 且置 1：三模式全部=`2`（直接不读入，连书库一起不读） |
| bit2 | `0x4` | 文件夹内书库 | 仅 bit0=1 时有效：置 1→模式`1`（读入文件夹内书库）；否则模式`2`（不读入） |
| bit3 | `0x8` | 书库内书库（临时解压） | 仅 bit0=1 时有效：置 1→模式`1`（读入书库内书库）；否则模式`2`（不读入） |

两位的合解（bit0/bit1 作为 2-bit 三态字段）：

| bit1 bit0 | 子文件夹模式 m1 | 含义 |
|---|---|---|
| `00` | `0` | 每次弹 "Read subfolders as well?" 让用户确认 |
| `01` | `1` | 直接读入子文件夹（不再询问） |
| `10` | `2` | 直接不读入子文件夹（不再询问），且 bit2/bit3 被忽略 |
| `11` | `1`（走 bit0 分支） | 同 `01`，实际按"直接读入"处理 |

### 2.5 用实测值 14 验证（实证）

`14 = 0b1110`：bit0=0，bit1=1，bit2=1，bit3=1。

1. `0x8d89` `test al,1` → bit0=0 → 跳 `0x8dd2`；
2. `0x8dd7` `test al,2` → 14&2=2≠0 → `m1=m2=m3=2`；
3. `0x8de4` `test al,3` → 14&3=2≠0 → 标志不清零；
4. `0x9374` 打包：`(2&1)<<3 | (2&1)<<2 | 2 = 2` → `[esi+0x24] = 2`。

**【实证】** `SubFolder=14` 被归一化成 `2`，即"直接不读入子文件夹"。这与 `research/r5-work/C-manga-profile.ini:18` 的 `SubFolder=2` 及原厂文档「2=不读入子文件夹」（`research/19-日文原厂规格.md:143`）完全一致。`14` 中多出的 `0x4+0x8` 在 bit1=1 时被忽略，是**冗余位**（推测为 UI 在勾选"不读入"时把三个复选框位一次性置位的结果）【推断】。

### 2.6 澄清：`.lst` 第 9 列与 `[Config] SubFolder` 的关系

**【实证】** 原厂文档中的「サブフォルダフラグ 0=确认/1=读入/2=不读入」（`research/r5-work/B-favorite-list-format.txt`、`research/19:143`）描述的是 **`.lst` 书库列表文件第 9 列**（每个条目自带的标志），并非 ini 键。二者通过 `0x4bce80.c:1346-1374` 关联：浏览收藏夹/书库时，程序用条目的第 9 列值临时覆盖全局 `DAT_00505c18`，再调 `FUN_00429d70` 进入同一枚举/确认逻辑。因此 13 报告把 ini 与 `.lst` 文档混为一谈是**概念性错误**，本轮予以纠正。

### 2.7 仍存疑处

- **【未明】** 三个确认对话框在运行时究竟由哪一段 UI 代码消费 `m1/m2/m3`（本轮只定位到模式值的计算与回写，对话框分支位于同一线程的其它间隙，未逐条还原）。但"0/1/2→询问/读入/不读入"由原厂文档和字符串双重锚定，不影响 Rust 侧语义等价。
- **【推断】** `14` 与 `2` 完全等价的结论基于打包公式；若未来版本让 bit2/bit3 在 bit1=1 时仍生效，需重新评估。本轮针对 ver6.5 样本成立。

---

## 3. 目标 2：`[ThumbNailN] Name` 精确语义

### 3.1 13 报告的误标（实证）

13 报告在 `[ThumbNail1..5]` 段把 `Name` 统一标为 `string(regex)`「搜索条件：文件名正则」（`research/13-ini全量与Susie取证.md:309,325,341,357,373`）。但：

- **【实证】** 实测 ini 五档 `Name` 值为 `0/0/1/1/0`（`original/MangaMeeya.ini:222,235,248,261,274`），原厂样本为 `2/0`（`research/r5-work/C-manga-profile.ini:52,61`）——全为小整数，无任何正则串。
- **【实证】** 正则语法确属 `[Find] Name`：`DAT_00500aa4` 为 `std::string`，`FUN_004cc670` 编译、`FUN_004cc1d0` 匹配（`research/16-子系统序列化.md:89,107-108`）。
- **【实证】** 配置加载器把 `Name` 当**整数**读入：`FUN_004442e0(...,"Name", ..., piVar20+2, cVar31)`（`0x498760.c:380`）；保存器同理 `FUN_004446c0(...,"Name",puVar17[2])`（`0x478df0.c:310`）。`piVar20` 为 `int *`，`+2` 即结构偏移 `+8`。

结论：13 报告的 `string(regex)` 标注**确属误植**，19 报告 `:278` 的质疑成立。

### 3.2 Name 字段 → `DAT_00504f2c` → 文本行数（实证）

缩略图预设数组以 `DAT_00505004` 为基址，每档步长 `0x4b`（75）个 `int`＝300 字节（`0x498760.c:366-383`、`0x478df0.c:296-311`）。`Name` 字段位于 `DAT_00505004 + 8`（即 `DAT_0050500c`）。

缩略图加载函数 `FUN_004a32d0` 读取该字段：

```c
// research/r5-work/decomp-main/decomp/functions/0x4a32d0.c:417-418
iVar8 = (int)local_7c0 * 300;     // local_7c0 = 预设索引 0..4
local_794 = iVar8;               // 预设字节偏移
// ... :538-543
if (local_7c8._3_1_ == '\0') {
  DAT_00504f2c = *(int *)((int)&DAT_0050500c + local_794);  // ← Name 值
} else {
  DAT_00504f2c = 0;
}
iVar8 = DAT_00504f2c * 0xc;       // 每行 12 像素
if (0 < iVar8) { iVar8 = iVar8 + 4; }  // 非零时额外 4px 边距
```

**【实证】** `DAT_00504f2c` 就是"当前预设的 Name 值"，被用作**文本行数**：

- `0x4a32d0.c:1075`：`DAT_00504f58 = CreateFontA(0xc, ...)`——字体高度 `0xc`＝12 px，与 `Name * 0xc` 对应；
- `0x4a32d0.c:1127-1131`：`if (DAT_00504f2c != 0) { SelectObject(pHVar22, DAT_00504f58); SetBkMode(...,1); SetTextColor(...,0xffffff); }`——**Name=0 时不选用名称字体、不绘制名称**；
- `0x4b9380.c:1636`：`if ((0 < DAT_00504f2c) && (local_c64 != 0))`——Name>0 才进入名称绘制循环；
- `0x4b9380.c:1666`：`if ((int)local_c9c < DAT_00504f2c)`——循环最多绘制 `Name` 行；
- `0x4b9380.c:1640`：`pbVar28 = local_c64; iVar8 = FUN_0046d530(local_c64); pbVar28 += iVar8;`——`FUN_0046d530`（`0x46d530.c:16-32`）返回最后一个 `/` 或 `\` 之后的位置，即**取基名（文件名）**。

### 3.3 值→语义表（结论）

| Name 值 | 语义（实证） | 实测出现处 |
|---|---|---|
| `0` | 缩略图下方**不显示**文件名；不分配 12px 文本行、不设置名称字体 | ThumbNail1/2/5（实测 ini）、ThumbNail5（原厂样本） |
| `1` | 在缩略图下方显示**1 行**文件名（12px 高，超长以 `...` 截断） | ThumbNail3/4（实测 ini） |
| `2` | 显示**2 行**文件名（24px + 4px 边距，按字符宽度折行） | ThumbNail4（原厂样本 `C-manga-profile.ini:52`） |

> 注：`0x4b9380.c:1660-1724` 的绘制循环用 `GetTextExtentPoint32A` 逐字符测宽并在 `DAT_00504f2c` 行内折行，超出时输出 `...`（`local_c08 = 0x2e2e2e`），与"行数"解释完全吻合。**【实证】**

### 3.4 对 13 报告的更正

| 报告 | 原标注 | 本轮更正 |
|---|---|---|
| 13 `:309/325/341/357/373` | `string(regex)`「文件名正则」 | **【实证】** `int`，语义为缩略图名称显示行数（0/1/2） |
| 19 `:278` | 疑小整数枚举，【未明】 | **【实证】** 确为小整数，且非"显示模式枚举"而是"行数" |

正则语义仍保留在 `[Find] Name`（16 报告 `:89,107`），二者互不混淆。

### 3.5 仍存疑处

- **【未明】** `Name > 2`（如 3/4）的行为未实测；按代码线性外推应为 3/4 行，但原厂样本仅出现 0/1/2。
- **【推断】** "2 行"用于封面缩略图（`ThumbNail4` 200×200，`Name=2`），系尺寸足够容纳两行文件名；实测 ini 中 `ThumbNail3/4` 为 139×180 配 `Name=1`，亦符合尺寸约束。

---

## 4. 对 Rust 重写的建议（功能语义等价）

```rust
// 子文件夹/书库读入策略：由 ini SubFolder 整数解析
#[derive(Clone, Copy)]
enum Tristate { Ask, Read, Skip }          // 0 / 1 / 2

struct FolderLoadPolicy {
    subfolder: Tristate,                   // bits0-1
    read_arc_in_folder: bool,              // bit2（仅 subfolder=Read 时生效）
    read_arc_in_arc: bool,                 // bit3（仅 subfolder=Read 时生效）
}

fn parse_subfolder(v: i32) -> FolderLoadPolicy {
    let m1 = v & 0x3;
    match m1 {
        0 => FolderLoadPolicy { subfolder: Tristate::Ask,  read_arc_in_folder: false, read_arc_in_arc: false },
        1 => FolderLoadPolicy { subfolder: Tristate::Read,
                                read_arc_in_folder: (v & 0x4) != 0,
                                read_arc_in_arc:    (v & 0x8) != 0 },
        2 => FolderLoadPolicy { subfolder: Tristate::Skip, read_arc_in_folder: false, read_arc_in_arc: false },
        _ => FolderLoadPolicy { subfolder: Tristate::Read,
                                read_arc_in_folder: (v & 0x4) != 0,
                                read_arc_in_arc:    (v & 0x8) != 0 }, // 0b11 走 Read 分支
    }
}
```

- `SubFolder=14` 与 `2` 都解析为 `Skip`，Rust 侧无需区分。
- `.lst` 条目第 9 列用同一 `Tristate` 表示；浏览书库时以条目值覆盖全局策略（对应 `0x4bce80.c:1346-1374`）。
- `[ThumbNailN] Name` 直接解析为 `u8` 行数：`0` 不绘制，`n>0` 在缩略图下方分配 `n*12 + (n>0 ? 4 : 0)` px 文本区，取路径基名按字符宽度折行，超出以 `...` 截断。
- 不追求像素级一致时，可简化为"0=不显示 / 1=单行 / 2=两行"三档，无需复刻 `GetTextExtentPoint32A` 的逐字符折行。

---

## 5. 证据索引

| 结论 | 证据 |
|---|---|
| SubFolder 默认值 0 | `0x498760.c:300` |
| SubFolder 写入 ini | `0x478df0.c:160` |
| 全局→条目结构 `[9]`（偏移 0x24） | `0x4a5390.c:320,363` |
| 整数→十进制串→atoi | `0x429d70.c:163`、`0x424cc0.c:19-22`、`0x49cde0.c:216` |
| 位测试 bit0/bit1/bit2/bit3 | `MangaMeeya.exe` VA `0x408d86-0x408de6` 原始字节 + objdump |
| 三个确认对话框字符串 | VA `0x4e5c08` / `0x4e5c50` / `0x4e5c70` |
| 模式打包回写 `+0x24` | VA `0x9374-0x9395` 原始字节 + objdump |
| 三态 0/1/2 文档语义 | `research/19-日文原厂规格.md:143`、`research/r5-work/B-favorite-list-format.txt` |
| `.lst` 覆盖全局 | `0x4bce80.c:1346-1374` |
| Name 是整数非 regex | `0x498760.c:380`、`0x478df0.c:310`、`original/MangaMeeya.ini:222-274` |
| 正则字符串归属 `[Find]` | `research/16-子系统序列化.md:89,107-108` |
| Name→行数→12px 字体 | `0x4a32d0.c:417-418,538-543,1075,1127` |
| Name 控制绘制循环 | `0x4b9380.c:1636,1640,1666` |
| 基名提取 | `0x46d530.c:16-32` |

**报告结束。**
