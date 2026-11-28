# MangaMeeya Rust 重写方案重评估（语义等价版）

> 任务背景：需求变更为**不追求像素级一致性**，只需功能语义等价 / 视觉可接受；鼓励跳出原版架构采用现代方案。
> 评估日期：2026-11-19　｜　crate 版本与维护状态经 WebSearch 核实（2025–2026）
> 前置材料：`MangaMeeya-逆向研究报告.md`、`Rust重写-差距分析与路线图.md`

---

## 0. 一句话结论（先看这里）

放弃"复刻 IJL / Xpdf / libpng 位级行为 + 像素比对"的路线，**采用现代 crate 实现功能等价**；GUI 选 **iced 0.13（原生 wgpu）**，统一解码走 **`image` 0.25 + zune-jpeg / image-webp**，缩放走 **`fast_image_resize` 6.0（SIMD）**，归档走 **`unarc-rs` / `sevenz-rust2`**，PDF 走 **`pdfium-render`**；用 **tokio + rayon 有界预读管线** + **按字节预算的分级 LRU 缓存**替代原版"全图像驻留 RAM"，并用**原生 Rust 滤镜 + WASM 插件**替代 Avisynth/Susie 二进制兼容。UI 层置于 `ViewportRenderer` trait 之后，必要时可低成本换 egui 做快速 MVP。

---

## 1. 需求变更带来的三个决定性后果

| 原约束（像素级复刻） | 新约束（语义等价） | 对方案的直接影响 |
|---|---|---|
| 必须逆向 IJL/Xpdf/zlib 的精确参数，做位级比对 | 只要"图看得清、操作对得上" | 底层算法逆向工作量 **归零**；差距分析里的 B1 风险彻底消失 |
| 行为基准（Wine+Xvfb 抓图）用于逐像素 diff | 基准降级为"功能/视觉人工验收" | Wine 对照组保留作回归参考，但**不再是阻塞路径** |
| 6 个 DLL 需 ABI 逐函数兼容 | 只需格式/交互语义兼容 | 不必实现 `GetPicture/GetPictureInfo/…` 这套 Win32 ABI，可直接用现代 Rust API |

**核心判断**：项目从"二进制考古"变成"正常的产品工程"。因此本报告全部结论以**可维护性、性能、内存安全、跨平台**为第一优先，而非"像不像原版"。

---

## 2. GUI 框架选型矩阵

### 2.1 候选对比（2025–2026 现状）

| 框架 | 版本/架构 | 渲染 | 性能 | 许可证 | 移动端 | 漫画浏览器适配度 | 维护状态 |
|---|---|---|---|---|---|---|---|
| **iced** | 0.13，Elm/响应式 | 原生 wgpu | 极高（GPU 原生） | MIT/Apache | 持续完善中（0.13+ 可用，需跟踪） | ★★★★★ 自绘画布 + 图层覆盖最自然 | 极活跃，社区增长快 |
| egui / eframe | 0.31–0.32，即时模式 | wgpu/OpenGL | 极高（启动 <100ms） | MIT/Apache | 可用但触摸较弱 | ★★★★☆ 现成 image viewer widget，出 MVP 最快 | 极活跃，但核心维护者集中 |
| slint | 1.x，声明式 DSL | 自研 GPU | 极高 | **GPLv3 / 商用收费** | 强（嵌入式基因） | ★★★☆☆ 声明式 UI 表达画布交互较绕 | 活跃（Qt 公司支持） |
| Tauri 2 | 2.x，WebView | 系统 WebView | 高 | MIT/Apache | 强 | ★★☆☆☆ 高分辨率缩放/平移走 WebView，难做到丝滑 | 极活跃 |
| Dioxus | 0.6+，RSX(类 React) | WebView/wgpu | 高 | MIT/Apache | 强 | ★★★☆☆ 需前端思维；三端统一强 | 极活跃 |
| GPUI (Zed) | — | GPU(Vello/wgpu) | 极高 | MIT/Apache | 弱 | ★★★☆☆ 外部 API 尚不稳定 | 活跃但对外未稳定 |
| fltk-rs | 1.x，传统控件 | C++ FLTK | 高 | MIT | 弱 | ★☆☆☆☆ 控件老旧，无现代画布 | 中 |

### 2.2 推荐结论

**主选 iced 0.13**。理由：

1. **渲染路径最合适**：漫画浏览器的主体是一张需要高频缩放/平移的大图 + 少量覆盖控件（工具栏、缩略图条、放大镜）。iced 的 wgpu 原生画布让我们直接把解码结果上传为 GPU 纹理，缩放/平移走顶点变换，**CPU 零拷贝、帧率稳**；这是 WebView 方案难以稳定做到的。
2. **架构可维护**：原版 3872 行 Win32 巨型消息过程是维护灾难；iced 的 Elm 式 `update/view` 强制把状态与渲染分离，正是对症下药。
3. **许可证干净 + 长期活跃**：MIT/Apache，无 GPL 污染或商用授权顾虑；社区与赞助健康。
4. **跨平台 + 移动潜力**：一套代码覆盖 Win/Linux/macOS；移动端支持在 0.13+ 持续完善，符合作者规划。

**快速路径备选**：若首要目标是"两周内出可点原型"，用 **egui** 先做（现成 `egui` 图像查看 widget 可直接缩放/平移）。这不是默认选择——通过把 UI 约束在 `ViewportRenderer` trait 之后，egui→iced 的迁移只影响 UI crate，领域逻辑零改动。

**明确不推荐**：Tauri/Dioxus（渲染路径不契合高频图像交互）、slint（GPL/商用授权与本项目开源教育定位冲突）、fltk-rs（无现代画布能力）。

---

## 3. crate 选型表

### 3.1 图像编解码

| 用途 | 推荐 crate（版本/成熟度） | 备选 | 许可证 | 选择理由 |
|---|---|---|---|---|
| 统一门面 | **`image` 0.25.10**（2026-03，成熟活跃） | — | MIT/Apache | 统一 `DynamicImage`/格式探测；内部已接入 zune-jpeg、image-webp、png、gif |
| JPEG | **`zune-jpeg` 0.5.16**（2026-09，纯 Rust，主力维护） | `jpeg-decoder` 0.3.2（**维护模式**，仅无损场景）、`turbojpeg`（C，极致速度） | MIT/Apache/Zlib | 纯 Rust、无 C 依赖、SIMD 可开；替代 IJL 的首选 |
| PNG | **`png` 0.18**（经 `image` 引入，成熟） | — | MIT/Apache | 替代 libpng 1.1.4 |
| GIF | **`gif` 0.14**（成熟） | — | MIT/Apache | 支持多帧/透明度，替代自实现 GIF |
| WebP | **`image-webp` 0.2.4**（2025-08，纯 Rust，解码 70–100% libwebp） | `libwebp-sys`（C，需编码时） | MIT/Apache | 纯 Rust、全特性（含动画/alpha），无 unsafe |
| BMP/TIFF/ICO 等 | `image` 内置 | — | MIT/Apache | 覆盖原版 `*.bmp` 等长尾格式 |
| JPEG 2000 | **`openjpeg-sys` 1.0.12**（2025-04，绑定 OpenJPEG 2.5.3，**被动维护**）+ 高层封装 `jpeg2k`/`jp2k` | 纯 Rust `iszak/jpeg2000`（2026，解码仍在开发中，**未生产就绪**）、`openjp2`（C2Rust 实验） | BSD-2（C 库）+ MIT/Apache（绑定） | 唯一稳定的 JP2 解码路径；纯 Rust 方案尚不可用，见风险 R1 |

> 说明：`jpeg-decoder` 已进入维护模式，除 JPEG 无损模式外不再投入；新代码统一用 `zune-jpeg`。

### 3.2 归档（ZIP/CBZ、RAR/CBR、7Z、LZH/CBL、嵌套书库）

| 用途 | 推荐 crate（版本/成熟度） | 备选 | 许可证 | 选择理由 |
|---|---|---|---|---|
| 一站式统一读取 | **`unarc-rs` 0.7.2**（2026-10，活跃） | 单格式分拆 | 见仓库（MIT 系，需最终复核） | 一个 crate 覆盖 ZIP/RAR4&5/LZH/LHA/7z/TAR/ARJ/ARC 等，正好对齐原版 `arc.dll` 的格式清单（含复古格式），大幅降低集成成本 |
| ZIP/CBZ（主力） | **`zip` 8.6**（成熟活跃） | — | MIT/Apache | 漫画最常见格式，独立依赖比大包更轻 |
| 7z | **`sevenz-rust2` 0.24**（2026，纯 Rust，**活跃维护**） | 原 `sevenz-rust` 已被作者弃坑（2025） | Apache-2.0 | 纯 Rust 全算法（LZMA/LZMA2/BZip2/PPMd），无 C 编译器依赖 |
| RAR/CBR | `unarc-rs`（内含 `unrar` 0.5.8 绑定） | `unrar` 直用 | 见 R2（许可证需核实） | 作为可选特性；注意 unrar 上游授权限制 |
| LZH/CBL、bzip2/deflate | `unarc-rs` + `flate2` 1.1 + `bzip2` 0.6 | `lzma-rust2` 0.25 | MIT/Apache | 对齐原版 zlib 1.2.1 + bzip2 组合 |

> **嵌套"书库内书库"**：原版靠临时解压实现。Rust 版改为**虚拟文件系统（VFS）层**——把每个归档映射为 `ArchiveHandle: trait`，目录项是 `ArchiveEntry`，递归打开时压栈，全程流式读取、不落盘全解压（见 §4.3）。

### 3.3 PDF

| 用途 | 推荐 crate（版本/成熟度） | 备选 | 许可证 | 选择理由 |
|---|---|---|---|---|
| 首选渲染引擎 | **`pdfium-render` 0.8.37**（2026-01，活跃，84+ 版本） | — | MIT/Apache | 封装 Chrome 同源 PDFium，渲染质量高、thread_safe/WASM 支持、运行时绑定便于打包；替代 Xpdf |
| 更简 API 备选 | `pdfium` (pdfium-rs) 0.10.4（2026-05） | — | **GPL-3.0** | API 更现代（无生命周期），但 GPL 与开源教育定位冲突，仅作评估 |
| 纯 Rust 新兴方案 | `pdfrum` 0.5 / `hayro` | — | MIT/Apache | 纯 Rust 渲染（vello/tinyskia/agg），对 PDFium 中位 SSIM 0.99999；**尚新，作中期观察**，契合"内存安全"长期目标 |
| 不推荐 | `mupdf-sys`（AGPL-3，许可污染）、`lopdf`/`pdf-extract`（**仅文本，无渲染**） | — | — | 前者授权不兼容，后者无法渲染扫描版漫画 |

> 决策：MVP/完整版用 `pdfium-render`（需随包分发 libpdfium ≈30 MB，或静态链接）；把 PDF 渲染藏在 `trait PageDecoder` 后，待 `pdfrum` 成熟可无缝替换成纯 Rust。

### 3.4 图像处理 / 缩放 / 滤镜

| 用途 | 推荐 crate（版本/成熟度） | 备选 | 许可证 | 选择理由 |
|---|---|---|---|---|
| 缩放（**关键**） | **`fast_image_resize` 6.0**（2026，活跃，纯 Rust） | `image::imageops::resize`（无 SIMD，慢 10–20×） | MIT | SSE4.1/AVX2/NEON/WASM SIMD，Lanczos3/CatmullRom/Bicubic/Box/Nearest 全覆盖，rayon 多线程；正是原版 Lanczos3/双三次滤镜的现代对应 |
| 裁剪/旋转/色彩/锐化 | `image` 0.25 的 `imageops`（crop/rotate/huerotate/unsharpen）+ `fast_image_resize` 的 `PixelComponentMapper`（sRGB↔线性） | GPU shader（wgpu，后期） | MIT/Apache | 原生 Rust 算子直接替代 Avisynth 的 AdjustColor/warpsharp/waveletReducer 等 |
| 滤镜配置 | `serde` + 自定义 `FilterProfile` 结构 | — | MIT/Apache | 用 TOML/JSON 描述滤镜链，替代 20 组 Avisynth Profile + Shift-JIS `.def` |
| 可选 GPU 加速 | wgpu compute shader | — | MIT/Apache | 后期对大图批量滤镜用 GPU，非 MVP 范围 |

**性能实证**（fast_image_resize vs `image`，4928×3279→852×567，Lanczos3）：AVX2 下 **13.25ms vs 186ms（约 14×）**；且原生支持 ARM NEON。这意味着原版"Lanczos3 缩放慢"的痛点在 Rust 版直接消失。

### 3.5 支撑 crate

| 用途 | 推荐 | 备注 |
|---|---|---|
| 异步运行时 | `tokio` 1.x | 文件/归档 I/O、`spawn_blocking` |
| CPU 并行 | `rayon` 1.x | 解码/缩放 work-stealing |
| 有界通道/取消 | `async_channel` + `tokio-util::CancellationToken` | 预读队列背压与跳页取消 |
| 配置解析 | `serde` 1 + `ini`（或 `config` crate） | 解析 `MangaMeeya.ini`，做键映射/迁移，不要求逐键语义 |
| 列表持久化 | `serde_json`；大书架可选 `rusqlite` | 播放列表/书签/历史用 JSON（对应原版文本 lst） |
| 国际化 | `fluent` / `rust-i18n` | 替代原版多语言资源 |
| 插件扩展（长期） | `wasmtime`（WASM 沙箱）；原生稳定 ABI 用 `abi_stable` | 替代 Susie/Avisynth 二进制插件，见 §5 |
| 错误处理 | `thiserror` + `anyhow` | 统一 `Result` |

---

## 4. 架构设计

### 4.1 Cargo workspace crate 划分

```
mangameeya-rs/
├── Cargo.toml                 # workspace 根
├── crates/
│   ├── core/                 # 领域模型与 trait：Page, ImageSource, PageDecoder,
│   │                         #   ArchiveReader, ImageFilter, FilterProfile, ViewportState
│   ├── codec-image/          # 统一解码门面（image + zune-jpeg + image-webp + png + gif）
│   ├── codec-jp2/            # JPEG2000（openjpeg-sys + jpeg2k 封装，feature 隔离）
│   ├── codec-pdf/            # PDF（pdfium-render，藏于 PageDecoder trait 后）
│   ├── archive/              # zip / sevenz-rust2 / unarc-rs + VFS 嵌套归档
│   ├── image-fx/             # fast_image_resize + crop/rotate/color/unsharpen 滤镜链
│   ├── cache/                # 分级 LRU 缓存 + 字节预算 + 磁盘溢出
│   ├── prefetch/             # tokio+rayon 预读调度器（优先级 + 取消 + 背压）
│   ├── config/               # ini 解析、键映射、配置槽、FilterProfile 序列化
│   ├── library/              # 播放列表/书签/历史/书架/缩略图索引
│   ├── ui-iced/              # iced 视图：ViewportRenderer trait 实现、画布、缩略图条、放大镜
│   ├── platform/             # 单实例、shell 右键集成、文件路径
│   └── app/                  # 二进制入口，装配所有 crate
```

**依赖方向**（严格单向，避免环）：`app → {ui-*, prefetch, library, config} → core ← {codec-*, archive, image-fx, cache}`。所有编解码/归档 crate 只依赖 `core` 的 trait，不互相依赖。

### 4.2 核心模块职责

| 模块 | 职责 | 对应原版 |
|---|---|---|
| `core` | 定义统一抽象：`PageDecoder`（按 magic/扩展名分派）、`ArchiveReader`（打开/列举/流式读取条目）、`ImageFilter`（滤镜链节点） | 6 个 DLL 的统一 ABI（但用 Rust trait 重做） |
| `codec-*` | 把字节流解成 `DecodedImage { Rgba8, width, height, metadata }` | jpg/png/gif/jp2/pdf.dll |
| `archive` | VFS：把文件/归档条目统一成 `ImageSource`，支持递归嵌套 | arc.dll + "书库内书库" |
| `image-fx` | 应用裁剪/旋转/色彩/锐化/缩放，输出可直接上传 GPU 的像素 | Avisynth 8 插件 + 缩放滤镜 |
| `cache` | 见 §4.4 | 展开缓存+文件缓存+GC |
| `prefetch` | 见 §4.3 | 多线程预读 |
| `ui-iced` | 画布渲染（缩放/平移/双页/翻页）、覆盖控件、输入事件 | 3872 行 Win32 消息过程（重写非移植） |
| `config` / `library` | 配置、列表、书签、历史、书架 | ini + 各类 lst |

### 4.3 数据流与并发模型

**数据流（文件 → 显示）**：

```
路径/归档条目
   │  VFS 解析（archive，递归嵌套，流式）
   ▼
ImageSource { reader: Box<dyn Read+Seek>, mime }
   │  PageDecoder 按 magic 分派
   ▼
DecodedImage (Rgba8) ──► image-fx（裁剪/旋转/色彩/锐化 → SIMD 缩放）
   │
   ▼
Cache 写入（字节预算）──► GPU 纹理上传（渲染线程）──► iced 画布
                                                    （缩放/平移/双页/放大镜）
```

**并发模型（替代原版"预读线程"）**：

| 关注点 | 方案 |
|---|---|
| I/O 并发 | `tokio` 异步运行时；归档/文件读取放 `spawn_blocking` 或 `tokio::fs` |
| CPU 并行 | `rayon` 线程池做解码与 `fast_image_resize`；`num_threads` 可配 |
| 预读调度 | 独立 `prefetch` actor：有界 `async_channel`（容量 ≈ 展开缓存页数）+ 优先级队列（当前页 > 下一页 > 上一页 > 缩略图） |
| 跳页/翻向 | `CancellationToken` 取消在途任务，避免过期结果回填；翻页方向由读侧动态调整优先级 |
| 背压 | 缓存满时暂停入队，消费端（渲染）落后时丢弃最低优先级缩略图 |
| 纹理上传 | 只在渲染线程执行；工作线程产出的 `DecodedImage` 经通道交给渲染线程，避免 GPU 资源跨线程 |

> 这种 actor + 有界队列模型把原版"无界 RAM 堆积"从根上改为**有界、可取消、可观测**的管线。

### 4.4 缓存策略（改进原版全 RAM 模型）

原版：`展开缓存(24bit/pixel) + 文件缓存 + GC 上限 300MB`，本质是"全图像载入 RAM"，大 ZIP 必崩。Rust 版改为**三级、按字节、可溢出**：

| 层级 | 内容 | 策略 | 默认预算 | 与原版差异 |
|---|---|---|---|---|
| L0 解码页缓存 | Rgba8 解码结果 + 滤镜/缩放结果 | 优先按**字节数** LRU（非固定张数），当前页与 ±1 页锁定 | 256–512 MB（可配） | 按真实内存计量，超限**淘汰/磁盘溢出**而非崩 |
| L1 源文件缓存 | 归档条目解压出的压缩字节 | `mmap` + LRU；大归档**流式读取不整体载入** | 64–128 MB | 不把整包读进 RAM |
| L2 缩略图缓存 | 小尺寸预览图 | 持久化到磁盘缓存目录，带容量上限 | 256 MB（磁盘） | 原版无持久缩略图缓存 |
| 溢出 | L0 淘汰的页 | 编码为 WebP/PNG 暂存磁盘，命中再解码（用 `image-webp`） | 可配 | 原版无此机制，直接 OOM |

**关键改进**：内存预算是**全局 token 桶**，所有层共享上限；GC 由**内存压力**触发而非固定张数；归档条目按需流式解压。**验收目标：打开 500 页 CBZ 反复跳首页/末页，常驻内存稳定在预算内，无 OOM。**

---

## 5. 范围裁剪建议（语义等价口径）

| 功能 | 结论 | 说明 |
|---|---|---|
| 翻页/跳页/首页/末页、单/双页、左右开合 | **必做（P0）** | 浏览器核心语义，iced 状态机直接实现 |
| 缩放（适应窗口/原寸/倍率/滚轮定点）、全屏、滚动/拖拽 | **必做（P0）** | `fast_image_resize` + GPU 画布变换 |
| JPEG/PNG/GIF/WebP/BMP 解码、缩略图 | **必做（P0）** | 覆盖绝大多数漫画 |
| ZIP/CBZ 归档 + 缓存预读 + 内存安全 | **必做（P0）** | 直击原版最大痛点（大 ZIP 崩溃） |
| PDF 阅读 | 可选（P1） | `pdfium-render`，随包分发 libpdfium |
| JPEG2000（jp2/j2k） | 可选（P1） | openjpeg-sys，feature 隔离 + 风险缓解 |
| RAR/CBR、LZH/CBL、7z、嵌套归档 | 可选（P1） | `unarc-rs`；RAR 注意授权 |
| 裁剪/旋转/色彩/锐化滤镜 + 20 组 Profile | 可选（P1） | 原生 Rust 算子 + `FilterProfile` TOML，替代 Avisynth |
| 放大镜、幻灯片、书签/历史/播放列表/书架、多语言 | 可选（P2） | 按原版功能清单逐步补齐 |
| 右键菜单/文件关联、置顶、防休眠、ini 导入导出 | 可选（P2） | `platform` crate |
| **Avisynth 插件 ABI（8 DLL + .def）** | **放弃兼容，原生替代** | Win32 专用、20 年历史、像素参数无意义；用 Rust trait 滤镜实现同语义 |
| **Susie .spi 插件 ABI（14 个）** | **放弃兼容，WASM/原生插件替代** | 上述格式已由 crate 覆盖；长期用 `wasmtime` 提供安全跨平台扩展点 |
| **IJL / Xpdf / zlib 位级行为、逐像素比对** | **明确放弃** | 需求已变更，不再作为验收目标 |
| `*.mmt` 专有格式 | **放弃** | 无公开规格、极度小众；无语义等价来源 |
| ini 上百键逐键兼容 | **放弃逐键，做迁移映射** | 提供旧配置导入/键别名，新配置用清晰 schema |
| 32-bit x86 构建 | **放弃** | 现代 64 位 + 跨平台为目标 |

---

## 6. 分阶段实施路线（验收 = 功能/视觉，非像素比对）

| 阶段 | 里程碑 | 范围 | 验收标准（功能/视觉） |
|---|---|---|---|
| **P0 地基** | workspace + 领域抽象 | Cargo workspace、core traits、config 解析、CI、错误框架 | `cargo test/build` 全绿；能读取样例 `MangaMeeya.ini` 并映射为新 schema；traits 单测通过 |
| **P1 MVP 看图器** | 单图流畅浏览 | image 解码（JPEG/PNG/GIF/WebP/BMP）、iced 画布（缩放/平移/适应窗口）、文件夹内前后翻页、全屏 | 打开测试目录，滚轮定点缩放丝滑；翻页/适应窗口正确；**大图（>8000px）不崩、内存受预算约束**；截图人工确认视觉可接受 |
| **P2 归档与缓存** | 大 CBZ 稳定 | ZIP/CBZ(VFS)、三级缓存、tokio+rayon 有界预读、缩略图条、跳页取消 | 500 页 CBZ 首图/末图跳转有响应且取消在途任务；反复跳页内存稳定在预算内；缩略图正确生成；无 OOM |
| **P3 核心齐备** | 功能对齐 | PDF、JPEG2000、RAR/LZH/7z、双页/左右开合、幻灯片、书签/历史/播放列表、滤镜链（裁剪/旋转/色彩/锐化）、放大镜 | 对照原版功能清单逐项打勾；同一漫画在两版中打开，**人工确认"操作语义一致、视觉可接受"**（不比像素）；PDF/JP2 样本正常显示 |
| **P4 精修与扩展** | 产品化 | 多语言、书架元数据、shell 集成、WASM 插件扩展点、Win/Linux/macOS 三端 CI、可选 GPU 滤镜、移动适配评估、安全加固（64 位/代码签名） | 三端构建通过；fuzz 解码器无内存安全崩溃；插件可加载；文档齐全 |

> 每阶段都保留 Wine+Xvfb 原版截图作**参考对照**（不是 diff 门槛）：仅在视觉差异显著时人工审查，作为"语义等价"的兜底校验。

---

## 7. 风险清单

| ID | 风险 | 影响 | 规避方案 |
|---|---|---|---|
| R1 | JPEG2000 只有 C 库（openjpeg-sys）可用，C 代码有历史 CVE，与"内存安全"目标冲突 | 中 | `codec-jp2` 设为**可选 feature**；对不可信 JP2 在**独立子进程/WASM 沙箱**中解码；跟踪纯 Rust `iszak/jpeg2000`，成熟后替换 |
| R2 | RAR 解码依赖 `unrar` 上游，授权/再分发条款需核实 | 中 | 把 RAR/CBR 设为可选 feature；核实 `unarc-rs`/`unrar` 许可证；必要时让用户提供解码器或仅支持 RAR4 开源实现 |
| R3 | PDFium 需随包分发 ≈30 MB 库；运行时绑定失败 | 中 | 构建脚本下载 `bblanchon/pdfium-binaries` 预编译库；提供"未找到库"的友好降级提示；中期评估纯 Rust `pdfrum` 替换 |
| R4 | GUI 框架 API 演进 / 维护者风险（iced 未 1.0、egui 维护者集中） | 中 | UI 隔离在 `ViewportRenderer` trait 后，领域逻辑与框架解耦；锁定版本 + 定期评估 |
| R5 | iced 移动端支持尚未完全成熟 | 低 | 移动端列为 P4 评估项，不在 MVP 承诺；桌面端优先 |
| R6 | 大归档 VFS 递归嵌套导致路径/生命周期复杂 | 中 | 严格用 `ArchiveReader` trait 统一，递归深度设上限；集成测试覆盖嵌套样本 |
| R7 | 多解码器 + SIMD 的构建复杂度（C 依赖、MSRV 提升，如 sevenz-rust2 需 Rust 1.93） | 低 | 用 Cargo feature 分流：默认纯 Rust 构建，C 加速为 opt-in；CI 锁定 toolchain |
| R8 | 旧 config/lst/mmt 格式无完整规格，迁移可能丢键 | 低 | 保留旧文件只读导入 + 键别名表；不写回破坏原文件；新 schema 独立演进 |

---

## 8. 关键决策速查表

| 决策点 | 最终选择 | 一句话理由 |
|---|---|---|
| GUI | **iced 0.13**（MVP 快速路径可用 egui） | wgpu 原生画布 + Elm 架构 + 干净许可 + 移动潜力 |
| 统一解码 | **image 0.25 + zune-jpeg + image-webp** | 纯 Rust、活跃、覆盖原版全部位图格式 |
| JPEG2000 | **openjpeg-sys 1.0.12**（feature 隔离） | 唯一稳定路径，纯 Rust 尚未就绪 |
| 归档 | **unarc-rs 0.7.2 + sevenz-rust2 0.24** | 一站式覆盖复古/现代格式，纯 Rust 活跃维护 |
| PDF | **pdfium-render 0.8.37** | Chrome 同源渲染质量，MIT/Apache，藏于 trait 后可替换 |
| 缩放/滤镜 | **fast_image_resize 6.0 + image imageops** | SIMD 14× 加速，原生替代 Avisynth 滤镜 |
| 并发 | **tokio + rayon + 有界通道 + CancellationToken** | 有界、可取消、可观测，替代无界预读线程 |
| 缓存 | **按字节的三级 LRU + 磁盘溢出 + 全局预算** | 根治原版全 RAM 崩溃 |
| 插件生态 | **放弃 Avisynth/Susie ABI，原生滤镜 + WASM 扩展** | 20 年 Win32 二进制兼容无价值，语义等价即可 |
| 验收 | **功能/视觉人工验收，Wine 截图仅作参考** | 像素级比对已不在需求内 |

---

*本报告基于 2025–2026 公开 crate 元数据与技术调研；具体版本号在落地时以 `cargo add`/crates.io 最新稳定版为准。所有"语义等价"判断均以满足新需求（放弃像素级一致性）为前提。*
