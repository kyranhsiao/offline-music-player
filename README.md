<div align="center">
  <img src="src-tauri/icons/icon.png" alt="MusicPlayer 图标" width="112" height="112" />
  <h1>MusicPlayer</h1>
  <p>一款轻量、免导入曲库的跨平台本地桌面音乐播放器——选定文件夹，立刻开听。</p>
  <p>
    <a href="https://github.com/kyranhsiao/offline-music-player/releases/latest/download/MusicPlayer-macOS-universal.zip"><strong>下载 macOS 通用版</strong></a>
    &nbsp;·&nbsp;
    <a href="https://github.com/kyranhsiao/offline-music-player/releases/latest/download/MusicPlayer-Windows-x64.zip"><strong>下载 Windows 便携版</strong></a>
    &nbsp;·&nbsp;
    <a href="https://github.com/kyranhsiao/offline-music-player/releases">查看全部版本 (Releases)</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/library-light.png" alt="MusicPlayer 歌单界面预览" width="49%" />
  <img src="docs/screenshots/immersive-lyrics.png" alt="MusicPlayer 沉浸模式预览" width="49%" />
</p>

---

## 功能介绍

### 目录即歌单
- 选择本地或移动硬盘文件夹即可直接播放，无需登录账号或导入曲库。
- 自动包含子目录并按自然顺序排列，大文件夹即时打开，曲目信息陆续补齐。

### 格式支持
- 原生支持 **MP3、M4A（AAC / ALAC）、FLAC、WAV、Ogg Vorbis、Ogg Opus**，开箱即播。

### 实时搜索
- 在顶部搜索框按歌曲名、歌手或专辑实时筛选并高亮匹配项，支持空格多词组合。
- 点击搜索结果即可播放，同时保留当前目录的完整播放列表。

### 沉浸模式
- 点击底部专辑封面进入极简沉浸播放界面，聚焦封面、歌词与核心播控。
- 自动读取内嵌歌词：同步歌词支持逐字渐进高亮与点击任意一行跳转，纯文本歌词清晰展示。

### 播放控制与快捷键
- 支持顺序播放、列表循环、单曲循环与跨轮不重复随机播放，提供进度拖动、独立音量与静音控制。

| 功能 | macOS | Windows |
| --- | --- | --- |
| 播放 / 暂停 | `Space` | `Space` |
| 上一首 / 下一首 | `⌘ ←` / `⌘ →` | `Ctrl + ←` / `Ctrl + →` |
| 聚焦搜索框 | `⌘ F` | `Ctrl + F` |
| 跳转至首条匹配曲目 | `↓` | `↓` |
| 清空并退出搜索 / 退出沉浸模式 | `Esc` | `Esc` |

### 便携与容错
- **绿色便携**：支持放进移动硬盘随身使用，设置优先存于同级 `data` 文件夹，跨电脑保留习惯。
- **断连容错**：外接存储慢读、断开或音频设备切换时自动缓冲并保留进度，不误标坏歌，重连后一键重试续播。
- **脱敏诊断**：故障提示条支持一键导出排查文件，不含个人路径、歌名或设备序列号。

---

## License

本项目采用 [Apache-2.0](LICENSE) 开源协议发布。

---

## 贡献者

<table>
  <tr>
    <td align="center">
      <a href="https://github.com/kyranhsiao">
        <img src="https://github.com/kyranhsiao.png?size=96" width="56" height="56" alt="kyranhsiao" />
        <br />
        <sub>@kyranhsiao</sub>
      </a>
    </td>
  </tr>
</table>
