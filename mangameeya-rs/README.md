# MangaMeeya Rust 重写（P0 骨架）

> 依据 `research/06-Rust方案重评估.md` 落地。需求口径：**功能语义等价，不追求像素级一致**。
> 状态：P0 地基（2026-11-28）。13-crate workspace 可编译，`core` + `config` 已有实测单测。

## 当前进度

| 阶段 | 状态 | 内容 |
|---|---|---|
| P0 地基 | ✅ | workspace、core traits、config 解析、离线可编译、`cargo test` 全绿 |
| P1 看图器 | ⬜ | 单图解码 + iced 画布 + 文件夹翻页 |
| P2 归档缓存 | ⬜ | ZIP/CBZ VFS、三级缓存、有界预读 |
| P3 功能齐备 | ⬜ | PDF/JP2/RAR、滤镜链、列表、双页 |
| P4 产品化 | ⬜ | 多语言、WASM 插件、三端 CI |

## workspace 结构

```
crates/
  core/          ✅ 领域模型 + trait：DecodedImage / Mime(魔数嗅探) / PageDecoder /
                    ArchiveReader / ImageFilter / FilterProfile / ViewportState
  config/        ✅ INI 解析 + 四类 *.lst 解析（用真实样本单测验证，字段 7/8 原样透传）
  codec-image/   ⬜ 占位 → image + zune-jpeg + image-webp
  codec-jp2/     ⬜ 占位 → openjpeg-sys（feature 隔离）
  codec-pdf/     ⬜ 占位 → pdfium-render
  archive/       ⬜ 占位 → unarc-rs / sevenz-rust2 + VFS 嵌套
  image-fx/      ⬜ 占位 → fast_image_resize + 滤镜链
  cache/         ⬜ 占位 → 字节预算三级 LRU
  prefetch/      ⬜ 占位 → tokio + rayon 有界预读
  library/       ⬜ 占位 → 播放列表/书签/历史/书架
  ui-iced/       ⬜ 占位 → iced 0.13 画布（ViewportRenderer trait 后）
  platform/      ⬜ 占位 → 单实例/shell 集成
  app/           ⬜ 占位 → 二进制入口
```

## 已落地能力（P0）

- `core`：`Mime::sniff()` 按魔数识别 JPEG/PNG/GIF/WebP/BMP/JP2/PDF/归档；`DecodedImage` RGBA8 统一表示；`PageDecoder`/`ArchiveReader`/`ImageFilter` trait 对齐原版 DLL 契约；`ViewportState` 表达缩放/平移/双页/开合方向。
- `config`：`Ini::parse/from_file` 通用 INI + `common()` 常用键结构化视图；`ListFile::parse/from_file` 解析 6 行头 + 数据行，正确处理引号内逗号，`sort`/`subfolder` 及书架扩展字段原样透传（对应真实样本中 `12`/`14` 越界值，不解释、不丢失）。

## 验证

```bash
cd mangameeya-rs && cargo test --workspace    # 13 crate 编译 + 7 单测全绿
```

单测直接读取 `../original/MangaMeeya.ini`、`Hist.lst`、`BRack.lst` 真实样本，确保解析语义与实证一致。

## 下一步（P1）

1. `codec-image` 接入 `image`/`zune-jpeg`/`image-webp`，实现 `PageDecoder`。
2. `ui-iced` 引入 iced 0.13，把画布约束在 `ViewportRenderer` trait 后。
3. `app` 装配：单图打开 + 缩放/平移 + 文件夹翻页 + 全屏。
4. 引入外部 crate 后需联网；P0 阶段刻意零依赖以保证离线可编译。
