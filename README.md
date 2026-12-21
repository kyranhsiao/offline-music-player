# MusicPlayer

一款简单、轻量的跨平台本地桌面音乐播放器，基于 **Tauri v2 + Rust + React** 构建。读取指定本地目录并将其渲染为歌单，所有音频解码与播放队列均由 Rust 后端统一处理，保证 macOS、Windows 与 Linux 下一致的格式兼容性与切歌行为。

## 功能特性

- **目录即歌单**：原生目录选择器、记住上次打开目录、手动刷新，默认递归扫描子目录（跳过隐藏文件与常见包目录）并按相对路径自然排序。
- **目录内实时搜索**：顶部浮空液态玻璃导航栏内置统一搜索胶囊，支持按歌曲名、歌手、专辑实时多词联合筛选与关键词高亮；点击匹配项立即播放，同时保留当前目录的完整 Rust 播放队列。
- **渐进式元数据加载**：先快速展示可点击的文件列表，再由后台并发线程池使用 `lofty` 异步补齐歌曲名、歌手、专辑与时长；缺失标签优雅降级（标题取文件名、歌手/专辑显示 `—`、未知时长显示 `--:--`）。
- **跨平台纯 Rust 音频引擎**：基于 `rodio` + `symphonia` + `symphonia-opus`，原生支持 **MP3、M4A（AAC-LC / ALAC）、FLAC、WAV、Ogg Vorbis、Ogg Opus**，无需外部解码器或 WebView 编解码适配。
- **液态玻璃视觉与沉浸播放**：采用 Apple iOS 27 / macOS Tahoe 26 Clear Liquid Glass 风格，支持自动/浅色/深色外观切换与专辑封面取色环境光晕；点击底部专辑封面进入无冗余控件的沉浸播放模式，支持按需解析内嵌 LRC 同步歌词（渐进扫色与点击跳转）及纯文本歌词。
- **完整基础播放控制**：单击播放、当前曲目液态玻璃高亮、暂停/继续、上一首/下一首、进度条拖动、独立音量与静音控制，以及大歌单虚拟滚动。
- **四种播放模式**：
  - **顺序播放**：按列表顺序播放，末曲结束停止。
  - **列表循环**：首尾相接循环播放。
  - **单曲循环**：自然播完重复当前曲，手动切歌仍按列表前后切换。
  - **随机播放**：保持列表显示顺序不变，每轮独立洗牌且跨轮避免首尾连续重复；保留播放历史，支持跨轮回退并沿原路径前进。
- **便携播放容错与诊断**：面向 U 盘与移动硬盘等不稳定存储场景，提供非阻塞音频回调、可取消异步打开/定位、按有效源帧计算的媒体进度、输出设备异常与停滞检测、同卷优先调度（低水位暂停同盘后台读写、封面与歌词单次合并读取）、异步原子配置与 `.bak` 备份；仅内容损坏标坏曲，存储/输出故障保留内存恢复点与目录重选校验，并在故障提示条中按需导出脱敏 JSON 诊断日志。
- **便携配置存储**：正式发布版优先在软件同级 `data/config.json` 异步合并写入配置并维护 `.bak` 备份（系统受保护目录自动回退至系统配置目录），便于移动硬盘跨设备使用。
- **快捷键**：`Space` 播放/暂停，`⌘←` / `⌘→`（Windows/Linux 为 `Ctrl+←` / `Ctrl+→`）切换上一首/下一首，`⌘F` / `Ctrl+F` 聚焦搜索框，`Esc` 清空或退出搜索 / 退出沉浸模式，`↓` 从搜索框跳转至首条匹配曲目。

## 环境要求

- Node.js（推荐 20+）与 npm
- Rust 工具链（支持 Rust 2024 edition）
- 平台构建依赖：
  - **macOS**：Xcode Command Line Tools
  - **Windows**：MSVC Build Tools 与 WebView2（参见 [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/)）
  - **Linux**：Tauri 前置依赖及 ALSA 开发包（如 Debian/Ubuntu 下的 `libasound2-dev`）
- 运行音频格式集成测试（`cargo test`）需要本机已安装 `ffmpeg`

## 快速开始

```bash
# 安装前端依赖
npm install

# 启动开发模式桌面应用
npm run tauri -- dev
```

## 构建与测试

```bash
# 前端类型检查与构建
npm run build

# Rust 格式、Lint 与测试（含队列、扫描及 7 种音频格式集成测试）
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# 打包当前平台桌面应用
cd ..
npm run tauri -- build
```

## 项目结构

```text
├── src/                      # React + TypeScript 轻量界面
│   ├── main.tsx              # 应用入口、IPC 订阅、渐进扫描合并、搜索状态与快捷键
│   ├── TrackTable.tsx        # 虚拟滚动歌单表格、关键词高亮与无匹配空状态
│   ├── search.ts             # 多词大小写不敏感筛选与高亮分段工具
│   ├── PlayerBar.tsx         # 独立订阅进度 tick 的底部播放栏
│   ├── ImmersiveView.tsx     # 沉浸播放模式与同步歌词渐进扫色视图
│   ├── artwork.ts            # 专辑封面图像解码与环境光晕主色提取
│   ├── lyrics.ts             # 封面与歌词单次合并请求、恢复重载与缓存
│   ├── assets/default-cover.svg # 无内嵌封面默认青绿双圆渐变矢量占位图
│   ├── Icon.tsx              # 内联极简 SVG 图标
│   ├── types.ts              # 前后端 DTO、阶段状态机与结构化错误类型
│   └── style.css             # Clear Liquid Glass 浅/深色自适应样式
└── src-tauri/                # Tauri v2 + Rust 后端
    ├── capabilities/         # 最小化窗口权限配置
    └── src/
        ├── main.rs           # 二进制入口
        ├── lib.rs            # Tauri 命令注册、封面歌词合并查询、目录选择与诊断导出
        ├── audio.rs          # 非阻塞可取消播放控制器、输出健康监测与恢复状态机
        ├── decoder.rs        # Symphonia + Opus 离线解码器与非阻塞播放适配层
        ├── errors.rs         # 按 I/O 类别、系统错误码与步骤的结构化错误分类
        ├── scheduler.rs      # 同存储卷并发预算、播放优先暂停与故障隔离调度器
        ├── diagnostics.rs    # 200 条内存环形脱敏诊断缓冲与 JSON 导出模型
        ├── queue.rs          # 四态播放队列、跨轮随机历史与坏曲跳过逻辑
        ├── scanner.rs        # 递归扫描、自然排序、受限后台元数据解析与终态事件
        ├── lyrics.rs         # 内嵌 LRC / 纯文本歌词解析与句尾时间戳推导
        ├── config.rs         # 便携/系统异步合并原子配置存储与 .bak 恢复
        ├── models.rs         # 共享数据结构、播放阶段与事件协议
        └── media_tests.rs    # 7 样本格式标签、解码、歌词与重播集成测试
```
