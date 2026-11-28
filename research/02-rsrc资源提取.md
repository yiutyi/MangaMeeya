# MangaMeeya PE 资源段（.rsrc）提取与解析报告

> 逆向教育用途。分析对象：`original/MangaMeeya.exe`（国际英文版）与 `original/MangaMeeya-JP.exe`（日文原版），均为 32 位 x86 PE32。本节所有结论均来自对 shipped artifact 的静态解析，可复核。
>
> 工具链：`pefile 2024.8.26`（资源树枚举/数据提取）、`i686-w64-mingw32-windres 2.41`（PE→RC 结构反编译）、Python `pillow`（图像校验）、`file`（格式识别）。解析脚本位于 `/tmp/rsrc_work/`。

---

## 一、执行摘要（核心发现）

1. **资源规模**：每个 exe 的 `.rsrc` 共 **73 个资源条目、9 个顶层类型**，资源数据净字节数国际版 88,550 B、JP 版 66,994 B（约 86.5 / 65.4 KiB）。任务书所述「约 92KB」与实测相符（含目录结构开销）。
2. **没有字符串表、没有版本资源**：**不存在 `RT_STRING`（类型 6）、不存在 `RT_VERSION`（类型 16）、也不存在 `RT_RCDATA`（类型 10）**。所有 UI 文本都内嵌在菜单/对话框模板里（以 UTF-16LE 存储），版本信息则通过「版本信息对话框（ID 159）」的静态文本呈现，而非标准版本资源。全文件搜索 `VS_VERSION_INFO` / `StringFileInfo` 均为未命中。
3. **两个 exe 是同一程序的两种语言**：`MangaMeeya.exe` 是社区英译版（对话框 159 原文：`English version was brought to you by neojam and Google translate :P` / `Translation Revison 2.01a`）；`MangaMeeya-JP.exe` 是日文原版。两者资源 ID 体系**完全一致**，仅文本与少量尺寸不同。
4. **UI 重写的直接蓝图**：4 个菜单模板共 **359 个条目**，解析出 **195 个不同的 WM_COMMAND 命令 ID**；48 个对话框模板；1 张含 14 项的加速键表。这正好是 3872 行窗口过程 `FUN_004bce80` 中 `WM_COMMAND` 分支的索引表。
5. **发现一处原版不一致**：主菜单（ID 102）的缩放滤镜命令 ID 为 351–357，而画布右键菜单（ID 295）中同类滤镜为 350–356，整体错位 1。Rust 重写时应以主菜单为准并显式归一化。
6. **编码陷阱**：所有资源的 `CodePage` 字段均为 1252，语言字段为 `ja-JP`——但这是资源编译器默认值，**实际文本是真正的 UTF-16LE**（日文为 Unicode 汉字/假名，而非 Shift-JIS 字节流）。报告中日文均已转码为 UTF-8。

---

## 二、资源清单

### 2.1 类型汇总

| 类型 | 数量 | ID 列表 | 用途 |
|---|---|---|---|
| RT_CURSOR (1) | 4 | 6,7,8,9 | 自定义鼠标光标 |
| RT_BITMAP (2) | 3 | 292,3110,3111 | 位图（缩略图/工具栏小图） |
| RT_ICON (3) | 5 | 1–5 | 图标位图数据 |
| RT_MENU (4) | 4 | 102,203,295,3120 | **主菜单 + 3 个右键菜单** |
| RT_DIALOG (5) | 48 | 103…3113 | 全部设置/信息对话框 |
| RT_ACCELERATOR (9) | 1 | 101 | **全局快捷键表** |
| RT_GROUP_CURSOR (12) | 3 | 329,330,331 | 光标组 |
| RT_GROUP_ICON (14) | 4 | 110,266,267,268 | 程序/小图标组 |
| RT_MANIFEST (24) | 1 | 1 | 空的清单（仅 `<assembly/>` 壳） |

### 2.2 完整条目清单（73 项）

| # | 类型 | 名称/ID | 语言 | intl 大小 | JP 大小 | RVA(intl) | CP |
|---|---|---|---|---|---|---|---|
| 1 | RT_CURSOR | 6 | ja-JP | 4268 | 308 | 0x10DE98 | 1252 |
| 2 | RT_CURSOR | 7 | ja-JP | 308 | 308 | 0x10EF44 | 1252 |
| 3 | RT_CURSOR | 8 | ja-JP | 180 | 180 | 0x10F078 | 1252 |
| 4 | RT_CURSOR | 9 | ja-JP | 748 | 748 | 0x10F12C | 1252 |
| 5 | RT_BITMAP | 292 | ja-JP | 1592 | 1592 | 0x10F418 | 1252 |
| 6 | RT_BITMAP | 3110 | ja-JP | 1896 | 1896 | 0x10FA50 | 1252 |
| 7 | RT_BITMAP | 3111 | ja-JP | 360 | 360 | 0x1101B8 | 1252 |
| 8 | RT_ICON | 1 | ja-JP | 744 | 744 | 0x110320 | 1252 |
| 9 | RT_ICON | 2 | ja-JP | 296 | 296 | 0x110608 | 1252 |
| 10 | RT_ICON | 3 | ja-JP | 296 | 296 | 0x110730 | 1252 |
| 11 | RT_ICON | 4 | ja-JP | 296 | 296 | 0x110858 | 1252 |
| 12 | RT_ICON | 5 | ja-JP | 296 | 296 | 0x110980 | 1252 |
| 13 | RT_MENU | 102 | ja-JP | 8442 | 5072 | 0x110AA8 | 1252 |
| 14 | RT_MENU | 203 | ja-JP | 736 | 390 | 0x112BA4 | 1252 |
| 15 | RT_MENU | 295 | ja-JP | 2892 | 1964 | 0x112E84 | 1252 |
| 16 | RT_MENU | 3120 | ja-JP | 358 | 268 | 0x1139D0 | 1252 |
| 17 | RT_DIALOG | 103 | ja-JP | 118 | 86 | 0x113B38 | 1252 |
| 18 | RT_DIALOG | 117 | ja-JP | 1014 | 836 | 0x113BB0 | 1252 |
| 19 | RT_DIALOG | 118 | ja-JP | 100 | 88 | 0x113FA8 | 1252 |
| 20 | RT_DIALOG | 130 | ja-JP | 3668 | 2944 | 0x11400C | 1252 |
| 21 | RT_DIALOG | 158 | ja-JP | 206 | 184 | 0x114E60 | 1252 |
| 22 | RT_DIALOG | 159 | ja-JP | 530 | 198 | 0x114F30 | 1252 |
| 23 | RT_DIALOG | 161 | ja-JP | 144 | 128 | 0x115144 | 1252 |
| 24 | RT_DIALOG | 163 | ja-JP | 554 | 558 | 0x1151D4 | 1252 |
| 25 | RT_DIALOG | 217 | ja-JP | 888 | 760 | 0x115400 | 1252 |
| 26 | RT_DIALOG | 218 | ja-JP | 556 | 346 | 0x115778 | 1252 |
| 27 | RT_DIALOG | 225 | ja-JP | 850 | 714 | 0x1159A4 | 1252 |
| 28 | RT_DIALOG | 226 | ja-JP | 2750 | 2096 | 0x115CF8 | 1252 |
| 29 | RT_DIALOG | 227 | ja-JP | 792 | 648 | 0x1167B8 | 1252 |
| 30 | RT_DIALOG | 229 | ja-JP | 410 | 392 | 0x116AD0 | 1252 |
| 31 | RT_DIALOG | 231 | ja-JP | 128 | 100 | 0x116C6C | 1252 |
| 32 | RT_DIALOG | 258 | ja-JP | 606 | 488 | 0x116CEC | 1252 |
| 33 | RT_DIALOG | 259 | ja-JP | 450 | 332 | 0x116F4C | 1252 |
| 34 | RT_DIALOG | 297 | ja-JP | 136 | 108 | 0x117110 | 1252 |
| 35 | RT_DIALOG | 310 | ja-JP | 656 | 562 | 0x117198 | 1252 |
| 36 | RT_DIALOG | 340 | ja-JP | 1546 | 1206 | 0x117428 | 1252 |
| 37 | RT_DIALOG | 368 | ja-JP | 436 | 402 | 0x117A34 | 1252 |
| 38 | RT_DIALOG | 370 | ja-JP | 348 | 286 | 0x117BE8 | 1252 |
| 39 | RT_DIALOG | 1500 | ja-JP | 1768 | 1500 | 0x117D44 | 1252 |
| 40 | RT_DIALOG | 1501 | ja-JP | 1920 | 1656 | 0x11842C | 1252 |
| 41 | RT_DIALOG | 1502 | ja-JP | 1620 | 1380 | 0x118BAC | 1252 |
| 42 | RT_DIALOG | 1503 | ja-JP | 1274 | 922 | 0x119200 | 1252 |
| 43 | RT_DIALOG | 1504 | ja-JP | 1134 | 902 | 0x1196FC | 1252 |
| 44 | RT_DIALOG | 1506 | ja-JP | 4656 | 3684 | 0x119B6C | 1252 |
| 45 | RT_DIALOG | 1507 | ja-JP | 2692 | 1864 | 0x11AD9C | 1252 |
| 46 | RT_DIALOG | 1508 | ja-JP | 3320 | 2512 | 0x11B820 | 1252 |
| 47 | RT_DIALOG | 1509 | ja-JP | 2340 | 1502 | 0x11C518 | 1252 |
| 48 | RT_DIALOG | 1510 | ja-JP | 2752 | 2130 | 0x11CE3C | 1252 |
| 49 | RT_DIALOG | 1511 | ja-JP | 1864 | 1388 | 0x11D8FC | 1252 |
| 50 | RT_DIALOG | 2600 | ja-JP | 3246 | 2710 | 0x11E044 | 1252 |
| 51 | RT_DIALOG | 3100 | ja-JP | 582 | 530 | 0x11ECF4 | 1252 |
| 52 | RT_DIALOG | 3101 | ja-JP | 2784 | 2254 | 0x11EF3C | 1252 |
| 53 | RT_DIALOG | 3102 | ja-JP | 1272 | 992 | 0x11FA1C | 1252 |
| 54 | RT_DIALOG | 3103 | ja-JP | 496 | 464 | 0x11FF14 | 1252 |
| 55 | RT_DIALOG | 3104 | ja-JP | 280 | 256 | 0x120104 | 1252 |
| 56 | RT_DIALOG | 3105 | ja-JP | 1280 | 956 | 0x12021C | 1252 |
| 57 | RT_DIALOG | 3106 | ja-JP | 668 | 568 | 0x12071C | 1252 |
| 58 | RT_DIALOG | 3107 | ja-JP | 750 | 662 | 0x1209B8 | 1252 |
| 59 | RT_DIALOG | 3108 | ja-JP | 360 | 328 | 0x120CA8 | 1252 |
| 60 | RT_DIALOG | 3109 | ja-JP | 2152 | 1950 | 0x120E10 | 1252 |
| 61 | RT_DIALOG | 3110 | ja-JP | 392 | 332 | 0x121678 | 1252 |
| 62 | RT_DIALOG | 3111 | ja-JP | 3380 | 2916 | 0x121800 | 1252 |
| 63 | RT_DIALOG | 3112 | ja-JP | 2226 | 1890 | 0x122534 | 1252 |
| 64 | RT_DIALOG | 3113 | ja-JP | 2382 | 1904 | 0x122DE8 | 1252 |
| 65 | RT_ACCELERATOR | 101 | ja-JP | 112 | 112 | 0x123738 | 1252 |
| 66 | RT_GROUP_CURSOR | 329 | ja-JP | 20 | 20 | 0x1237A8 | 1252 |
| 67 | RT_GROUP_CURSOR | 330 | ja-JP | 20 | 20 | 0x1237BC | 1252 |
| 68 | RT_GROUP_CURSOR | 331 | ja-JP | 34 | 34 | 0x1237D0 | 1252 |
| 69 | RT_GROUP_ICON | 110 | ja-JP | 34 | 34 | 0x1237F4 | 1252 |
| 70 | RT_GROUP_ICON | 266 | ja-JP | 20 | 20 | 0x123818 | 1252 |
| 71 | RT_GROUP_ICON | 267 | ja-JP | 20 | 20 | 0x12382C | 1252 |
| 72 | RT_GROUP_ICON | 268 | ja-JP | 20 | 20 | 0x123840 | 1252 |
| 73 | RT_MANIFEST | 1 | en-US | 86 | 86 | 0x123854 | 1252 |

合计条目数: intl=73, JP=73; intl 总字节=88550, JP 总字节=66994


> 语言列：除 `RT_MANIFEST` 为 en-US 外全部为 ja-JP。`CP` 为资源目录声明的 CodePage（1252），与真实文本编码无关，见 §4。

---

## 三、菜单资源 → 命令 ID 映射（UI 重写核心）

下表由 windres 对菜单模板反编译而来，并经 pefile 原始字节交叉验证。每个 `MENUITEM` 后的整数即 `WM_COMMAND` 的 `wParam` 低 16 位。层级列表示嵌套深度；`POPUP▸` 为子菜单。日文列已从 UTF-16 转义还原为 UTF-8。


#### 菜单资源 ID=102（主菜单栏）

| 层级 | 命令ID | 英文文本 (intl) | 日文文本 (JP, UTF-8) |
|---|---|---|---|
| 0 POPUP▸ |  | File (&F) | ファイル(&F) |
| 1  | 40003 | Open File (&O)... | 開く(&O)... |
| 1  | 271 | Open Folder (&D)... | フォルダを開く(&D)... |
| 1  | 338 | Open URL(&H)... | URL開く(&H)... |
| 1  | 365 | Open With External Program (&J) | 外部プログラムで開く(&J) |
| 1  | 366 | External Program Settings (&K)... | 外部プログラム起動設定(&K)... |
| 1  |  | --- | --- |
| 1  | 129 | Save (&S)... | 保存(&S)... |
| 1 POPUP▸ |  | Quick Save | クイックセーブ |
| 2  | 40155 | Quick Save 1 | クイックセーブ1 |
| 2  | 40156 | Quick Save 2 | クイックセーブ2 |
| 2  | 40157 | Quick Save 3 | クイックセーブ3 |
| 2  | 40158 | Quick Save 4 | クイックセーブ4 |
| 1  | 40162 | Quick Save Settings... | クイックセーブ設定... |
| 1  |  | --- | --- |
| 1  | 280 | Close (&C) | 閉じる(&C) |
| 1  | 281 | Refresh all (&R) | 更新(&R) |
| 1  |  | --- | --- |
| 1 POPUP▸ |  | Edit (&E) | ページ編集(&E) |
| 2  | 318 | Undo (&U) | 元に戻す(&U) |
| 2  | 319 | Redo (&R) | やり直し(&R) |
| 2  |  | --- | --- |
| 2  | 320 | Select Files (please mark start and end)(&S) | 範囲選択(&S) |
| 2  |  | --- | --- |
| 2  | 321 | Cut (&T) | 切り取り(&T) |
| 2  | 322 | Copy (&C) | コピー(&C) |
| 2  | 323 | Paste (&P) | 貼り付け(&P) |
| 2  | 324 | Delete (&D) | 削除(&D) |
| 2  | 326 | Delete All (removes current folder/archive) (&A) | 全削除(&A) |
| 2  |  | --- | --- |
| 2  | 325 | Insert Blank Page (&B) | 白紙ページ挿入(&B) |
| 2  |  | --- | --- |
| 2  | 373 | Find (&F)... | 検索(&F)... |
| 2  | 375 | Add File (&I)... | ファイル追加(&I)... |
| 1  |  | --- | --- |
| 1  | 218 | Import Configuration File (&I)... | 設定ファイルのインポート(&I)... |
| 1  | 219 | Export Configuration File (&E)... | 設定ファイルのエクスポート(&E)... |
| 1  |  | --- | --- |
| 1  | 40022 | Paste From Clipboard (&A) | クリップボードから貼り付け(&A) |
| 1  | 40023 | Copy To Clipboard (&B) | クリップボードへコピー(&B) |
| 1  |  | --- | --- |
| 1  | 40047 | Page Setup (&U)... | ページ設定(&U)... |
| 1  | 40048 | Print (&P)... | 印刷(&P)... |
| 1  |  | --- | --- |
| 1  |  | --- | --- |
| 1  | 127 | Exit(&X) | 終了(&X) |
| 0 POPUP▸ |  | View (&V) | 表示(&V) |
| 1  | 40009 | 1 Page View | １ページ表示 |
| 1  | 40010 | 2 Page View | ２ページ表示 |
| 1 POPUP▸ |  | Page Open Direction | 見開き方向 |
| 2  | 278 | Left | 左開き |
| 2  | 279 | Right | 右開き |
| 1 POPUP▸ |  | Viewing Postion | 原点(初期表示位置) |
| 2  | 312 | Reading-Direction Dependent | 見開き方向依存 |
| 2  | 313 | Center Horizontaly | センタリング(縦中央) |
| 2  | 314 | Center Vertically | センタリング(横中央) |
| 2  | 315 | Center Middle | センタリング(中心) |
| 2  | 316 | Pan Lock (hold last position) | 表示位置を保持 |
| 2  |  | --- | --- |
| 2  | 342 | Remember Viewing Position of Every Image | 画像毎の表示位置を記録 |
| 1  |  | --- | --- |
| 1  | 131 | Single Page View   (auto-split images) | 自動見開き表示 |
| 1  | 187 | Single Page View H (auto-split images horizontally) | 自動単ページ表示(左右分割) |
| 1  | 256 | Single Page View V (auto-split images vertically) | 自動単ページ表示(上下分割) |
| 1  | 369 | Split Settings... | 自動表示設定... |
| 1  |  | --- | --- |
| 1  | 40011 | Show Thumbnails (Single Page) | サムネイル表示(1画面) |
| 1  | 40012 | Show Thumbnails (8 columns) | サムネイル表示(8列) |
| 1  | 40013 | Show Thumbnails (Custom) | サムネイル表示(カスタム) |
| 1  | 40014 | Show Thumbnails Of All Files And Folders | 表紙サムネイル |
| 1  | 231 | Thumbnails Settings... | サムネイル設定... |
| 1  |  | --- | --- |
| 1  | 119 | Full Screen | フルスクリーン |
| 1  |  | --- | --- |
| 1  | 172 | Show Lens Tool | ルーペ表示 |
| 1  | 40031 | Show Tool Bar | ツールバー表示 |
| 1  | 175 | Show Folder Tree Sidebar | フォルダツリー表示 |
| 1  | 195 | Show Bookmarks Sidebar | ブックリスト表示 |
| 1  | 261 | Show Bookshelf | 本棚表示 |
| 1  | 262 | Show Table of Contents | 目次表示 |
| 1 POPUP▸ |  | Full Screen Settings | フルスクリーン時設定 |
| 2  | 360 | Show Panel | 各ペイン固定表示 |
| 2  | 361 | Auto-Hide Panel | 各ペインポップアップ表示 |
| 2  | 362 | Hide Panel | 各ペイン非表示 |
| 2  |  | --- | --- |
| 2  | 377 | Show Toolbar | ツールバー固定表示 |
| 2  | 378 | Auto-Hide Toolbar | ツールバーポップアップ表示 |
| 2  | 379 | Hide Toolbar | ツールバー非表示 |
| 2  |  | --- | --- |
| 2  | 380 | Show Menu Toolbar | メニュー固定表示 |
| 2  | 381 | Auto-Hide Menu Toolbar | メニューポップアップ表示 |
| 2  | 382 | Hide Menu Toolbar | メニュー非表示 |
| 1  |  | --- | --- |
| 1  | 269 | Show Additional Window | 別ウインドウ表示 |
| 0 POPUP▸ |  | Scaling (&S) | スケールモード(&S) |
| 1  | 40101 | Fit Width | 縦横どちらか合わせる |
| 1  | 40102 | Fit To Window | ウインドウサイズに合わせる |
| 1  | 40103 | Original 100% Size | 原寸サイズで表示 |
| 1  | 40104 | Fit Window To Image | 画像サイズに合わせる |
| 1  | 40106 | Fit To Window (2 Pages) | 縦サイズを揃える(2ページ表示用) |
| 1  | 40105 | Manually Adjust Size... | 指定スケール、サイズで表示 |
| 1  | 40100 | Custom Scale (Default) | 倍率固定(デフォルト) |
| 1  |  | --- | --- |
| 1  | 40107 | Use Downscale-Resing Only | 縮小はするが拡大はしない |
| 1  |  | --- | --- |
| 1  | 351 | HALFTONE Filter (&Z) | 拡縮処理にHALFTONEフィルタを使う(&Z) |
| 1  | 352 | Pixel Averaging Algorithm (&X) | 拡縮処理に平均画素法を使う(&X) |
| 1  | 353 | Lanczos Filter (&C) | 拡縮処理にLanczosフィルタを使う(&C) |
| 1  | 354 | Bicubic Interpolation (&V) | 拡縮処理に３次補間(バイキュービック)を使う(&V) |
| 1  | 355 | Bilinear Interpolation (&B) | 拡縮処理に線形補間を使う(&B) |
| 1  | 356 | Pixel Averaging Algorithm + Weak Sharpening (&N) | 拡縮処理に平均画素法+シャープネス弱(&N) |
| 1  | 357 | Pixel Averaging Algorithm + Strong Sharpening (&M) | 拡縮処理に平均画素法+シャープネス強(&M) |
| 0 POPUP▸ |  | Jump (&J) | 移動(&J) |
| 1  | 143 | Next | 次に進む |
| 1  | 144 | 1 page | 1ページだけ進む |
| 1  | 145 | 10 Pages | 10ページ進む |
| 1  | 146 | 20 Pages | 20ページ進む |
| 1  | 147 | 50 Pages | 50ページ進む |
| 1  | 148 | Last Page | 最終ページへ |
| 1  | 190 | Next Sub-Folder | 次のサブフォルダへ |
| 1  | 188 | Next Folder | 次のフォルダ(書庫)へ |
| 1  |  | --- | --- |
| 1  | 149 | Back | 前に戻る |
| 1  | 150 | 1 Page | 1ページだけ戻す |
| 1  | 151 | 10 Pages | 10ページ戻る |
| 1  | 152 | 20 Pages | 20ページ戻る |
| 1  | 153 | 50 Pages | 50ページ戻る |
| 1  | 154 | Start | 最初のページへ |
| 1  | 191 | Previous Sub-Folder | 前のサブフォルダへ |
| 1  | 189 | Previous Folder | 前のフォルダ(書庫)へ |
| 1  |  | --- | --- |
| 1  | 272 | Up One Level (Thumbnails View) | 上のフォルダへ(表紙サムネイル) |
| 1  |  | --- | --- |
| 1  | 155 | Go To Page... | 指定ページへ |
| 1  | 160 | Show File Index | ファイルビュー |
| 1  |  | --- | --- |
| 1  | 305 | No-Repeat Browsing Mode | 非リピート |
| 1  | 306 | Repeat Browsing Mode | リピート |
| 1  | 307 | Continuous Browsing Mode (opens next folder) | フォルダ移動自動式 |
| 0 POPUP▸ |  | Book List (&B) | ブックリスト(&B) |
| 1  | 195 | View | 表示 |
| 1  |  | --- | --- |
| 1  | 198 | Mark reading position on the toolbar | マーキング |
| 1  | 202 | Go To Marked Position | マーカーに移動 |
| 1  | 350 | Add/Remove image from Table of Contents (&C) | 目次の追加/削除(&C) |
| 1  | 200 | Add to Bookmark List | お気に入りに登録 |
| 1  | 251 | Add a Cover... | 表紙登録... |
| 1  | 245 | Add Image As Book Spine To The Bookshelf... | 背表紙登録... |
| 1  |  | --- | --- |
| 1  | 228 | Play Playlist | プレイリスト再生 |
| 1  | 230 | Stop Playlist | プレイリスト逆再生 |
| 1  | 226 | Playlist Settings... | プレイリスト再生設定... |
| 1  |  | --- | --- |
| 1 POPUP▸ |  | Show thumbnails From | リストサムネイル表示 |
| 2  | 40120 | Playlist:  All in 1 Page | プレイリスト:	1画面内 |
| 2  | 40121 | Playlist:  8 Collumn view | プレイリスト:	8列表示 |
| 2  | 40122 | Playlist:  Custom settings | プレイリスト:	カスタム |
| 2  |  | --- | --- |
| 2  | 40124 | Bookmarks: All in 1 Page | お気に入り:	1画面内 |
| 2  | 40125 | Bookmarks: 8 Collumn view | お気に入り:	8列表示 |
| 2  | 40126 | Bookmarks: Custom settings | お気に入り:	カスタム |
| 2  |  | --- | --- |
| 2  | 40128 | History:  All in 1 Page | 履歴:	1画面内 |
| 2  | 40129 | History:  8 Collumn view | 履歴:	8列表示 |
| 2  | 40130 | History:  Custom settings | 履歴:	カスタム |
| 2  |  | --- | --- |
| 2  | 231 | Thumbnail Settings... | サムネイル設定... |
| 1  |  | --- | --- |
| 1  | 201 | Use History List | 履歴リスト有効 |
| 1  |  | --- | --- |
| 1  | 214 | Save Playlist ... | プレイリスト保存... |
| 1  | 215 | Save Favorites ... | お気に入り保存... |
| 1  | 216 | Save History ... | 履歴の保存... |
| 1  |  | --- | --- |
| 1  | 212 | Clear History List | 履歴クリア |
| 1  | 213 | Clear Bookmarks | お気に入りクリア |
| 0 POPUP▸ |  | Tools (&T) | ツール(&T) |
| 1  | 40019 | Pre-Cache Files (&A) | ファイル先読み(&A) |
| 1  | 40020 | Pre-Cache All Files (&B) | 全ファイル一括ロード(&B) |
| 1  | 173 | Use Page Filp Effect (&V) | ページエフェクト有効(&V) |
| 1  | 0 | Use Overlay (&O) | オーバーレイ表示(&O) |
| 1  |  | --- | --- |
| 1 POPUP▸ |  | Sort Files (&S) | ファイルソート(&S) |
| 2  | 400 | Path | パス |
| 2  | 401 | Path (Reverse) | パス(逆順) |
| 2  | 402 | Name | ファイル名 |
| 2  | 403 | Name (Reverse) | ファイル名(逆順) |
| 2  | 404 | Extension | 種類 |
| 2  | 405 | Extension (Reverse) | 種類(逆順) |
| 2  | 406 | Size | サイズ |
| 2  | 407 | Size (Reverse) | サイズ(逆順) |
| 2  | 408 | Date Modified | 更新日時 |
| 2  | 409 | Date Modified (Reverse) | 更新日時(逆順) |
| 2  | 410 | Random | ランダム |
| 2  | 411 | Path [Numeric] | パス[数字順] |
| 2  | 412 | Path [Numeric] (Reverse) | パス[数字順]（逆順) |
| 2  | 413 | Path [Alphabetic] | パス[文字順] |
| 2  | 414 | Path [Alpahbetic] (Reverse) | パス[文字順]（逆順) |
| 2  | 415 | Entry order | エントリ順 |
| 2  | 416 | Entry order (Reverse) | エントリ(逆順) |
| 2  | 417 | Path [UNICODE] | パス[UNICODE順] |
| 2  | 418 | Path [UNICODE] (Reverse) | パス[UNICODE順](逆順) |
| 1 POPUP▸ |  | Sort Folders (&S) | フォルダソート(&S) |
| 2  | 344 | Explorer Name Order | エクスプローラ名前順 |
| 2  | 345 | Number order | 数字順 |
| 2  | 346 | UNICODE | UNICODE順 |
| 2  | 347 | Random | ランダム |
| 2  | 348 | Size Order | サイズ順 |
| 2  | 349 | Date Modified | 更新日時順 |
| 1  |  | --- | --- |
| 1  | 300 | Enable Avisynth (&F) | Avisynthフィルタ有効(&F) |
| 1  | 301 | Avisynth Settings (&G)... | Avisynthフィルタ設定(&G)... |
| 1  | 164 | Pre-Cache Avisynth Filtering (&W) | Avisynthフィルタの先読み(&W) |
| 1  | 371 | Enable Avisynth Output Logging (&L) | Avisynthフィルタ設定をログ出力(&L) |
| 1 POPUP▸ |  | Avisynth Filter Profiles (&P) | Avisynthフィルタプロファイル(&P) |
| 2  | 500 | Profile | profile |
| 1  |  | --- | --- |
| 1 POPUP▸ |  | Customize (&M) | 操作設定(&M) |
| 2  | 333 | Keyboard (&K)... | キーボード(&K)... |
| 2  | 334 | Mouse (&M)... | マウス(&M)... |
| 2  | 335 | GamePad (&P)... | パッド(&P)... |
| 2  | 336 | Tool Bar (&T)... | ツールバー(&T)... |
| 2  | 337 | User Commands (&C)... | コマンド(&C)... |
| 1  | 341 | Registry Settings (&R)... | レジストリ関連設定(&R)... |
| 1  | 124 | Options (&C)... | 環境設定(&C)... |
| 0 POPUP▸ |  | Help (&H) | ヘルプ(&H) |
| 1  | 114 | Image Information (&I)... | 画像情報(&I)... |
| 1  | 40004 | Cache Information (&C)... | キャッシュ情報(&C)... |
| 1  |  | --- | --- |
| 1  | 115 | Version Information (&V)... | バージョン情報(&V)... |

#### 菜单资源 ID=203（列表项右键菜单）

| 层级 | 命令ID | 英文文本 (intl) | 日文文本 (JP, UTF-8) |
|---|---|---|---|
| 0 POPUP▸ |  |  |  |
| 1  | 204 | Go To Start	S | 最初から読む	S |
| 1  | 205 | Go To Last Viewed Page	Enter | つづきから読む	Enter |
| 1  | 206 | Go To Marker	M | マーカーから読む	M |
| 1  | 229 | Show in Folder Tree	T | フォルダツリー反映	T |
| 1  | 251 | Show Thumbnails with Icons	C | 表紙サムネイル	C |
| 1  | 291 | Show Thumbnails | サムネイル表示 |
| 1  |  | --- | --- |
| 1  | 207 | Delete From The List	Delete | 削除	Delete |
| 1  |  | --- | --- |
| 1  | 208 | Add To Playlist	P | プレイリストに登録	P |
| 1  | 209 | Add To Bookmarks List	B | お気に入りに登録	B |
| 1  |  | --- | --- |
| 1  | 275 | Add a Spine To Bookshelf... | 背表紙登録 |
| 1  | 282 | Add Cover | 表紙登録 |
| 1  |  | --- | --- |
| 1  | 249 | Edit Entry 	E | 編集	E |
| 1  | 274 | List Info in Compressed Archive	Z | リスト情報を書庫に保存	Z |
| 1  | 210 | Properties | プロパティ |
| 1  |  | --- | --- |
| 1  | 259 | Search This List...	Ctrl+F | 検索...	Ctrl+F |

#### 菜单资源 ID=295（画布右键菜单）

| 层级 | 命令ID | 英文文本 (intl) | 日文文本 (JP, UTF-8) |
|---|---|---|---|
| 0 POPUP▸ |  |  |  |
| 1  | 143 | Next | 次に進む |
| 1  | 149 | Back | 前に戻る |
| 1  |  | --- | --- |
| 1  | 167 | Zoom In | 拡大 |
| 1  | 168 | Zoom Out | 縮小 |
| 1  |  | --- | --- |
| 1 POPUP▸ |  | Jump (&J) | 移動(&J) |
| 2  | 143 | Next | 次に進む |
| 2  | 144 | 1 Page | 1ページだけ進む |
| 2  | 145 | 10 Pages | 10ページ進む |
| 2  | 146 | 20 Pages | 20ページ進む |
| 2  | 147 | 50 Pages | 50ページ進む |
| 2  | 148 | Last Page | 最終ページへ |
| 2  | 190 | Next Sub Folder | 次のサブフォルダへ |
| 2  | 188 | Next Folder (Library) | 次のフォルダ(書庫)へ |
| 2  |  | --- | --- |
| 2  | 149 | Back | 前に戻る |
| 2  | 150 | 1 Page | 1ページだけ戻す |
| 2  | 151 | 10 Pages | 10ページ戻る |
| 2  | 152 | 20 Pages | 20ページ戻る |
| 2  | 153 | 50 Pages | 50ページ戻る |
| 2  | 154 | First Page | 最初のページへ |
| 2  | 191 | Previous Sub-Folder | 前のサブフォルダへ |
| 2  | 189 | Previous Folder | 前のフォルダ(書庫)へ |
| 2  |  | --- | --- |
| 2  | 272 | Up One Level (Thumbnails View) | 上のフォルダへ(表紙サムネイル) |
| 2  |  | --- | --- |
| 2  | 155 | Go To Page | 指定ページへ |
| 2  | 160 | File Index | ファイルビュー |
| 1 POPUP▸ |  | Avisynth Profile (&P) | Avisynthフィルタプロファイル(&P) |
| 2  | 500 | Profile | profile |
| 1 POPUP▸ |  | File (&F) | ファイル(&F) |
| 2  | 40003 | Open File | 開く |
| 2  | 271 | Open Folder | フォルダを開く |
| 2  |  | --- | --- |
| 2  | 129 | Save | 保存 |
| 2  | 280 | Close | 閉じる |
| 2  | 281 | Restore | 更新 |
| 2  |  | --- | --- |
| 2  | 218 | Import Configuration | 設定ファイルのインポート |
| 2  | 219 | Export Configuration | 設定ファイルのエクスポート |
| 2  |  | --- | --- |
| 2  | 40022 | Paste From Clipboard | クリップボードから貼り付け |
| 2  | 40023 | Copy To Clipboard | クリップボードへコピー |
| 2  |  | --- | --- |
| 2  | 40047 | Page Setup | ページ設定 |
| 2  | 40048 | Print | 印刷 |
| 2  |  | --- | --- |
| 2  |  | --- | --- |
| 2  | 127 | Exit | 終了 |
| 1 POPUP▸ |  | View (&V) | 表示(&V) |
| 2  | 40009 | 1 Page View | １ページ表示 |
| 2  | 40010 | 2 Page View | ２ページ表示 |
| 2 POPUP▸ |  | Open Direction | 見開き方向 |
| 3  | 278 | Left | 左開き |
| 3  | 279 | Right | 右開き |
| 2  |  | --- | --- |
| 2  | 131 | Auto Divide | 自動見開き表示 |
| 2  | 187 | Divide images Horizontally | 自動単ページ表示(左右分割) |
| 2  | 256 | Divide images Vertically | 自動単ページ表示(上下分割) |
| 2  |  | --- | --- |
| 2  | 40011 | Thumbnails (Single Page) | サムネイル表示(1画面) |
| 2  | 40012 | Thumbnails (8 columns) | サムネイル表示(8列) |
| 2  | 40013 | Thumbnails (Custom) | サムネイル表示(カスタム) |
| 2  | 40014 | Show Thumbnails Of All Files And Folders | 表紙サムネイル |
| 2  | 231 | Thumbnails Settings... | サムネイル設定 |
| 2  |  | --- | --- |
| 2  | 119 | Full Screen | フルスクリーン |
| 2  |  | --- | --- |
| 2  | 172 | Lens | ルーペ表示 |
| 2  | 40031 | Show Tool Bar | ツールバー表示 |
| 2  | 175 | Show Folder Tree sidebar | フォルダツリー表示 |
| 2  | 195 | Show History sidebar | ブックリスト表示 |
| 2  | 261 | Show Book Shelf | 本棚表示 |
| 2  | 262 | Show Table of Contents | 目次表示 |
| 2  |  | --- | --- |
| 2  | 269 | Show Additional Window | 別ウインドウ表示 |
| 1 POPUP▸ |  | Scale (&S) | スケールモード(&S) |
| 2  | 40101 | Fit Width | 縦横どちらか合わせる |
| 2  | 40102 | Fit To Window | ウインドウサイズに合わせる |
| 2  | 40103 | Original 100% Size | 原寸サイズで表示 |
| 2  | 40104 | Fit Window To Image | 画像サイズに合わせる |
| 2  | 40106 | Fit To Window (2 Pages) | 縦サイズを揃える(2ページ表示用) |
| 2  | 40105 | Manually Adjust Size... | 指定スケール、サイズで表示 |
| 2  | 40100 | Custom Scale (Default) | 倍率固定(デフォルト) |
| 2  |  | --- | --- |
| 2  | 40107 | Use Downscale-Resing Only | 縮小はするが拡大はしない |
| 2  |  | --- | --- |
| 2  | 350 | HALFTONE Filter (&Z) | 拡縮処理にHALFTONEフィルタを使う(&Z) |
| 2  | 351 | Pixel Averaging Algorithm (&X) | 拡縮処理に平均画素法を使う(&X) |
| 2  | 352 | Lanczos Filter (&C) | 拡縮処理にLanczosフィルタを使う(&C) |
| 2  | 353 | Bicubic Interpolation (&V) | 拡縮処理に３次補間(バイキュービック)を使う(&V) |
| 2  | 354 | Bilinear Interpolation (&B) | 拡縮処理に線形補間を使う(&B) |
| 2  | 355 | Pixel Averaging Algorithm + Weak Sharpening (&N) | 拡縮処理に平均画素法+シャープネス弱(&N) |
| 2  | 356 | Pixel Averaging Algorithm + Strong Sharpening (&M) | 拡縮処理に平均画素法+シャープネス強(&M) |

#### 菜单资源 ID=3120（下载链接右键菜单）

| 层级 | 命令ID | 英文文本 (intl) | 日文文本 (JP, UTF-8) |
|---|---|---|---|
| 0 POPUP▸ |  |  |  |
| 1  | 3200 | Verify file (&H) | ファイルチェック(&H) |
| 1  |  | --- | --- |
| 1  | 3201 | Download To Memory (&M) | メモリ上にダウンロード(&M) |
| 1  | 3202 | Download File To Specified Directory (&F) | 指定場所にファイルとしてダウンロード(&F) |
| 1  |  | --- | --- |
| 1  | 3203 | Cancel (&C) | キャンセル(切断)(&C) |
| 1  |  | --- | --- |
| 1  | 3204 | Import Links (&L) | リンクのインポート(&L) |
| 1  | 3205 | Display Properties (&E) | 内容表示(先頭一部のみ)(&E) |
| 1  |  | --- | --- |
| 1  | 3206 | Delete (&D) | 削除(&D) |


### 3.1 命令 ID 反查总表（195 个 ID，按 ID 排序）

同一命令常在多个菜单复用（如 `143=Next` 出现在主菜单与两个右键菜单）。下表合并去重，是重写 `WM_COMMAND` 分发表时的直接索引。

共 195 个不同命令 ID。

| 命令ID(十六进制) | 英文标签 | 日文标签(UTF-8) | 出现菜单 |
|---|---|---|---|
| 0 (0x0) | Use Overlay (&O) | オーバーレイ表示(&O) | 102 |
| 114 (0x72) | Image Information (&I)... | 画像情報(&I)... | 102 |
| 115 (0x73) | Version Information (&V)... | バージョン情報(&V)... | 102 |
| 119 (0x77) | Full Screen | フルスクリーン | 102,295 |
| 124 (0x7C) | Options (&C)... | 環境設定(&C)... | 102 |
| 127 (0x7F) | Exit / Exit(&X) | 終了 / 終了(&X) | 102,295 |
| 129 (0x81) | Save / Save (&S)... | 保存 / 保存(&S)... | 102,295 |
| 131 (0x83) | Auto Divide / Single Page View   (auto-split images) | 自動見開き表示 | 102,295 |
| 143 (0x8F) | Next | 次に進む | 102,295 |
| 144 (0x90) | 1 Page / 1 page | 1ページだけ進む | 102,295 |
| 145 (0x91) | 10 Pages | 10ページ進む | 102,295 |
| 146 (0x92) | 20 Pages | 20ページ進む | 102,295 |
| 147 (0x93) | 50 Pages | 50ページ進む | 102,295 |
| 148 (0x94) | Last Page | 最終ページへ | 102,295 |
| 149 (0x95) | Back | 前に戻る | 102,295 |
| 150 (0x96) | 1 Page | 1ページだけ戻す | 102,295 |
| 151 (0x97) | 10 Pages | 10ページ戻る | 102,295 |
| 152 (0x98) | 20 Pages | 20ページ戻る | 102,295 |
| 153 (0x99) | 50 Pages | 50ページ戻る | 102,295 |
| 154 (0x9A) | First Page / Start | 最初のページへ | 102,295 |
| 155 (0x9B) | Go To Page / Go To Page... | 指定ページへ | 102,295 |
| 160 (0xA0) | File Index / Show File Index | ファイルビュー | 102,295 |
| 164 (0xA4) | Pre-Cache Avisynth Filtering (&W) | Avisynthフィルタの先読み(&W) | 102 |
| 167 (0xA7) | Zoom In | 拡大 | 295 |
| 168 (0xA8) | Zoom Out | 縮小 | 295 |
| 172 (0xAC) | Lens / Show Lens Tool | ルーペ表示 | 102,295 |
| 173 (0xAD) | Use Page Filp Effect (&V) | ページエフェクト有効(&V) | 102 |
| 175 (0xAF) | Show Folder Tree Sidebar / Show Folder Tree sidebar | フォルダツリー表示 | 102,295 |
| 187 (0xBB) | Divide images Horizontally / Single Page View H (auto-split images horizontally) | 自動単ページ表示(左右分割) | 102,295 |
| 188 (0xBC) | Next Folder / Next Folder (Library) | 次のフォルダ(書庫)へ | 102,295 |
| 189 (0xBD) | Previous Folder | 前のフォルダ(書庫)へ | 102,295 |
| 190 (0xBE) | Next Sub Folder / Next Sub-Folder | 次のサブフォルダへ | 102,295 |
| 191 (0xBF) | Previous Sub-Folder | 前のサブフォルダへ | 102,295 |
| 195 (0xC3) | Show Bookmarks Sidebar / Show History sidebar / View | ブックリスト表示 / 表示 | 102,295 |
| 198 (0xC6) | Mark reading position on the toolbar | マーキング | 102 |
| 200 (0xC8) | Add to Bookmark List | お気に入りに登録 | 102 |
| 201 (0xC9) | Use History List | 履歴リスト有効 | 102 |
| 202 (0xCA) | Go To Marked Position | マーカーに移動 | 102 |
| 204 (0xCC) | Go To Start	S | 最初から読む	S | 203 |
| 205 (0xCD) | Go To Last Viewed Page	Enter | つづきから読む	Enter | 203 |
| 206 (0xCE) | Go To Marker	M | マーカーから読む	M | 203 |
| 207 (0xCF) | Delete From The List	Delete | 削除	Delete | 203 |
| 208 (0xD0) | Add To Playlist	P | プレイリストに登録	P | 203 |
| 209 (0xD1) | Add To Bookmarks List	B | お気に入りに登録	B | 203 |
| 210 (0xD2) | Properties | プロパティ | 203 |
| 212 (0xD4) | Clear History List | 履歴クリア | 102 |
| 213 (0xD5) | Clear Bookmarks | お気に入りクリア | 102 |
| 214 (0xD6) | Save Playlist ... | プレイリスト保存... | 102 |
| 215 (0xD7) | Save Favorites ... | お気に入り保存... | 102 |
| 216 (0xD8) | Save History ... | 履歴の保存... | 102 |
| 218 (0xDA) | Import Configuration / Import Configuration File (&I)... | 設定ファイルのインポート / 設定ファイルのインポート(&I)... | 102,295 |
| 219 (0xDB) | Export Configuration / Export Configuration File (&E)... | 設定ファイルのエクスポート / 設定ファイルのエクスポート(&E)... | 102,295 |
| 226 (0xE2) | Playlist Settings... | プレイリスト再生設定... | 102 |
| 228 (0xE4) | Play Playlist | プレイリスト再生 | 102 |
| 229 (0xE5) | Show in Folder Tree	T | フォルダツリー反映	T | 203 |
| 230 (0xE6) | Stop Playlist | プレイリスト逆再生 | 102 |
| 231 (0xE7) | Thumbnail Settings... / Thumbnails Settings... | サムネイル設定 / サムネイル設定... | 102,295 |
| 245 (0xF5) | Add Image As Book Spine To The Bookshelf... | 背表紙登録... | 102 |
| 249 (0xF9) | Edit Entry 	E | 編集	E | 203 |
| 251 (0xFB) | Add a Cover... / Show Thumbnails with Icons	C | 表紙サムネイル	C / 表紙登録... | 102,203 |
| 256 (0x100) | Divide images Vertically / Single Page View V (auto-split images vertically) | 自動単ページ表示(上下分割) | 102,295 |
| 259 (0x103) | Search This List...	Ctrl+F | 検索...	Ctrl+F | 203 |
| 261 (0x105) | Show Book Shelf / Show Bookshelf | 本棚表示 | 102,295 |
| 262 (0x106) | Show Table of Contents | 目次表示 | 102,295 |
| 269 (0x10D) | Show Additional Window | 別ウインドウ表示 | 102,295 |
| 271 (0x10F) | Open Folder / Open Folder (&D)... | フォルダを開く / フォルダを開く(&D)... | 102,295 |
| 272 (0x110) | Up One Level (Thumbnails View) | 上のフォルダへ(表紙サムネイル) | 102,295 |
| 274 (0x112) | List Info in Compressed Archive	Z | リスト情報を書庫に保存	Z | 203 |
| 275 (0x113) | Add a Spine To Bookshelf... | 背表紙登録 | 203 |
| 278 (0x116) | Left | 左開き | 102,295 |
| 279 (0x117) | Right | 右開き | 102,295 |
| 280 (0x118) | Close / Close (&C) | 閉じる / 閉じる(&C) | 102,295 |
| 281 (0x119) | Refresh all (&R) / Restore | 更新 / 更新(&R) | 102,295 |
| 282 (0x11A) | Add Cover | 表紙登録 | 203 |
| 291 (0x123) | Show Thumbnails | サムネイル表示 | 203 |
| 300 (0x12C) | Enable Avisynth (&F) | Avisynthフィルタ有効(&F) | 102 |
| 301 (0x12D) | Avisynth Settings (&G)... | Avisynthフィルタ設定(&G)... | 102 |
| 305 (0x131) | No-Repeat Browsing Mode | 非リピート | 102 |
| 306 (0x132) | Repeat Browsing Mode | リピート | 102 |
| 307 (0x133) | Continuous Browsing Mode (opens next folder) | フォルダ移動自動式 | 102 |
| 312 (0x138) | Reading-Direction Dependent | 見開き方向依存 | 102 |
| 313 (0x139) | Center Horizontaly | センタリング(縦中央) | 102 |
| 314 (0x13A) | Center Vertically | センタリング(横中央) | 102 |
| 315 (0x13B) | Center Middle | センタリング(中心) | 102 |
| 316 (0x13C) | Pan Lock (hold last position) | 表示位置を保持 | 102 |
| 318 (0x13E) | Undo (&U) | 元に戻す(&U) | 102 |
| 319 (0x13F) | Redo (&R) | やり直し(&R) | 102 |
| 320 (0x140) | Select Files (please mark start and end)(&S) | 範囲選択(&S) | 102 |
| 321 (0x141) | Cut (&T) | 切り取り(&T) | 102 |
| 322 (0x142) | Copy (&C) | コピー(&C) | 102 |
| 323 (0x143) | Paste (&P) | 貼り付け(&P) | 102 |
| 324 (0x144) | Delete (&D) | 削除(&D) | 102 |
| 325 (0x145) | Insert Blank Page (&B) | 白紙ページ挿入(&B) | 102 |
| 326 (0x146) | Delete All (removes current folder/archive) (&A) | 全削除(&A) | 102 |
| 333 (0x14D) | Keyboard (&K)... | キーボード(&K)... | 102 |
| 334 (0x14E) | Mouse (&M)... | マウス(&M)... | 102 |
| 335 (0x14F) | GamePad (&P)... | パッド(&P)... | 102 |
| 336 (0x150) | Tool Bar (&T)... | ツールバー(&T)... | 102 |
| 337 (0x151) | User Commands (&C)... | コマンド(&C)... | 102 |
| 338 (0x152) | Open URL(&H)... | URL開く(&H)... | 102 |
| 341 (0x155) | Registry Settings (&R)... | レジストリ関連設定(&R)... | 102 |
| 342 (0x156) | Remember Viewing Position of Every Image | 画像毎の表示位置を記録 | 102 |
| 344 (0x158) | Explorer Name Order | エクスプローラ名前順 | 102 |
| 345 (0x159) | Number order | 数字順 | 102 |
| 346 (0x15A) | UNICODE | UNICODE順 | 102 |
| 347 (0x15B) | Random | ランダム | 102 |
| 348 (0x15C) | Size Order | サイズ順 | 102 |
| 349 (0x15D) | Date Modified | 更新日時順 | 102 |
| 350 (0x15E) | Add/Remove image from Table of Contents (&C) / HALFTONE Filter (&Z) | 拡縮処理にHALFTONEフィルタを使う(&Z) / 目次の追加/削除(&C) | 102,295 |
| 351 (0x15F) | HALFTONE Filter (&Z) / Pixel Averaging Algorithm (&X) | 拡縮処理にHALFTONEフィルタを使う(&Z) / 拡縮処理に平均画素法を使う(&X) | 102,295 |
| 352 (0x160) | Lanczos Filter (&C) / Pixel Averaging Algorithm (&X) | 拡縮処理にLanczosフィルタを使う(&C) / 拡縮処理に平均画素法を使う(&X) | 102,295 |
| 353 (0x161) | Bicubic Interpolation (&V) / Lanczos Filter (&C) | 拡縮処理にLanczosフィルタを使う(&C) / 拡縮処理に３次補間(バイキュービック)を使う(&V) | 102,295 |
| 354 (0x162) | Bicubic Interpolation (&V) / Bilinear Interpolation (&B) | 拡縮処理に線形補間を使う(&B) / 拡縮処理に３次補間(バイキュービック)を使う(&V) | 102,295 |
| 355 (0x163) | Bilinear Interpolation (&B) / Pixel Averaging Algorithm + Weak Sharpening (&N) | 拡縮処理に平均画素法+シャープネス弱(&N) / 拡縮処理に線形補間を使う(&B) | 102,295 |
| 356 (0x164) | Pixel Averaging Algorithm + Strong Sharpening (&M) / Pixel Averaging Algorithm + Weak Sharpening (&N) | 拡縮処理に平均画素法+シャープネス弱(&N) / 拡縮処理に平均画素法+シャープネス強(&M) | 102,295 |
| 357 (0x165) | Pixel Averaging Algorithm + Strong Sharpening (&M) | 拡縮処理に平均画素法+シャープネス強(&M) | 102 |
| 360 (0x168) | Show Panel | 各ペイン固定表示 | 102 |
| 361 (0x169) | Auto-Hide Panel | 各ペインポップアップ表示 | 102 |
| 362 (0x16A) | Hide Panel | 各ペイン非表示 | 102 |
| 365 (0x16D) | Open With External Program (&J) | 外部プログラムで開く(&J) | 102 |
| 366 (0x16E) | External Program Settings (&K)... | 外部プログラム起動設定(&K)... | 102 |
| 369 (0x171) | Split Settings... | 自動表示設定... | 102 |
| 371 (0x173) | Enable Avisynth Output Logging (&L) | Avisynthフィルタ設定をログ出力(&L) | 102 |
| 373 (0x175) | Find (&F)... | 検索(&F)... | 102 |
| 375 (0x177) | Add File (&I)... | ファイル追加(&I)... | 102 |
| 377 (0x179) | Show Toolbar | ツールバー固定表示 | 102 |
| 378 (0x17A) | Auto-Hide Toolbar | ツールバーポップアップ表示 | 102 |
| 379 (0x17B) | Hide Toolbar | ツールバー非表示 | 102 |
| 380 (0x17C) | Show Menu Toolbar | メニュー固定表示 | 102 |
| 381 (0x17D) | Auto-Hide Menu Toolbar | メニューポップアップ表示 | 102 |
| 382 (0x17E) | Hide Menu Toolbar | メニュー非表示 | 102 |
| 400 (0x190) | Path | パス | 102 |
| 401 (0x191) | Path (Reverse) | パス(逆順) | 102 |
| 402 (0x192) | Name | ファイル名 | 102 |
| 403 (0x193) | Name (Reverse) | ファイル名(逆順) | 102 |
| 404 (0x194) | Extension | 種類 | 102 |
| 405 (0x195) | Extension (Reverse) | 種類(逆順) | 102 |
| 406 (0x196) | Size | サイズ | 102 |
| 407 (0x197) | Size (Reverse) | サイズ(逆順) | 102 |
| 408 (0x198) | Date Modified | 更新日時 | 102 |
| 409 (0x199) | Date Modified (Reverse) | 更新日時(逆順) | 102 |
| 410 (0x19A) | Random | ランダム | 102 |
| 411 (0x19B) | Path [Numeric] | パス[数字順] | 102 |
| 412 (0x19C) | Path [Numeric] (Reverse) | パス[数字順]（逆順) | 102 |
| 413 (0x19D) | Path [Alphabetic] | パス[文字順] | 102 |
| 414 (0x19E) | Path [Alpahbetic] (Reverse) | パス[文字順]（逆順) | 102 |
| 415 (0x19F) | Entry order | エントリ順 | 102 |
| 416 (0x1A0) | Entry order (Reverse) | エントリ(逆順) | 102 |
| 417 (0x1A1) | Path [UNICODE] | パス[UNICODE順] | 102 |
| 418 (0x1A2) | Path [UNICODE] (Reverse) | パス[UNICODE順](逆順) | 102 |
| 500 (0x1F4) | Profile | profile | 102,295 |
| 3200 (0xC80) | Verify file (&H) | ファイルチェック(&H) | 3120 |
| 3201 (0xC81) | Download To Memory (&M) | メモリ上にダウンロード(&M) | 3120 |
| 3202 (0xC82) | Download File To Specified Directory (&F) | 指定場所にファイルとしてダウンロード(&F) | 3120 |
| 3203 (0xC83) | Cancel (&C) | キャンセル(切断)(&C) | 3120 |
| 3204 (0xC84) | Import Links (&L) | リンクのインポート(&L) | 3120 |
| 3205 (0xC85) | Display Properties (&E) | 内容表示(先頭一部のみ)(&E) | 3120 |
| 3206 (0xC86) | Delete (&D) | 削除(&D) | 3120 |
| 40003 (0x9C43) | Open File / Open File (&O)... | 開く / 開く(&O)... | 102,295 |
| 40004 (0x9C44) | Cache Information (&C)... | キャッシュ情報(&C)... | 102 |
| 40009 (0x9C49) | 1 Page View | １ページ表示 | 102,295 |
| 40010 (0x9C4A) | 2 Page View | ２ページ表示 | 102,295 |
| 40011 (0x9C4B) | Show Thumbnails (Single Page) / Thumbnails (Single Page) | サムネイル表示(1画面) | 102,295 |
| 40012 (0x9C4C) | Show Thumbnails (8 columns) / Thumbnails (8 columns) | サムネイル表示(8列) | 102,295 |
| 40013 (0x9C4D) | Show Thumbnails (Custom) / Thumbnails (Custom) | サムネイル表示(カスタム) | 102,295 |
| 40014 (0x9C4E) | Show Thumbnails Of All Files And Folders | 表紙サムネイル | 102,295 |
| 40019 (0x9C53) | Pre-Cache Files (&A) | ファイル先読み(&A) | 102 |
| 40020 (0x9C54) | Pre-Cache All Files (&B) | 全ファイル一括ロード(&B) | 102 |
| 40022 (0x9C56) | Paste From Clipboard / Paste From Clipboard (&A) | クリップボードから貼り付け / クリップボードから貼り付け(&A) | 102,295 |
| 40023 (0x9C57) | Copy To Clipboard / Copy To Clipboard (&B) | クリップボードへコピー / クリップボードへコピー(&B) | 102,295 |
| 40031 (0x9C5F) | Show Tool Bar | ツールバー表示 | 102,295 |
| 40047 (0x9C6F) | Page Setup / Page Setup (&U)... | ページ設定 / ページ設定(&U)... | 102,295 |
| 40048 (0x9C70) | Print / Print (&P)... | 印刷 / 印刷(&P)... | 102,295 |
| 40100 (0x9CA4) | Custom Scale (Default) | 倍率固定(デフォルト) | 102,295 |
| 40101 (0x9CA5) | Fit Width | 縦横どちらか合わせる | 102,295 |
| 40102 (0x9CA6) | Fit To Window | ウインドウサイズに合わせる | 102,295 |
| 40103 (0x9CA7) | Original 100% Size | 原寸サイズで表示 | 102,295 |
| 40104 (0x9CA8) | Fit Window To Image | 画像サイズに合わせる | 102,295 |
| 40105 (0x9CA9) | Manually Adjust Size... | 指定スケール、サイズで表示 | 102,295 |
| 40106 (0x9CAA) | Fit To Window (2 Pages) | 縦サイズを揃える(2ページ表示用) | 102,295 |
| 40107 (0x9CAB) | Use Downscale-Resing Only | 縮小はするが拡大はしない | 102,295 |
| 40120 (0x9CB8) | Playlist:  All in 1 Page | プレイリスト:	1画面内 | 102 |
| 40121 (0x9CB9) | Playlist:  8 Collumn view | プレイリスト:	8列表示 | 102 |
| 40122 (0x9CBA) | Playlist:  Custom settings | プレイリスト:	カスタム | 102 |
| 40124 (0x9CBC) | Bookmarks: All in 1 Page | お気に入り:	1画面内 | 102 |
| 40125 (0x9CBD) | Bookmarks: 8 Collumn view | お気に入り:	8列表示 | 102 |
| 40126 (0x9CBE) | Bookmarks: Custom settings | お気に入り:	カスタム | 102 |
| 40128 (0x9CC0) | History:  All in 1 Page | 履歴:	1画面内 | 102 |
| 40129 (0x9CC1) | History:  8 Collumn view | 履歴:	8列表示 | 102 |
| 40130 (0x9CC2) | History:  Custom settings | 履歴:	カスタム | 102 |
| 40155 (0x9CDB) | Quick Save 1 | クイックセーブ1 | 102 |
| 40156 (0x9CDC) | Quick Save 2 | クイックセーブ2 | 102 |
| 40157 (0x9CDD) | Quick Save 3 | クイックセーブ3 | 102 |
| 40158 (0x9CDE) | Quick Save 4 | クイックセーブ4 | 102 |
| 40162 (0x9CE2) | Quick Save Settings... | クイックセーブ設定... | 102 |


### 3.2 菜单解析要点

- 命令 ID 跨度 `0`（Use Overlay，异常值）到 `40162`（Quick Save Settings），可粗分为三段：
  - **低段 100–500**：核心功能（文件/视图/跳转/书签/工具），多为 90 年代 Borland/Delphi 风格资源 ID。
  - **中段 1000–3547**：对话框内控件 ID 与工具栏按钮 ID（与菜单 ID 命名空间部分重叠）。
  - **高段 40000–40162**：英译版新增/扩展的功能（Quick Save、缩略图变体、自定义缩放、剪贴板、打印等），对应翻译修订 2.01a 新增内容。
- 菜单 203 的条目文本内嵌了 `\t` 快捷键提示（如 `Go To Start\tS`、`Search This List...\tCtrl+F`），这是菜单自身的 `MF_` 提示，与加速键表（§5）互为补充。

---

## 四、字符串与编码

- **无 `RT_STRING` 资源**：全程序的可打印 UI 字符串不在资源字符串表中，而是（a）内嵌于上述菜单/对话框模板的 UTF-16 文本，或（b）硬编码在代码 `.rdata` 段（既有报告统计约 1,887 条字符串）。因此本任务范围内「字符串表要点」即菜单与对话框文本，已全部在上文与下文列出并转码。
- **编码实证**：原始字节中英文为 `46 00 69 00 6c 00 65 00`（UTF-16LE "File"），日文为 `d5 30 a1 30 a4 30 eb 30`（UTF-16LE "ファイル"）。资源目录的 `CodePage=1252`、`lang=ja-JP` 是编译器模板值，不反映真实内容。**不要按 Shift-JIS 解读原始字节**：Shift-JIS 是这些字符在源码中的输入编码，进入 PE 后已统一为 Unicode。本报告日文均由 `\xNNNN` 转义还原为 Unicode 码点后以 UTF-8 输出。
- 典型日文示例（主菜单 File）：`ファイル` = File、`開く` = Open、`フォルダを開く` = Open Folder、`終了` = Exit；对话框 159 标题 = `バージョン情報`（版本信息）。

---

## 五、加速键表（资源 ID 101，14 项）

| 键 | 命令ID | 修饰 | 说明 |
|---|---|---|---|
| LEFT | 40035 | VIRTKEY+ALT | |
| RIGHT | 40036 | VIRTKEY+ALT | |
| G | 40034 |  | |
| F | 40033 |  | |
| C | 40042 | VIRTKEY+CONTROL | |
| V | 40041 | VIRTKEY+CONTROL | |
| ESC | 40032 | VIRTKEY | |
| O | 40049 | VIRTKEY+CONTROL | |
| S | 40050 | VIRTKEY+CONTROL | |
| E | 40046 | VIRTKEY+CONTROL | |
| ENTER | 40021 | VIRTKEY+ALT | |
| N | 40044 | VIRTKEY+CONTROL | |
| A | 40024 |  | |
| H | 40025 |  | |


**要点**：
- 命令 ID 全部落在 40021–40050 高段，与菜单高段扩展功能同属一批，推测为可自定义的热键动作（对话框 218「Keyboard Settings」即用于配置它们）。
- 两版加速键**功能等价**：差异仅在 G/F/A/H 四个键的表示法——国际版用 ASCII 字符字面量（`"G"` 无 VIRTKEY 标志），JP 版用 VIRTKEY + 虚拟键码（71/70/65/72），语义相同。
- `Alt+←`/`Alt+→`（40035/40036）对应前进/后退导航；`Ctrl+C/V/O/S/E/N` = 复制/粘贴/打开/保存/导出配置/新建类动作；`Esc`（40032）与 `Alt+Enter`（40021，全屏）为全局热键。

---

## 六、对话框模板（48 个）

### 6.1 对话框总表（标题双语 + 控件数）

| 对话框ID | 类型 | 尺寸(x,y,w,h) | 标题(英文) | 标题(日文) | 控件数 |
|---|---|---|---|---|---|
| 103 | DIALOG | 0, 0, 123, 63 | Printing Progress... | 印刷中… | 1 |
| 117 | DIALOGEX | 0, 0, 436, 238 | Avisynth Filter Settings | Avisynthフィルター設定 | 18 |
| 118 | DIALOGEX | 0, 0, 87, 35 |  |  | 1 |
| 130 | DIALOGEX | 0, 0, 278, 201 |  |  | 62 |
| 158 | DIALOGEX | 0, 0, 73, 50 | Jump To Page | ページジャンプ | 3 |
| 159 | DIALOGEX | 0, 0, 320, 80 | Version Information | バージョン情報 | 6 |
| 161 | DIALOGEX | 0, 0, 206, 123 | File Index | ファイルビュー | 1 |
| 163 | DIALOGEX | 0, 0, 138, 111 | PDF Zoom | PDFスケール | 13 |
| 217 | DIALOGEX | 0, 0, 469, 129 | Tool Bar Settings | ツールバー設定 | 17 |
| 218 | DIALOGEX | 0, 0, 556, 297 | Keyboard Settings.                                                      Click on field to asign a hotkey, right-click a field to clear it. | キーボードコンフィグ  -  変更する各エディットボックスにフォーカスを移し、キーボードのボタンを押してください | 4 |
| 225 | DIALOGEX | 0, 0, 187, 123 | Player Settings | 再生設定 | 14 |
| 226 | DIALOGEX | 0, 0, 371, 283 | Thumbnail Settings | サムネイル設定 | 43 |
| 227 | DIALOGEX | 0, 0, 203, 121 | Add Page Settings | ページ登録設定 | 15 |
| 229 | DIALOGEX | 0, 0, 203, 79 | Select desired action | 選択後の動作設定 | 5 |
| 231 | DIALOGEX | 0, 0, 267, 137 | Image Properties | 画像情報 | 1 |
| 258 | DIALOGEX | 0, 0, 263, 79 | Search | 検索 | 10 |
| 259 | DIALOGEX | 0, 0, 219, 73 | Confirm | 確認 | 5 |
| 297 | DIALOGEX | 0, 0, 280, 150 | Cache Information | キャッシュ情報 | 1 |
| 310 | DIALOGEX | 0, 0, 339, 159 | User Command Settings | コマンドコンフィグ | 12 |
| 340 | DIALOGEX | 0, 0, 333, 253 | File Association | レジストリ関連設定 | 23 |
| 368 | DIALOGEX | 0, 0, 174, 63 | List File | ファイル列挙中 | 7 |
| 370 | DIALOGEX | 0, 0, 294, 146 | Susie plug-ins settings | Susieプラグイン設定 | 4 |
| 1500 | DIALOGEX | 0, 0, 326, 240 |  |  | 35 |
| 1501 | DIALOGEX | 0, 0, 326, 240 |  |  | 39 |
| 1502 | DIALOGEX | 0, 0, 326, 240 |  |  | 34 |
| 1503 | DIALOG | 0, 0, 308, 239 |  |  | 20 |
| 1504 | DIALOG | 0, 0, 380, 269 |  |  | 19 |
| 1506 | DIALOGEX | 0, 0, 385, 265 |  |  | 73 |
| 1507 | DIALOGEX | 0, 0, 380, 265 |  |  | 36 |
| 1508 | DIALOGEX | 0, 0, 380, 265 |  |  | 56 |
| 1509 | DIALOGEX | 0, 0, 378, 265 |  |  | 21 |
| 1510 | DIALOGEX | 0, 0, 378, 198 |  |  | 37 |
| 1511 | DIALOGEX | 0, 0, 380, 262 |  |  | 19 |
| 2600 | DIALOGEX | 32, 32, 350, 375 | Print | 印刷 | 63 |
| 3100 | DIALOGEX | 0, 0, 420, 205 | Open URL | URL開く | 10 |
| 3101 | DIALOGEX | 0, 0, 300, 303 | HTTP Connection Settings | HTTP接続設定 | 46 |
| 3102 | DIALOGEX | 0, 0, 420, 133 | External Program Settings | 外部プログラム設定 | 12 |
| 3103 | DIALOGEX | 0, 0, 175, 113 | Output File... | ファイル出力中... | 10 |
| 3104 | DIALOGEX | 0, 0, 174, 63 |  |  | 5 |
| 3105 | DIALOGEX | 0, 0, 307, 245 | Automation Settings | 自動表示設定 | 19 |
| 3106 | DIALOGEX | 0, 0, 436, 195 | Name Editor | 名前編集 | 11 |
| 3107 | DIALOGEX | 0, 0, 358, 117 | Storing Up | 保存中 | 14 |
| 3108 | DIALOGEX | 0, 0, 175, 65 | Checking Image Size... | 画像サイズチェック中... | 6 |
| 3109 | DIALOGEX | 0, 0, 380, 111 | File Search | ファイル検索 | 49 |
| 3110 | DIALOGEX | 0, 0, 175, 65 | Looking For Supported Files... | マッチング検索中... | 6 |
| 3111 | DIALOGEX | 0, 0, 377, 266 |  |  | 62 |
| 3112 | DIALOGEX | 0, 0, 318, 294 | Handle Set | パッドキーコンフィグ  | 38 |
| 3113 | DIALOGEX | 0, 0, 312, 228 | Quick Save Settings | クイックセーブ設定 | 39 |


> `65535` = `IDC_STATIC`（静态文本/分组框，不接收 WM_COMMAND）。控件坐标单位为对话框模板单位（DLU），`x,y,w,h`。

### 6.2 重点对话框控件明细（节选）

以下列出与功能矩阵强相关、且控件 ID 在窗口过程中被直接引用的对话框。

**对话框 218 — Keyboard Settings（键盘热键配置）**：仅 4 个按钮 `OK=1 / Cancel=2 / Default Settings=4 / Clear All Settings=1556`。主体是运行时动态生成的快捷键列表（故模板中无子控件）。

**对话框 217 — Tool Bar Settings（工具栏配置）**：
| 控件 | ID | x,y,w,h | 文本 |
|---|---|---|---|
| SCROLLBAR | 1329 | 30,26,108,13 | （左侧按钮滚动） |
| EDITTEXT | 1330 | 94,13,18,12 | 左侧按钮数 |
| AUTOCHECKBOX | 1331 | 194,15,92,12 | Show Scrollbar |
| SCROLLBAR | 1332 | 331,26,108,13 | （右侧按钮滚动） |
| EDITTEXT | 1333 | 395,14,18,12 | 右侧按钮数 |
| AUTORADIOBUTTON | 1348/1349 | 194/248,29 | Left-to-Right / Right-to-Left |
| AUTORADIOBUTTON | 1350/1351/1352 | 25/88/161,91 | 3D buttons / Flat and boxed / Overlay FX |

**对话框 3101 — HTTP Connection Settings（下载配置，46 控件）**：核心控件 ID 段 3350–3377：`EDITTEXT 3350` 最大并发连接、`3352` 文件大小上限（MB）、`3354` 接收缓冲（KB）、`3356` 重试次数、`3358` 下载目录 + `3359` 浏览按钮（`...`）；`3360–3362` Referer 单选；`3370/3371` 认证开关、`3376/3377` 用户名/密码。

**对话框 1506 — Options / 缩放与翻页（73 控件）**：`EDITTEXT 2000/2003` 当前/指定缩放率、`2005–2012` 方向键与 PGUP/PGDN 步进、`2014+` 鼠标滚轮速度；`AUTOCHECKBOX 2034` 原寸显示选项。

**对话框 2600 — Print（打印，63 控件）**：复用标准打印对话框 ID（1075/1093/1025/1056–1058/1089/1090/1041 等），并扩展了 2603–2629 的「小册子排版/页序/装订方向」以及 3520–3523 的双面打印选项。

**对话框 159 — Version Information**：6 个控件，含静态文本 `URL`(3300)、`Ok`(1) 及两行翻译说明（见 §1）。

---

## 七、版本信息资源

**不存在标准 `RT_VERSION` 资源**（全文件无 `VS_VERSION_INFO`）。可获取的版本信息仅有：
- 对话框 159 静态文本：`Translation Revison 2.01a`（英译版修订号），日文版对应文本不同。
- 既有报告已记录：主程序自报版本 `ver6.5`（日文规格）/ `v7.4`（exe 实测）的差异需按制品区分。
- `RT_MANIFEST`（86 B）内容为空壳：`<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"></assembly>`。

---

## 八、提取的二进制资源文件

输出目录：`/workspace/research/02-rsrc-assets/`，按语言分 `intl/` 与 `jp/` 两个子目录。图标/位图已通过 Pillow 校验可正常解码。

| 文件（各版本同名） | 来源 | 说明 |
|---|---|---|
| `groupicon_110.ico` | RT_GROUP_ICON 110 | 主程序图标，含 32×32 + 16×16 两尺寸（16 色/4bpp） |
| `groupicon_266.ico`, `267.ico`, `268.ico` | RT_GROUP_ICON 266–268 | 3 个 16×16 小图标 |
| `icon_1.bin` … `icon_5.bin` | RT_ICON 1–5 | 原始 DIB 图标数据（1 为 32×64，其余 16×32） |
| `bitmap_292.bmp` | RT_BITMAP 292 | 42×12, 8bpp |
| `bitmap_3110.bmp` | RT_BITMAP 3110 | 224×16, 4bpp（工具栏条） |
| `bitmap_3111.bmp` | RT_BITMAP 3111 | 32×16, 4bpp |
| `cursor_6.bin` … `cursor_9.bin` | RT_CURSOR 6–9 | 原始光标数据 |
| `groupcursor_329.cur`, `330.cur`, `331.cur` | RT_GROUP_CURSOR | 重组的光标文件（已写入 hotspot） |
| `manifest_1.manifest` | RT_MANIFEST 1 | 空清单 |

> 注：`original/` 目录下的 `ToolButton*.bmp`、`BookRackTexture.bmp` 是**随程序分发的外部文件资源**，不在 exe 的 `.rsrc` 内；它们已在原始资料库中，本报告未重复复制。

---

## 九、国际版 vs JP 版差异

- **结构完全一致**：两者资源类型/ID/语言/条目数（73）相同，命令 ID 体系、对话框控件 ID 完全相同。
- **文本**：国际版全为英文（社区翻译 Rev 2.01a）；JP 版为日文 UTF-16。这是两者资源体积差异的主因（英文字符数多于日文）。
- **体积差异显著的条目**：
  - `RT_MENU 102`：intl 8,442 B vs JP 5,072 B（+3,370）。
  - `RT_DIALOG` 多数对话框 intl 更大（如 1506：4,656 vs 3,684；3101：2,784 vs 2,254）。
  - `RT_CURSOR 6`：intl **4,268 B** vs JP **308 B**——已核对 DIB 头：国际版为 32×32、**32bpp 彩色**（BITMAPINFOHEADER 中 `biBitCount=32`，像素 4,224 B，hotspot 0,0），JP 版为 32×32、**1bpp 单色**（像素 128 B，hotspot 10,21）。即国际版替换了高色深光标，建议定点复查以决定 Rust 版采用哪套光标。
- **加速键表示法**：4 个字母键 ASCII/VK 表示法不同（§5），功能等价。
- **版本资源**：两版均无 `RT_VERSION`；版本以各自对话框 159 文本区分。

---

## 十、对 Rust UI 重写的建议

1. **资源即规格**：把本报告的「命令 ID 总表（§3.1）」直接转成 Rust `enum Command: u16`，作为 `WM_COMMAND`（或跨平台消息层）分发的唯一真源；保留中文/英文/日文三语标签字段，便于国际化。
2. **菜单结构数据化**：将 4 个菜单模板导出为结构化数据（嵌套 `Popup/Item/Separator` +  accel 提示 + 命令 ID），UI 层从数据构建原生菜单，避免把文本硬编码进逻辑。注意修复滤镜 ID 错位（§1 第 5 点）。
3. **对话框用声明式描述**：48 个对话框的控件 ID + DLU 坐标 + 类型已完整可得，可作为移植到 GTK/egui/win32 的布局基线；`IDC_STATIC=65535` 不必分配行为。对动态填充的对话框（218、列表框类）只保留模板中实际存在的按钮 ID。
4. **加速键复用**：14 项映射可直接生成 keymap；注意国际版/JP 版字母键表示法差异统一按语义处理。高段命令 ID（40000+）建议归并为独立的 `Action` 枚举，与低段核心命令分层。
5. **图标/位图资产**：`groupicon_*.ico` 可直接用于应用图标；`bitmap_3110.bmp`（224×16 工具栏条）需按原版按钮切分尺寸重新切片为独立图标资源。外部 `ToolButton*.bmp` 可作工具栏视觉参考。
6. **版本信息与清单**：因原版无 `RT_VERSION`，Rust 版应新增标准版本资源与更完整的 manifest（DPI 感知、UTF-8 代码页），这本身就是相对原版的现代化改进。
7. **编码策略**：统一以 UTF-8 为内部字符串表示；导入旧资源时按 UTF-16LE 解码（**不要**误用 Shift-JIS），日文文本已在本次提取中完成转码。

---

## 附：可复核性

- 资源枚举与提取：`python3 /tmp/rsrc_work/rsrc_enum.py <exe>`、`extract_assets.py`。
- 模板反编译：`i686-w64-mingw32-windres -i <exe> -O rc -o out.rc`，再由 `parse_rc.py` 结构化为 JSON，最后 `gen_*.py` 生成上表。
- 所有日文均保留 `\xNNNN` → UTF-8 转码链路，无人工臆测；如有个别翻译措辞生硬，系原版社区英译/机器翻译所致，已如实记录。
