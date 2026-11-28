# MangaMeeya Rust 重写 —— 差距分析与路线图

> 基于 `MangaMeeya-逆向研究报告.md` 与 `research/` 三十三份深度研究的实证成果
> 更新：2026-11-28　｜　定位：**技术选型已定，资料齐备，P0 骨架已落地，逆向阶段八轮收官（所列未明项全部闭合）**
> 需求口径：**不追求像素级一致**，功能语义等价 / 视觉可接受即可；鼓励跳出现代方案重选，见 `research/06-Rust方案重评估.md`。

---

## 一、一句话现状

`mangameeya-rs/` 下已落地 **13-crate workspace 的 P0 骨架**（`core`/`config` 有实现，9 测全绿；`Cargo.toml` 与各 `.rs` 齐备）。三个历史阻塞项已全部解除：**（1）技术选型已定**（GUI=iced、统一解码=image 系、归档=unarc-rs/sevenz-rust2、PDF=pdfium-render，见 06 报告）；**（2）像素级 fidelity 不再是验收目标**，IJL/Xpdf/libpng 位级逆向工作量归零；**（3）逆向未明项归零**（八轮 33 份报告，所列未明——手势编码/Xpdf版本/位掩码/列映射等——已全部闭合，见 23–26；第七轮补挖 def 规格/Susie 浏览器/未读函数簇三个未覆盖面，见 27–29；第八轮补挖库版本指纹/def 原文考据/UI 位图/翻页音效，见 30–33，均为知识完整性、对实现无新增强制要求）。现在缺的不是"更多逆向"，而是**把已定方案落成可编译的 P1 功能模块**（codec-image / ui-iced / app）。

---

## 二、已具备的资产（Assets in hand）

| 资产 | 覆盖度 | 位置 |
|---|---|---|
| 原版全部制品 | 2 exe + 7 核心 DLL + 8 Avisynth + 14 Susie 插件 | `original/` |
| IDA 逆向数据库 | 7.4 MB；`python-idb` 实测仅 6 条命名地址、0 注释/结构体，**符号价值≈0，多余价值是函数边界旁证** | `original/MangaMeeya.i64`；`research/01` |
| 主程序函数级伪代码 | 3,198 份，覆盖 3,595 函数 | `MangaMeeya-伪代码-Ghidra.tar.gz` |
| 6 个 DLL 伪代码 | 5,795 份（jpg 953 / arc 865 / png 618 / gif 603 / jp2 1213 / pdf 1543） | `MangaMeeya-伪代码-DLL.tar.gz` |
| 8 个 Avisynth 插件伪代码 | 8/8 全量反编译（MangaMeeya 816 / warpsharp 977 / lanczos3 242 / …） | `research/07` |
| 14 个 Susie 插件 | 14/14 全 analyze+导出表；5 关键插件全量反编译(1011 份伪代码)，3 类 ABI 变体实证 | `research/11` |
| 脚本引擎语义 | 语法/@变量/表达式if/错误降级全攻克；token 3/4/5=整/浮点/布尔(修正07)；EBNF+递归下降方案 | `research/12` |
| ini 全量规格 | 34 段/726 键/595 去重 + 215 项程序默认值；修正 05"480 键"与 08"100ms 翻页" | `research/13` |
| 核心结构体恢复 | 6 类对象；900B=32×std::string(尺寸自洽)、0x108 预读项、0x90 滤镜对象×11、全局表步长学 | `research/14` |
| 子系统序列化 | QuickSave/Find/BookRack 实现定案；自研正则方言需自写求值器 | `research/16` |
| 输入与打印 | 命令行全开关、拖放/OLE/剪贴板、打印 GDI 布局 | `research/17` |
| 滤镜编号映射 | **头号未明已解**：静态定案 1=HALFTONE/2=平均/3=Lanczos3/4=双三次/5=线性/6=7=平均+锐化(修正09错位)；18 动态佐证 | `research/15`(+18) |
| 主程序语义精读 | 自研 8192 桶哈希 INI 解析器、三类缓存、两级命令分派、插件 ABI 加载器 | `research/03` |
| 6 DLL 语义精读 | Susie ABI 全层、GIF 动画、书库内书库、xpdfrc、JP2 marker 白名单 | `research/04` |
| Avisynth 滤镜语义 | 脚本引擎在主程序 EXE、14 转换 BT.601、ResizeProc2 三核、warpsharp 核 | `research/07` |
| 完整规格文档 | 快捷键表(键盘/鼠标/手势/手柄)、20 Script、8 .def 参数、命令 ID 1–175 | `research/08` |
| 【未明】项攻克 | 列表三函数/0x1cB 布局/预读喂页定案；滤镜编号强推断映射 | `research/09` |
| 原厂日文第一手规格 | 8 份 Shift-JIS 文档全量转码精读；原厂3处笔误；脚本变量补4个；`-e 3` 语义闭合 | `research/19` + `research/r5-work/` |
| 分发周边证伪 | advbattoexe=Gentee启动器/iconsext=NirSoft工具/key.txt非注册码，均无独家规格 | `research/20` |
| 双版本功能等价 | 两版 `.text`/`.data` 逐字节相同=纯本地化；xpdfrc `loadScale`[1,400]钳制 | `research/21` |
| 缩略图触发链闭合 | 四轮唯一遗留【未明】已解：命令→status公式 + `Save`位掩码 + 生成落盘全链 | `research/22` |
| PE 资源全提取 | 73 资源项 / 195 命令 ID / 48 对话框 / 14 加速键；intl+JP 双版图标光标位图 manifest | `research/02` + `research/02-rsrc-assets/` |
| 生态与专有格式 | `*.lst` 纯文本 CSV 规格、ini 全量 726 键(`research/13` 修正 480)、Avisynth/Susie 生态定位、幻灯片脚本 | `research/05` + `research/13` |
| 行为基准 + 动态验证 | Wine9+Xvfb 跑通、错误日志 0；标题状态出口/缩放自适应/跨目录跳转实测 | 本文档第六节 + `research/10` |
| 逆向环境 | Node24 + JDK25 + Ghidra12.2 + REA6.9.0 | `REA环境配置.sh` |

---

## 三、差距清单（按当前依赖顺序重排）

### A 层 —— 写第一行 Rust 之前（选型已定，待落地）

| # | 缺口 | 现状 | 下一步 |
|---|---|---|---|
| A1 | **工程骨架** | ✅ **P0 已落地**：13-crate workspace，`core`/`config` 有实现（615 行），9 测全绿 | P1 接 `codec-image`/`ui-iced`/`app` |
| A2 | **技术选型** | ✅ **已定** | 直接采用 `research/06` 决策：iced 0.13 / image 系 / unarc-rs+sevenz-rust2 / pdfium-render / tokio+rayon |
| A3 | **行为基准** | ✅ Wine+Xvfb 已打通 + 动态行为实测（`research/10`）；口径为"功能/视觉人工验收" | 保留作回归参考，不再作为像素 diff 门槛 |

### B 层 —— 功能等价所需（部分已由深挖报告补齐）

| # | 缺口 | 现状 | 下一步 |
|---|---|---|---|
| B1 | 7 个 DLL 函数级伪代码 | ✅ **完成**：6 个 DLL 共 5,795 份 + ABI/库依赖实证 | 按 `research/04` 的"胶水 vs 库内部"清单实现，库算法交 crate |
| B2 | IDA 符号深度利用 | ✅ **探明**：`.i64` 无人工符号，边际增益≈0 | 放弃从 `.i64` 挖命名，转向语义推断（已在 03/04 完成） |
| B3 | 动态行为 | ✅ **已验证**：Wine+xdotool 实测翻页/缩放/跨目录（`research/10`）；未明项静态攻克见 `research/09` | 无需全量动态逆向；仅滤镜编号/插件内部分派留待实现时比对 |
| B4 | 精确文件格式 | ✅ `*.lst`/ini 结构已固化（`research/05`+`08`）；`*.mmt` 无样本放弃 | 按 schema 写解析/序列化（config 已实现并实测） |
| B5 | 菜单/对话框资源 | ✅ **完成**：195 命令 ID + 48 对话框 + 14 加速键 + 完整快捷键表(`research/08`) | ✅ 已落地：`core::CommandId`(34 语义+Raw 透传) + `Keymap`；UI 重写非移植 |

### C 层 —— 超越原版的可选目标

SIMD/GPU 加速、WASM 插件、移动端、多语言、现代安全加固——不阻塞功能等价，属后续增强。

---

## 四、需求变更后的方案收敛（相对旧版的关键修正）

| 旧版判断 | 修正后 |
|---|---|
| "编解码 fidelity 才是真难点，需逐像素比对" | **失效**：无需像素一致，底层算法逆向归零，crate 直接顶上 |
| "A3 行为基准建不起来后面全盲写" | **失效**：基准口径降为功能/视觉验收，Wine 已打通 |
| "6 DLL 需 ABI 逐函数兼容" | **失效**：只需格式/交互语义兼容，不必实现 Win32 ABI |
| "插件 ABI 兼容层是重点" | **调整**：放弃 Avisynth/Susie 二进制兼容，改原生 Rust 滤镜 + WASM 扩展点 |

> 结论：项目从"二进制考古"变成"正常的产品工程"。第一优先是可维护性、性能、内存安全、跨平台，而非"像不像原版"。完整决策表见 `research/06 §8`。

---

## 五、深度研究成果（18 份，全部可复核）

**首批 6 份**（静态深挖）：

| 报告 | 核心结论 |
|---|---|
| `research/01-IDA符号挖掘.md` | `.i64` 是未标注的自动分析库，命名价值≈0；唯一增益是函数边界旁证，99.3% 与 Ghidra 重合 |
| `research/02-rsrc资源提取.md` | 73 资源 / 195 命令 ID / 48 对话框 / 14 加速键全提取；intl 与 JP 仅文本与光标色深不同；资源即规格 |
| `research/03-主程序语义精读.md` | 自研 8192 桶 INI 解析器、三类缓存+预读线程、两级命令分派、插件 ABI 加载器；标出仍"未明"项 |
| `research/04-DLL核心算法语义.md` | Susie ABI 全层字段布局、GIF 动画、书库内书库、xpdfrc、JP2 忽略标记；给出"必写胶水 vs 交 crate"清单 |
| `research/05-生态与格式.md` | `*.lst`=纯文本 CSV、ini 约 480 键、Avisynth 8 滤镜/Susie 14 插件定位、`*.mmt` 无样本放弃 |
| `research/06-Rust方案重评估.md` | iced 0.13 + 现代 crate 方案、12-crate 架构、有界预读+字节预算缓存、P0–P4 路线、放弃像素级比对 |

**第二轮补挖 4 份**（07–10，攻克剩余盲区）：

| 报告 | 核心结论 |
|---|---|
| `research/07-Avisynth插件逆向.md` | 8/8 DLL 首次全量反编译；**脚本引擎实在主程序 EXE**（推翻 05 表述）；14 转换 BT.601；ResizeProc2 三核；warpsharp `[1,4,6,4,1]/16` |
| `research/08-遗漏文档取证.md` | 完整快捷键表(键盘/鼠标/手势/手柄)、20 Script 全文、8 .def 参数表、命令 ID 1–175 全表；纠正 key.txt 误判 |
| `research/09-未明函数深挖.md` | 列表三函数定案(加载/upsert/查找范围)、0x1cB=std::string、预读/状态机喂页定案并修正 03 一处推断；滤镜编号强推断映射 |
| `research/10-动态行为验证.md` | Wine+Xvfb 实测：标题=状态出口、缩放按尺寸自适应(337%~8000%)、跨目录跳转含非图片、Home/End/PageUp 有效 |

**第三轮继续挖掘 4 份**（11–14，补齐最后的实质盲区）：

| 报告 | 核心结论 |
|---|---|
| `research/11-Susie插件逆向.md` | 14/14 全 analyze+导出表、5 关键插件全量反编译；3 类 ABI 变体；axzip/lhasad 解压代码内嵌(与 sevenz-rust2 无关)；ifdds=45 项像素格式表；GetPreview 仅 ifjpeg 实装 |
| `research/12-脚本引擎精读.md` | 语法/@变量/表达式if/错误降级全攻克；**token 3/4/5=整/浮点/布尔(修正07)**、`#`=滤镜禁用、@展开在求值期、if 两分支都求值；附 EBNF+递归下降方案 |
| `research/13-ini全量与Susie取证.md` | 34 段/726 键/595 去重+215 项默认值(**修正 05"480 键"**)；自动翻页默认 1000ms(**修正 08**)；Susie.exe=独立浏览器+.spi 宿主(`00IN/00AM` 校验、注册表 `Takechin\Susie2`) |
| `research/14-结构体恢复.md` | 从 new 尺寸+偏移恢复 6 类对象；900B=32×std::string(尺寸自洽)、0x108 预读项、0x90 滤镜对象×11；无二进制协议需逐字节复刻 |

**第四轮遗留【未明】攻坚 4 份**（15–18，逐条定案头号遗留）：

| 报告 | 核心结论 |
|---|---|
| `research/15-滤镜编号定案.md` | **头号未明静态定案**：菜单ID+DLL跳转表实证 1=HALFTONE/2=平均画素(放大退化双三次)/3=Lanczos3/4=双三次(默认)/5=线性/6=7=平均+锐化；修正 09 表错位一位；最近傍Radio为死代码 |
| `research/16-子系统序列化.md` | QuickSave Format 定案 0=原格式/1=JPG/2=PNG/3=BMP/4=GIF/5=JP2(**推翻 13 猜测**)；Find 两套独立机制+自研正则方言(不能用 `regex` crate)；BookRack 用通用 .lst 序列化；PageUp 跨目录把 .txt 当页载入已解释 |
| `research/17-输入与打印子系统.md` | 命令行 -f/-i/-l/-p/-e/-a 全攻克；拖放 HDROP+OLE 汇合 WM_DROPFILES；剪贴板 CF_DIB/TEXT；打印 GDI+网格布局 11 键 |
| `research/18-动态定案.md` | Wine 固定 337% 放大+锐度/RMSE/视觉三交叉观测；f2≡f4(RMSE=0)印证 15 的"平均画素退化双三次"；0/1/3/6/7 动态推断因 Wine GDI/IPP 差异失真，**以 15 为准**（本文已标注修正） |

**第五轮未触及素材与遗留闭合 4 份**（19–22，全部实证）：

| 报告 | 核心结论 |
|---|---|
| `research/19-日文原厂规格.md` | 8 份 Shift-JIS 第一手文档全量转码精读；rar 版同内容推定升级为实证；原厂3处笔误(正则替换/列顺序/命令111=113)；脚本变量补 `@path/@filter/@DstWidth/@DstHeight`；`-e 3` 用户语义闭合 |
| `research/20-自制工具链与资源.md` | **纠错**：advbattoexe=Gentee 启动器、iconsext=第三方 NirSoft、key.txt 非注册码、JP.exe(81KB)=BAT转EXE 启动器——均为分发周边无独家规格，避免误导 |
| `research/21-双版本与配置取证.md` | **决定性实证**：日文版与国际版 `.text`/`.data` 逐字节相同，日文版=纯本地化(仅 `.rdata` 消息池 + `.rsrc`)，**无功能差异**；xpdfrc `loadScale` 有 [1,400] 钳制(04 未记)；原厂推荐配置 46 独有键/233 同键异值 |
| `research/22-缩略图触发链定案.md` | **四轮唯一遗留【未明】闭合**：命令ID→`FUN_004a5e10(status)`→逆出换算公式(3来源×3布局=9状态)→消息 `0x1410`→线程→`FUN_004519a0` 落盘；`Save` 位掩码逐位定案；与 19 文档侧 3×3 双向独立验证 |

**第六轮残留非阻塞未明清零 4 份**（23–26，全部实证）：

| 报告 | 核心结论 |
|---|---|
| `research/23-手势编码逆案.md` | 闭合 08 悬案：uint32=`[cmd12][段数4][方向16]`，2位/方向、atan2 量化四方向；实测6+默认9全解码，命令ID全合法；程序默认仅6个 |
| `research/24-PDF双未明攻坚.md` | **Xpdf 2.02 定案**（推翻旧"3.0x"）：官方历史源码比指令集42条恰为2.02全集 + checkHeader `1.4001` 指纹 + 安全处理器V1~2/R2~3；`PDFOptionalScale`默认=100=round(1.0f×100) |
| `research/25-ini位掩码攻坚.md` | `SubFolder=14`=三态打包位掩码(bits0-1子文件夹/bit2文件夹内书库/bit3书库内书库,14等价2)；`[ThumbNailN] Name`非regex而是文件名显示行数(0/1/2)，纠正13误标 |
| `research/26-列表与e3攻坚.md` | 列顺序数组是「字段→显示位置」**逆排列**，32列标题表钉死枚举，B文档两示例逐字吻合——**推翻19"笔误"判断**；`-e3`→`DAT_00505c70=3`→`FUN_00429400`case3→`DAT_00506110=0xb`接入22缩略图链 |

**第七轮未覆盖面补挖 3 份**（27–29，全部实证）：

| 报告 | 核心结论 |
|---|---|
| `research/27-def滤镜API全量规格.md` | 8 份 def 全量转码精读，5 控件+属性 schema、32 段 257 控件；**推翻 07"`param_21`=模式"**（实为像素格式码 8/12/16/24/32bpp，param_22 才是模式）；`@DstWidth`=参数名按名引用(纠19)；灰度权重 0.299/0.587/0.114 实证；08"深度14"实为13 |
| `research/28-Susie浏览器深挖.md` | MFC71U/VS2003 看图器 0.50.0.9=alpha9(纠 alpha6)；7 个 ABI(不用 GetPreview/GetFileInfo)；独有 `.sue2`=静态 SQLite+JPEG BLOB(纠13文件名)；逐功能盘点后仍判 Rust 可忽略(P3) |
| `research/29-未读函数簇扫描.md` | 3198 函数覆盖度扫描，挖出**注册表簇 7/7**(IE右键+文件关联+`CONST EXE_PATH`回填)与**XML书目簇 5/5**(`<?xml Shift_JIS?>`→ZIP注释)两个全新规格簇；3 处实现补充(平滑滚动/剪贴板滤镜串/重命名字符集) |

**第八轮知识完整性补挖 4 份**（30–33，全部实证；对 Rust 实现无新增强制要求）：

| 报告 | 核心结论 |
|---|---|
| `research/30-库内部算法与版本指纹.md` | **IJL 2.0.15 build47 + IPP 4.1**；**更正 04**：png.dll 的 libpng 实为 1.2.6（调用方 1.2.5 是编译时声明）、zlib 1.1.4（1.2.1 是 arc.dll 的）；arc 的 bzip2 1.0.3；jp2=自研 JPEG2K + IPP（非开源库）；DWT/EBCOT/LZW 入口定位；全文标注库内部无需复刻 |
| `research/31-def说明原文交叉验证.md` | 转码《定義ファイル説明》字节级核实；原文行 50 实证 27 的 `@参数名` 按名引用；订正 3 处（行数 32→53 溯源 08 误记/表格行号偏移/`Hide` 默认值来自反编译）；两版文档互补 |
| `research/32-UI位图与PSD解析.md` | **逐格实证推翻 20 的"1 格偏移"**：F1=格44/F20=格63 严格对齐命令 ID；PSD 零图层与 BMP 100% 全等；纹理 4 色样图 EXE 无引用；`page.wav`=22050Hz/16bit/mono/0.37s 真实音效 |
| `research/33-翻页效果子系统.md` | **纠正 13 的 bool 误标**：`PageEffect` 是位掩码，bit0 控 `page.wav`(`PlaySoundA` SND_ASYNC)、bit1 控翻页动画、值≥8 才进特效块；全程序仅 `FUN_0049bcc0` 引用 wav |

索引见 `research/README.md`；提取的二进制资产见 `research/02-rsrc-assets/{intl,jp}/`；转码后的日文原厂文档见 `research/r5-work/`（8 份 UTF-8）；转码后的 def 滤镜定义见 `research/r7-work/`（8 份 UTF-8）；转码后的 def 格式说明见 `research/r8-work/`。

**八轮交叉验证修正的 24 处前提**：① 脚本引擎在主程序 EXE 不在 DLL(07)；② 方向键"无效"是 xdotool 局限(08↔10)；③ token 类型与 `#`/`0x417520` 语义(12↔07)；④ ini 726 键与翻页 1000ms(13↔05/08)；⑤ Susie.exe 是独立浏览器非加载器(13)；⑥ SPI ABI 三类变体(11)；⑦ QuickSave Format 映射(16↔13)；⑧ 缩放滤镜编号(15 静态定案↔03/09/10，修正 09 表错位一位；18 动态佐证但部分推断失真)；⑨ rar 文档同内容从推定升级为实证(19↔08)；⑩ 原厂文档笔误(正则替换/命令111=113) + 脚本变量漏 4 个(19↔08/12/16)；⑪ self-made 目录均为分发周边非自制/非注册码(20)；⑫ 日文版与国际版代码逐字节相同=纯本地化 + xpdfrc `loadScale` 钳制(21↔02/04)；⑬ 缩略图精确触发链闭合，命令→status 公式 3×3 结构与 Save 位掩码双向实证(22↔19/09)；⑭ Gesture_N 整数编码解开，推翻"9个默认"为6个(23↔08)；⑮ **Xpdf 版本由"3.0x推测"改写为实证 2.02** + `PDFOptionalScale` 默认100(24↔04/21/13)；⑯ `[ThumbNailN] Name` 非 regex 而是显示行数、`SubFolder` 位掩码定案(25↔13)；⑰ **列顺序"文档笔误"判断被推翻——实为逆排列，B 文档无误**(26↔19)；⑱ **07"`param_21`=缩放模式"命题作废**——实为像素格式码低字节、`param_22` 才是模式(27↔07/15)；19"`@DstWidth/@DstHeight` 新变量"降级为参数名按名引用、08"深度14"实为13(27↔19/08)；⑲ Susie 版本 alpha6→实证 alpha9、`_thumbnail.sue`→`_thumbnl.sue2`(28↔13)；⑳ 注册表簇与 XML 书目簇两个全新规格簇从代码视角补挖(29↔08/19 的资产/说明书视角)；`FUN_004519a0` 复核为通用解码器加载方法并补正 22；㉑ **04 的 libpng/zlib 版本更正**——libpng 1.2.5 是调用方声明、库内实为 1.2.6，zlib 1.2.1 属 arc.dll、png.dll 实为 1.1.4，补 IJL 2.0.15+IPP 4.1(30↔04)；㉒ def 原文考据订正 27 的行数 32→53 等 3 处(31↔27/08)；㉓ **20 的按钮"1 格偏移"说被逐格实证推翻**(32↔20)；㉔ **13 的 `PageEffect` bool 误标纠正为位掩码**(33↔13)。**所列未明项：全部闭合**；仅 `FUN_004519a0` 内部生成算法按需求交现代 crate，主动不逆。

---

## 六、行为基准（A3）—— Wine+Xvfb 已打通 ✅

- 用 **Wine 9.0（win32 prefix）+ Xvfb** 成功运行原版 `MangaMeeya.exe`：部署 `original/` 主 DLL + `AvisynthPlugin/`(8) + `SusiePlugin/`(14) + 测试图后，稳定运行、错误日志 0 行，图片完整清晰渲染。
- 曾出现 `MangaMeeya.dll failed to load`，原因是漏复制 Avisynth 插件目录——补全后消失，印证插件强依赖。
- 启动命令：
  ```bash
  export WINEARCH=win32 WINEPREFIX=/tmp/wine_mm DISPLAY=:99
  Xvfb :99 -screen 0 1024x768x24 &    # 若未运行
  cd /tmp/wine_mm/drive_c/MangaMeeya
  wine MangaMeeya.exe "C:\\MangaMeeya\\test\\hondana01.jpg"
  ```
- 注意：`pkill -f "MangaMeeya.exe"` 会匹配 shell 自身导致自杀，清理用 `pkill -x MangaMeeya.exe`。

---

## 七、建议的最小启动顺序（更新）

```
1. ✅ 行为基准可行性    Wine+Xvfb 跑通 + 动态验证         ← 已完成(10)
2. ✅ 补齐最大黑盒      6 DLL + 8 插件全反编译 + 语义精读   ← 已完成(04/07)
3. ✅ 定选型            06 报告给出完整决策矩阵            ← 已完成
4. ✅ 建骨架            P0: 13-crate + core/config + 9测    ← 已完成(mangameeya-rs/)
5. ✅ 补规格            完整键表/命令ID/未明函数攻克        ← 已完成(08/09)
6. ✅ 第三轮补挖        Susie插件/脚本引擎/ini全量/结构体    ← 已完成(11-14)
7. ✅ 第四轮攻坚        头号未明滤镜编号静态定案 + 子系统/输入打印 ← 已完成(15-18)
8. ✅ 第五轮收官        未触及素材(日文原厂文档/工具链/双版本) + 遗留缩略图触发闭合 ← 已完成(19-22)
9. ✅ 第六轮收官        残留非阻塞未明(手势编码/Xpdf版本/位掩码/列映射)全部闭合 ← 已完成(23-26)
10. ✅ 第七轮补挖        未覆盖面(def规格/Susie浏览器/未读函数簇) + 2全新规格簇 ← 已完成(27-29)
11. ✅ 第八轮补挖        知识完整性(库版本指纹/def原文/UI位图/翻页音效) ← 已完成(30-33)，无新增强制要求
12. ⬜ P1 逐模块 TDD     codec-image/ui-iced/app，功能/视觉验收（非像素比对）← 当前下一步
```

---

*本文档与逆向报告、`research/` 三十三份报告、主程序及 DLL 伪代码包配套，纳入 Git 版本管理，方便跨会话继续。*
