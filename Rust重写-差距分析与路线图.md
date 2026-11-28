# MangaMeeya Rust 重写 —— 差距分析与路线图

> 基于 `MangaMeeya-逆向研究报告.md` 与 `research/` 六份深度研究的实证成果
> 更新：2026-11-28　｜　定位：**技术选型已定，资料齐备，进入 P0 实现前的收敛节点**
> 需求口径：**不追求像素级一致**，功能语义等价 / 视觉可接受即可；鼓励跳出现代方案重选，见 `research/06-Rust方案重评估.md`。

---

## 一、一句话现状

仓库里仍没有 `Cargo.toml`、没有任何 `.rs` 源文件——这是零代码立项阶段。但与上一版差距分析相比，两个最关键的阻塞项已经解除：**（1）技术选型已定**（GUI=iced、统一解码=image 系、归档=unarc-rs/sevenz-rust2、PDF=pdfium-render，见 06 报告）；**（2）像素级 fidelity 不再是验收目标**，因此 IJL/Xpdf/libpng 位级逆向工作量归零。现在缺的不是"更多逆向"，而是**把已定方案落成可编译的 P0 骨架**。

---

## 二、已具备的资产（Assets in hand）

| 资产 | 覆盖度 | 位置 |
|---|---|---|
| 原版全部制品 | 2 exe + 7 核心 DLL + 8 Avisynth + 14 Susie 插件 | `original/` |
| IDA 逆向数据库 | 7.4 MB；`python-idb` 实测仅 6 条命名地址、0 注释/结构体，**符号价值≈0，多余价值是函数边界旁证** | `original/MangaMeeya.i64`；`research/01` |
| 主程序函数级伪代码 | 3,198 份，覆盖 3,595 函数 | `MangaMeeya-伪代码-Ghidra.tar.gz` |
| 6 个 DLL 伪代码 | 5,795 份（jpg 953 / arc 865 / png 618 / gif 603 / jp2 1213 / pdf 1543） | `MangaMeeya-伪代码-DLL.tar.gz` |
| 主程序语义精读 | 自研 8192 桶哈希 INI 解析器、三类缓存、两级命令分派、插件 ABI 加载器 | `research/03` |
| 6 DLL 语义精读 | Susie ABI 全层、GIF 动画、书库内书库、xpdfrc、JP2 marker 白名单 | `research/04` |
| PE 资源全提取 | 73 资源项 / 195 命令 ID / 48 对话框 / 14 加速键；intl+JP 双版图标光标位图 manifest | `research/02` + `research/02-rsrc-assets/` |
| 生态与专有格式 | `*.lst` 纯文本 CSV 规格、ini 约 480 键结构、Avisynth/Susie 生态定位、幻灯片脚本 | `research/05` |
| 行为基准 | Wine9+Xvfb 跑通原版、错误日志 0、图片正常渲染（**语义参考，非像素门槛**） | 本文档第六节 |
| 逆向环境 | Node24 + JDK25 + Ghidra12.2 + REA6.9.0 | `REA环境配置.sh` |

---

## 三、差距清单（按当前依赖顺序重排）

### A 层 —— 写第一行 Rust 之前（选型已定，待落地）

| # | 缺口 | 现状 | 下一步 |
|---|---|---|---|
| A1 | **工程骨架** | 无 Cargo workspace、无 crate 划分 | 按 `research/06 §4.1` 建 12-crate workspace，先落 `core`/`config` |
| A2 | **技术选型** | ✅ **已定**（原为缺口） | 直接采用 `research/06` 决策：iced 0.13 / image 系 / unarc-rs+sevenz-rust2 / pdfium-render / tokio+rayon |
| A3 | **行为基准** | ✅ Wine+Xvfb 已打通；口径改为"功能/视觉人工验收"，Wine 截图仅参考 | 保留作回归参考，不再作为像素 diff 门槛 |

### B 层 —— 功能等价所需（部分已由深挖报告补齐）

| # | 缺口 | 现状 | 下一步 |
|---|---|---|---|
| B1 | 7 个 DLL 函数级伪代码 | ✅ **完成**：6 个 DLL 共 5,795 份 + ABI/库依赖实证 | 按 `research/04` 的"胶水 vs 库内部"清单实现，库算法交 crate |
| B2 | IDA 符号深度利用 | ✅ **探明**：`.i64` 无人工符号，边际增益≈0 | 放弃从 `.i64` 挖命名，转向语义推断（已在 03/04 完成） |
| B3 | 动态行为 | 静态研究为主；Wine 可跑但未系统记录消息序列 | 仅对语义存疑点用 Wine+x64dbg 定点验证，不再全量动态逆向 |
| B4 | 精确文件格式 | ✅ `*.lst`/ini 结构已固化（`research/05`）；`*.mmt` 无样本放弃 | 按 `research/05` schema 写解析/序列化 |
| B5 | 菜单/对话框资源 | ✅ **完成**：`research/02` 提取 195 命令 ID + 48 对话框 + 14 加速键 + 双版资产 | 命令 ID → `enum Command: u16` 数据化，UI 重写非移植 |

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

## 五、本轮深度研究成果（6 份，全部可复核）

| 报告 | 核心结论 |
|---|---|
| `research/01-IDA符号挖掘.md` | `.i64` 是未标注的自动分析库，命名价值≈0；唯一增益是函数边界旁证，99.3% 与 Ghidra 重合 |
| `research/02-rsrc资源提取.md` | 73 资源 / 195 命令 ID / 48 对话框 / 14 加速键全提取；intl 与 JP 仅文本与光标色深不同；资源即规格 |
| `research/03-主程序语义精读.md` | 自研 8192 桶 INI 解析器、三类缓存+预读线程、两级命令分派、插件 ABI 加载器；标出仍"未明"项 |
| `research/04-DLL核心算法语义.md` | Susie ABI 全层字段布局、GIF 动画、书库内书库、xpdfrc、JP2 忽略标记；给出"必写胶水 vs 交 crate"清单 |
| `research/05-生态与格式.md` | `*.lst`=纯文本 CSV、ini 约 480 键、Avisynth 8 滤镜/Susie 14 插件定位、`*.mmt` 无样本放弃 |
| `research/06-Rust方案重评估.md` | iced 0.13 + 现代 crate 方案、12-crate 架构、有界预读+字节预算缓存、P0–P4 路线、放弃像素级比对 |

索引见 `research/README.md`；提取的二进制资产见 `research/02-rsrc-assets/{intl,jp}/`。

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
1. ✅ 行为基准可行性    Wine+Xvfb 跑通               ← 已完成
2. ✅ 补齐最大黑盒      6 DLL 伪代码 + 语义精读        ← 已完成
3. ✅ 定选型            06 报告给出完整决策矩阵        ← 已完成
4. ⬜ 建骨架            Cargo workspace + core/config  ← 当前下一步
5. ⬜ 逐模块 TDD        按 research/04 胶水清单实现，功能/视觉验收（非像素比对）
```

---

*本文档与逆向报告、`research/` 六份报告、主程序及 DLL 伪代码包配套，纳入 Git 版本管理，方便跨会话继续。*
