<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>你的壁纸，处处透得出来。</strong></p>
  <p>为 Arch、Ubuntu 和 Debian 的 GNOME 带来 macOS 27 Golden Gate 外观：桌面、Notes、Chrome 和日常快捷键。</p>
  <p><sub>原名 Bisel。 <a href="#从-bisel-迁移">看看有什么变化。</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="最新版本"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="下载量"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="平台">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="许可证: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">网站</a> ·
    <a href="https://eyver.top/trasluz/#film">观看影片</a> ·
    <a href="#安装">安装</a> ·
    <a href="#功能">功能</a> ·
    <a href="#使用">使用</a> ·
    <a href="#兼容性">兼容性</a> ·
    <a href="#还原">还原</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">问题反馈</a>
  </p>

  <p><sub><a href="README.md">English</a> · 简体中文 · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz。你的壁纸，处处透得出来：适用于 Arch、Ubuntu 和 Debian 的 macOS 外观" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## 为什么选择 Trasluz

手动让 GNOME 拥有 Mac 的外观，需要收集主题、图标、光标、字体和许多扩展，它们各有各的页面，也各有适用的 GNOME 版本。在这里只需一行命令，再用另一行就能全部还原。

| | Trasluz | 手动设置 |
| --- | --- | --- |
| 安装 | **终端中的一行命令** | 主题、图标、光标、字体和每个扩展逐一安装 |
| 你的 GNOME 版本 | **自动选择 42 至 51 中可用的内容** | 自己检查每个扩展 |
| 更新 | **一行命令，并保留你的更改** | 每个部分分别更新 |
| 还原 | **一行命令，恢复原有设置** | 取决于你记得备份什么 |
| 笔记、照片编辑器和截图工具栏 | **包含** | 主题中没有 |
| 逐项自选 | 提供主题选项，你移除的内容不会再装回来 | **想怎么配就怎么配** |

<sub>首次安装时，如果磁盘空间足够，安装程序还会用 Timeshift 备份整个系统。各系统能获得的功能见[兼容性](#兼容性)。</sub>

## 目录

- [为什么选择 Trasluz](#为什么选择-trasluz)
- [功能](#功能)
- [演示](#演示)
- [截图](#截图)
- [安装](#安装)
- [使用](#使用)
- [更新](#更新)
- [兼容性](#兼容性)
- [还原](#还原)
- [从源码构建](#从源码构建)
- [说明](#说明)
- [参与贡献](#参与贡献)
- [许可证](#许可证)
- [致谢](#致谢)
- [Star 历史](#star-历史)

## 功能

| 部分 | 结果 |
|---|---|
| 外观 | 用于 Shell 和 GTK 的 MacTahoe 主题、macOS 27 的浅色与深色图标和文件夹、macOS 27 的光标、SF Pro 与 SF Mono 字体、蓝色强调色。浅色与深色随“深色样式”开关切换，整个屏幕平滑过渡 |
| 壁纸 | 两款自制壁纸：Golden Gate 和 Iridescence，各有浅色与深色 |
| Firefox | macOS 27 的圆角工具栏、标签页和菜单，三个窗口按钮位于左侧 |
| 顶栏 | 左侧是系统菜单和应用菜单，右侧是时钟和通知，菜单为玻璃质感。壁纸较亮时文字变为黑色 |
| 控制中心 | 快速设置按 macOS 控制中心的方式排列。每个开关都是一整个胶囊按钮，开启时整体为蓝色：点击箭头打开菜单，点击其余部分开启或关闭 |
| 程序坞 | 动画效果，包含文件、Notes、Chrome、终端、下载、回收站和应用网格 |
| 小组件 | 桌面上的日历、时钟、电池和天气；在窗口中工作时变为玻璃效果。在 GNOME 天气中设置城市后才显示天气。可在主屏幕上拖动：每个小组件会停在最近的网格位置，并会记住位置。右键点击即可移除 |
| 桌面图标 | 从右上角开始显示“桌面”文件夹中的文件和磁盘。按住鼠标拖动即可选择多个。在 Arch 上，安装程序会添加显示它们的扩展 |
| 应用 | “文件”、“设置”、系统监视器和其他 GTK 4 窗口采用 macOS 27 的形状与配色以及半透明侧边栏，浅色与深色。应用和系统的所有对话框都是带胶囊按钮的玻璃面板：主要选项为蓝色，删除类选项为红色。终端的首选项中有调节不透明度的滑块。同时安装 VLC |
| 窗口 | 按钮在左侧，自行绘制标题栏的 Telegram 也不例外，所有应用均为圆角窗口，最小化时的神灯效果、调度中心、<kbd>Alt</kbd>+<kbd>Tab</kbd> 窗口轮播，以及 <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>空格</kbd> 搜索 |
| 锁屏 | 从 GNOME 46 开始，按 <kbd>Super</kbd>+<kbd>L</kbd> 后，日期和时间显示在上方，头像和密码框显示在下方，背景为你的壁纸。密码仍由 GNOME 验证：密码和自动锁屏时间都不会改变 |
| 终端 | 在 Arch 上，Console 加入了 Windows Terminal 的精华功能：标签页可命名和着色、窗格、命令面板、同时向所有窗格输入，以及重新打开已关闭的标签页。 |
| 其他 | 剪贴板历史、窗口布局、与手机互联、按下滚轮滚动、在“文件”中新建文档 |
| 其他主题化部分 | 登录界面、Flatpak 应用、终端和右上角的音量提示；按空格键预览文件。主题的全部变体都在“优化”中 |

### Notes

自带的笔记应用，按 macOS 备忘录的样式重新设计。打开时回到上次的状态，即使意外关闭也一样，从不询问是否保存。支持文件夹、标签、清单、表格、图片、用钢笔、铅笔、马克笔和橡皮绘图、搜索以及 `.txt` 文件，文本文件默认用它打开，不再使用系统自带的编辑器。拖动笔记以外的任何空白处即可移动窗口。所有内容都保存在你的电脑上。

<p align="center">
  <img src=".github/shots/notes.gif" alt="写两条笔记，每条各占一个标签页" width="100%">
</p>

### Photos

双击图片（JPEG、PNG、WebP、BMP 和 TIFF）即可在 Photos 中打开。如想使用其他查看器，请在“文件”的“打开方式…”中选择，更新时会保留你的选择。GIF 仍用你原来的查看器打开，因为 Photos 只显示其第一帧。

在 Photos 中可以裁剪、拉直和旋转图片，调整光线和颜色，添加滤镜，在上面绘图，移除物体，模糊或更换背景，以及添加光源。移除物体、背景和光源使用在你电脑上运行的 AI 模型：首次使用时，会先告知大小并询问是否下载，图片不会离开你的电脑。保存之后，仍可用“复原”恢复原图。

“格式”可将图片另存为 JPEG、PNG、WebP、TIFF 或 BMP，保存在原图旁边，原图保持不变。在“文件”中，“转换为”无需打开任何窗口即可完成同样的操作，可一次处理多个文件，也支持视频（MP4、MOV、MKV、WebM，或仅将声音存为 MP3）和音频（MP3、M4A、WAV、FLAC、OGG）。如果视频内容已适合新格式，则直接复制，不损失画质，只需几秒；其他视频会重新编码，并显示进度条和取消按钮。在 JPEG 和 BMP 中，透明部分会变为白色；动态图片只转换第一帧。

<p align="center">
  <img src=".github/shots/convert.gif" alt="选中三张图片，并从“文件”的菜单转换为 JPEG" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="圈选照片中的勺子将其移除，然后套用滤镜" width="100%">
</p>

### Chrome

在 64 位 PC（amd64）上，Trasluz 从 Google 的签名软件源安装 Google Chrome，设为默认浏览器，并通过 GTK 主题赋予类似 Safari 的浅色与深色配色。它不会改动你的 Chrome 配置文件。Chrome 仍保留自己的形状和按钮，因此并不是 Safari 的复制品。ARM 上保留原有浏览器。

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome 的起始页和新标签页" width="100%">
</p>

### 截图工具栏

<kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> 打开玻璃质感的工具栏：截取矩形、任意形状、窗口或整个屏幕，录屏，取色，或复制图片中的文字。工具栏会立即关闭，结果已在剪贴板中，并保存到“图片”的截图文件夹或“视频”的录屏文件夹。

它会记住上一次的操作：打开后按 <kbd>Enter</kbd> 或 <kbd>空格</kbd> 即可重复。要用钢笔、荧光笔、直线、箭头、矩形和椭圆标注截图，请在通知中选择 *Draw on it*，或在工具栏中开启 *Draw after the snip*。是否复制和保存可在选项中设置。

如果工具栏挡住了要截取的地方，按住没有按钮的部分即可拖走；下次打开时它会回到原来的位置。也可以在选项中开启 *Hide the bar until the pointer is near*：它只留下一个小标记，指针靠近时再出现。

<p align="center">
  <img src=".github/shots/snip.gif" alt="截取一个矩形：工具栏随即关闭，通知可让你在截图上绘画，用椭圆和箭头标出勺子" width="100%">
</p>

### 液态玻璃与图标

从 GNOME 46 起，你可以在“设置 > 外观”中为窗口、程序坞、菜单和小组件开启或关闭液态玻璃。它显示的是背后的真实内容，包括其他窗口。选择“透明”或“色调”，再调整模糊程度（默认为 30）。在“图标与小组件”中选择“色调”，就能指定颜色或跟随系统强调色。Ubuntu 22.04 保留原有外观。

在“外观”中选择 **MacTahoe**，即可随浅色或深色模式切换日间和夜间壁纸。默认壁纸是 Golden Gate。日历、计算器和其他 GTK 4 窗口会立即响应玻璃效果设置。“文件”的侧边栏使用玻璃效果，文件列表仍然不透明。自行绘制背景的应用可能保持不透明。如果你没有保存过窗口大小或自定义启动器，计算器会以紧凑的基本模式打开。

安装程序还会在兼容的版本上启用 [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/)、[Space Bar](https://extensions.gnome.org/extension/5090/space-bar/)、[Vitals](https://extensions.gnome.org/extension/1460/vitals/) 和 [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/)。在工作区编号上滚动鼠标滚轮即可切换桌面。

<p align="center">
  <img src=".github/shots/glass.gif" alt="在“设置”中关闭和开启液态玻璃，程序坞图标随之变色" width="100%">
</p>

### 终端

在 Arch 上，Console 拥有 Windows Terminal 的精华功能。<kbd>F2</kbd> 重命名标签页，<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> 打开包含所有命令的面板：颜色、窗格，或同时在所有窗格中输入。按键见[使用](#使用)。

<p align="center">
  <img src=".github/shots/terminal.gif" alt="为两个标签页命名，从命令面板选择颜色，三个窗格，并在所有窗格中输入同一条命令" width="100%">
</p>

### 窗口与布局

<kbd>Super</kbd>+<kbd>Z</kbd> 提供二分、三分、四分等布局，也可以把窗口拖到两侧或角落。把窗口拖到屏幕顶端的时钟处，布局就会出现：向下移动可选择一个，直接松开则最大化。<kbd>Super</kbd>+<kbd>Tab</kbd> 把所有窗口铺开在壁纸上，最小化时窗口收进程序坞中的图标。

## 演示

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="Trasluz 的影片" width="100%"></a>
</p>

<sub>32 秒，英语配音，有声。[网站](https://eyver.top/trasluz/film/)上提供九种语言的字幕。</sub>

## 截图

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="Trasluz 桌面：Golden Gate 壁纸、小组件、透明顶栏和程序坞" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="系统菜单、控制中心，以及从浅色切换到深色" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="在设置中把桌面从浅色切换到深色" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control：所有窗口铺开在壁纸上" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="窗口收进程序坞图标，然后恢复" width="100%">
</p>

## 安装

在桌面中打开终端。

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

它会更新系统，安装 Node.js、Python、Obsidian、GitHub CLI 等工具，然后设置桌面。如果只需要桌面，请使用下面的命令。Google Chrome 来自 AUR，脚本会自行构建软件包。

</details>

<details open>
<summary><b>Ubuntu 和 Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="在终端中输入安装命令，随后显示 Trasluz 横幅" width="760">
</p>

只需输入一次密码，脚本显示横幅后自行完成。结束时电脑会在 20 秒后重启：请先保存工作，或按 <kbd>Ctrl</kbd>+<kbd>C</kbd> 稍后再重启。如果出现错误，它会说明原因并且不会重启。

首次运行时会先用 Timeshift 备份整个系统，可能需要几分钟。如果磁盘空间不足，它会提示并在没有备份的情况下继续。

</details>

<details>
<summary><b>保留你的浏览器</b></summary>

脚本还会安装 Google Chrome 并设为默认浏览器。如要保留原来的浏览器：

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>刚装好的 Debian 13</b></summary>

刚装好 Debian 13 和 GNOME？[Debian 安装后配置指南（西班牙语）](DEBIAN-ES.md) 还会配置 APT、编解码器、Flathub 和应用程序，然后运行同一个安装脚本。

</details>

## 使用

| 想要… | 这样做 |
| --- | --- |
| **截图或录屏** | <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>，按 <kbd>Enter</kbd> 重复上一次操作 |
| **查看复制过的内容** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **排列窗口** | <kbd>Super</kbd>+<kbd>Z</kbd>，或把窗口拖到两侧或角落 |
| **查看所有窗口** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **编辑照片** | 在“文件”中双击照片，或右键点击并选择“编辑” |
| **更改图片、视频或音频的格式** | 在“文件”中右键点击，选择“转换为” |
| **更改玻璃效果或图标** | “设置 > 外观”，需要 GNOME 46 或更高版本 |
| **切换浅色与深色** | 控制中心里的“深色样式”开关 |
| **移除小组件** | 右键点击它 |
| **更新** | [更新](#更新)中的命令 |
| **全部撤销** | [还原](#还原)中的命令 |

<details>
<summary><b>快捷键</b></summary>

与 Windows 11 相同。如果某个按键已用于你自己的快捷键，则保留你的设置。

| 按键 | 操作 |
|---|---|
| <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | 截图、录屏、复制文字或取色 |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | 剪贴板历史 · 窗口布局 |
| <kbd>Super</kbd>+<kbd>方向键</kbd> | 将窗口移到一侧、最大化或还原 |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | 所有窗口 · 窗口轮播 |
| <kbd>Super</kbd>+<kbd>L</kbd> | 锁定屏幕 |
| <kbd>Super</kbd>+<kbd>D</kbd> 或 <kbd>Super</kbd>+<kbd>M</kbd> | 显示桌面 |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | 文件 · 设置 · 辅助功能 |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | 运行命令 · 搜索 |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | 通知 · 快速设置 |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | 系统菜单 · 表情符号（复制到剪贴板） |
| <kbd>Super</kbd>+<kbd>1</kbd> 至 <kbd>9</kbd> | 程序坞中的应用。加 <kbd>Shift</kbd> 打开新窗口 |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | 新建桌面 · 关闭桌面 |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> 和 <kbd>→</kbd> | 切换桌面 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | 系统监视器 · 关闭窗口 |
| <kbd>Super</kbd>+<kbd>Print</kbd> | 将整个屏幕保存为文件 |

在 22.04 上，<kbd>Super</kbd>+<kbd>A</kbd>、<kbd>Super</kbd>+<kbd>X</kbd>、<kbd>Shift</kbd> 加数字以及 <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> 没有上述功能。

</details>

<details>
<summary><b>终端快捷键</b></summary>

以下快捷键适用于 Arch 上的 Console。

| 按键 | 操作 |
|---|---|
| <kbd>F2</kbd> | 重命名标签页，也可双击标签页或标题 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | 命令面板，包含以下及更多功能 |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> | 拆分窗格 · 向右 · 向下 |
| <kbd>Alt</kbd>+<kbd>方向键</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>方向键</kbd> | 切换窗格 · 调整大小 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | 复制标签页 · 关闭窗格 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | 清屏 · 全屏 |

`htop`、`btop`、`mc` 和 `dialog` 自己使用 <kbd>F2</kbd>，在其中请双击重命名。名称在标签页关闭前有效。

</details>

<details>
<summary><b>在终端中设置玻璃效果和图标</b></summary>

也可以在终端里试试透明玻璃和蓝色图标。扩展的设置定义保存在扩展目录里，运行 `gsettings` 时要用 `--schemadir` 指定位置。

```sh
dir=~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas
schema=org.gnome.shell.extensions.macos27
gsettings --schemadir "$dir" set "$schema" liquid-glass true  # true, false
gsettings --schemadir "$dir" set "$schema" glass-style clear  # clear, tinted
gsettings --schemadir "$dir" set "$schema" glass-blur 30      # 0–100
gsettings --schemadir "$dir" set "$schema" icon-style tinted  # default, dark, clear, tinted
gsettings --schemadir "$dir" set "$schema" icon-tint blue     # accent, blue, teal, green, yellow, orange, red, pink, purple, slate
```

</details>

<details>
<summary><b>主题的其他选项</b></summary>

[MacTahoe 主题](https://github.com/vinceliuice/MacTahoe-gtk-theme)的部分选项互相排斥，默认以视频为准。要选择其他选项，请加在 `-s --` 之后：

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| 选项 | 结果 |
|---|---|
| `--shell -i apple` | “活动”按钮的图标：`apple`、`ubuntu`、`tux`、`gnome`、`debian` 等 |
| `--shell -h bigger` | 顶栏高度：`smaller` 或 `bigger` |
| `--shell -sf` | 顶栏和菜单使用更小的文字 |
| `--shell -ns` | 菜单不带阴影 |
| `--round` | 最大化的窗口保留圆角 |
| `--darker` | 更深的深色变体 |
| `-f` | 固定的强调色 |
| `-HD` | 适合高清屏幕的尺寸 |

</details>

### 你的手机

1. 在手机上安装 KDE Connect，连接到与电脑相同的网络并打开它。
2. 选择这台电脑并请求配对。
3. 确认两边显示的密钥相同后，在电脑上接受。

你复制的所有内容都会共享，包括密码。如不需要，请在顶栏快速设置中的 GSConnect 设置里关闭剪贴板。如果电脑上已安装 KDE Connect，则会保留它，不安装此功能。

## 更新

以下命令会获取最新的主题、图标和扩展，以及 Trasluz 的新功能：

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

有新版本时，桌面会弹出通知并提供更新。它每天最多检查一次本仓库的一个公开文件，不会发送任何关于你的信息。要关闭通知：

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

它会保留你的更改：设置、颜色、程序坞、你关闭或移除的快捷键、模板和扩展、主题选项以及 Firefox 首选项。它不会重新安装你已卸载的 Chrome，也不会更改默认浏览器。如果你安装 Trasluz 时它还不带 Chrome，更新不会补装：请运行安装命令，它会把一切恢复到初次安装时的状态。

### 从 Bisel 迁移

Bisel 现已更名为 Trasluz。运行上面的更新命令即可：它会把你的 `~/.bisel` 文件夹改为 `~/.trasluz`，并把 Bisel 留下的内容（扩展、Notes、Photos 和程序坞）换成新名称，让更新和还原仍能找到它们。什么都不会丢失。

如果两个文件夹都已存在，它会提示你，并且两个都不动：请自行合并。

## 兼容性

项目自带测试：在干净容器中安装以下 Ubuntu 和 Debian 版本，启动真实的 GNOME Shell 并检查扩展；测试会在每个 pull request 上运行，也可以在 [GitHub Actions](.github/workflows/test.yml) 中手动启动。登录界面、锁屏和 Debian 桌面在[虚拟机](.github/workflows/iso-vm.yml)中测试。点击链接即可直接下载官方镜像（64 位 PC）：

| 系统 | GNOME | 结果 | 下载 |
|---|---|---|---|
| Arch Linux | 51 | 全部功能 | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | 没有桌面小组件、所有应用的圆角窗口、右侧时钟、系统菜单、应用菜单、调度中心效果、右上角音量和自带样式的锁屏。截图工具栏使用 GNOME 自带的，剪贴板只保存文字并需按 <kbd>Ctrl</kbd>+<kbd>V</kbd> 粘贴，滚轮滚动仅限浏览器 | [ISO，4.8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | 除应用菜单以及“文件”菜单中发送到手机的选项外的全部功能 | [ISO，6.3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | 全部功能。Canonical 已停止更新此版本 | [ISO，5.7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | 全部功能 | [ISO，6.5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | 全部功能 | [ISO，6.6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | 全部功能 | [ISO，0.8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian 最轻巧，官方镜像在安装过程中下载其余部分。安装时请将 root 密码留空，这样你的用户才能使用 `sudo`，选择 GNOME，并在运行上面的命令之前执行 `sudo apt install curl`。

需要 GNOME 桌面。在 Kubuntu、Xubuntu 或 Ubuntu Server 上，脚本会直接停止，不做任何更改。

应用菜单由应用的键盘快捷键生成。在 Ubuntu 22.04 和 24.04 以及 Debian 13 上，已打开的应用需要关闭后重新打开才会在浅色与深色之间切换。

## 还原

更改设置之前，脚本会把全部设置保存到 `~/.trasluz/system/backup-<日期>`，同时保存 GTK 4 文件夹、Flatpak 权限以及每个 Firefox 配置的 `user.js` 和 `chrome`。要还原最早的备份（首次安装之前的设置），请关闭 Firefox 并运行：

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Trasluz 在主文件夹中添加的内容都放在一个隐藏文件夹 `~/.trasluz` 里；GNOME 需要在其他位置读取时，那里是一个链接。只能留在原处的内容不会移动：浏览器配置、Flatpak 权限、文档模板、字体，以及装有 snap 时的图标。还原时会删除该文件夹及其链接，你的笔记、原始照片和已保存的设置会移到 `~/.local/share`。

之前的默认浏览器、文本编辑器和图片查看器会恢复；Chrome 及其数据和 VLC 仍保留。

它也会恢复 Arch、Ubuntu 或 Debian 的登录界面，并移除 Notes（但保留你写下的内容）、仍为空白的模板，以及为手机在防火墙中打开的端口。然后注销并重新登录。扩展、主题、图标和软件包仍留在磁盘上，但不再使用。

登录界面由整台电脑共用，因此其他用户也会看到。在 Ubuntu 22.04 和 24.04 上，它与桌面共用样式，因此其他用户的顶栏和菜单也会改变。Ubuntu 更新自带主题后，登录界面会恢复原样：运行更新命令即可重新应用。

在 Debian 13 上，系统更新后仍会保留该样式。GNOME 更新后，请运行更新命令，用新文件重建登录界面。

在 Arch 上不会修改 GNOME 的任何文件：样式只叠加在该界面上，每次更新 GNOME Shell 后都会自动重新生成。

### 整个系统

如果桌面无法启动，或者你希望软件包也恢复原状，可以还原首次安装之前的备份。`/home` 中的文件会保持现状。在终端中，或按 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd> 打开文本控制台，运行：

```sh
sudo timeshift --restore
```

选择名为“Before Golden Gate”的备份，并接受默认选项。要删除备份并释放空间：`sudo timeshift --delete-all`。

## 从源码构建

安装 Trasluz 不需要这一步：安装程序会下载已编译好的程序。Notes、Photos、滚动功能以及“文件”和“设置”的组件用 Rust 编写，其余部分是 GNOME Shell 的 JavaScript、CSS 和 Bash。

在 Ubuntu 22.04 或更高版本上，使用 [Rust 工具链](https://rustup.rs/)：

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

程序位于 `target/release/`。发布版本使用的完整构建脚本是 [`test/build.sh`](test/build.sh)。

## 说明

- 这只是相似，并非 macOS。菜单、窗口和应用仍是 GNOME 的。
- Google Chrome 需要 amd64。在 Arch 上它来自 AUR。
- Notes、Photos 及其在“文件”中的菜单项提供英语、西班牙语和中文界面。
- 图片来自自动测试，未在实体硬件上测试。

## 参与贡献

桌面上有什么显示不对？请[提交 issue](https://github.com/eyverode/trasluz/issues)，并注明你的系统、GNOME 版本，附上截图。欢迎提交 pull request。具体方法见 [Contributing](CONTRIBUTING.md)（英文）。如要报告安全漏洞，请按照[安全政策](SECURITY.md)私下提交，切勿公开发 issue。

## 许可证

Trasluz 采用 [MIT](LICENSE) 许可证。[`ports/`](ports/gnome-51) 中针对 GNOME 51 的改动沿用其扩展的 [GPL-3.0](ports/LICENSE)，其他部分的许可证见 [NOTICE.txt](NOTICE.txt)。

## 致谢

外观由其他作者完成，脚本运行时从他们各自的页面下载：akkva 的 Firefox 主题 [GWfox-T](https://github.com/akkva/GWfox-T)（MPL-2.0，附[我们为 Linux 添加的部分](firefox/linux.css)），Juwan-Hwang 整理的 [macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors)（图形归 Apple 所有），vinceliuice 的 [MacTahoe 主题](https://github.com/vinceliuice/MacTahoe-gtk-theme)和[图标](https://github.com/vinceliuice/MacTahoe-icon-theme)，[ljmng7](https://github.com/ljmng7/macOS27-system-icons)（图层，你的电脑用它绘制深色图标）和 [zagnut531](https://github.com/zagnut531/macOS-27-Icons)（浅色图标）整理的 macOS 27 图标（图形归 Apple 所有），lgarron 的 [folderify](https://github.com/lgarron/folderify) 中的文件夹，icedman 的 [Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) 和 [Search Light](https://github.com/icedman/search-light)（附 nilaymallikk、smolpupperino、juanresendiz813 和 HackerShohag 的 [GNOME 51 改动](ports/gnome-51)，与两个扩展同样采用 [GPL-3.0](ports/LICENSE)），dsheeler 的 [Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab)，Arnis K 的 [Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) 和 [Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/)，Unmade 的 [Global Menu](https://github.com/Unmade760/orbit-global-menu)，Tudmotu 的 [Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator)，domferr 的 [Tiling Shell](https://github.com/domferr/tilingshell)，flexagoon 的 [Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners)，Andy Holmes 的 [GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect)，Linux Mint 的 [Timeshift](https://github.com/linuxmint/timeshift)，Notes 的界面来自 [NotesCTL](https://github.com/viticci/notesctl)，以及各扩展的作者。更新通知、随壁纸变化的顶栏以及 Iridescence 的灵感来自 lestercorderomurillo 的 [macOS Golden Gate for KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde)；未使用其代码或图像。San Francisco 是 Apple 的字体，有其自身的许可；本仓库不包含该字体。本项目与 Apple 和 Canonical 无关。

Google Chrome 是 Google 的软件，适用其自身条款。

macOS 是 Apple Inc. 的商标。本项目与 Apple 无关，也未获其认可。

## Star 历史

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Star 历史" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
