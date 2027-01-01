<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>Your wallpaper shows through everything.</strong></p>
  <p>The look of macOS 27 Golden Gate for GNOME on Arch, Ubuntu and Debian: desktop, Notes, Chrome and the everyday shortcuts.</p>
  <p><sub>Formerly Bisel. <a href="#coming-from-bisel">What changes for you.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="Latest release"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="Downloads"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="Platforms">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="License: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">Website</a> ·
    <a href="https://eyver.top/trasluz/#film">Watch the film</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#features">Features</a> ·
    <a href="#usage">Usage</a> ·
    <a href="#compatibility">Compatibility</a> ·
    <a href="#go-back">Go back</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">Issues</a>
  </p>

  <p><sub>English · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. Your wallpaper shows through everything: the look of macOS for Arch, Ubuntu and Debian" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Why Trasluz

Making GNOME look like a Mac by hand means gathering a theme, icons, pointers, fonts and many extensions, each from its own page and for its own version of GNOME. Here it is one line, and another one puts everything back.

| | Trasluz | By hand |
| --- | --- | --- |
| Install | **One line in the terminal** | Theme, icons, pointers, fonts and every extension, one by one |
| Your version of GNOME | **It picks what works from 42 to 51** | You check each extension |
| Update | **One line, and it keeps what you changed** | Each part on its own |
| Go back | **One line, to the settings from before** | What you remembered to save |
| Notes, photo editor and snipping bar | **Included** | Not part of a theme |
| Choosing each part | Theme options, and what you remove stays removed | **Whatever you like** |

<sub>The installer also copies the whole system with Timeshift the first time, if the disk has room. What each system gets is in [Compatibility](#compatibility).</sub>

## Table of contents

- [Why Trasluz](#why-trasluz)
- [Features](#features)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Update](#update)
- [Compatibility](#compatibility)
- [Go back](#go-back)
- [Building from source](#building-from-source)
- [Notes and limits](#notes-and-limits)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)
- [Star History](#star-history)

## Features

| Part | What you get |
|---|---|
| Look | MacTahoe theme for the shell and GTK, the icons and folders of macOS 27, light and dark, the pointers of macOS 27, SF Pro and SF Mono, and a blue accent. Light and dark follow the Dark Style switch and blend over the whole screen |
| Wallpaper | Two of our own, Golden Gate and Iridescence, each light and dark |
| Firefox | The rounded toolbar, tabs and menus of macOS 27, with the three window buttons on the left |
| Top bar | System menu and the menus of the application on the left, clock and notifications on the right, glass menus. Its text turns black over a light wallpaper |
| Control Center | Quick settings arranged like the Control Center of macOS. Each switch is one pill, all of it blue while it is on: its arrow opens the menu, and the rest turns it on or off |
| Dock | Animated, with Files, Notes, Chrome, Terminal, Downloads, Trash and the grid of applications |
| Widgets | Calendar, clock, battery and weather on the desktop, which turn into glass while you work in a window. The weather appears when GNOME Weather has a city. Drag them on the main screen: each one takes the nearest place of a grid and stays there. A right click removes one |
| Desktop icons | The files of your Desktop folder and your drives, from the top right. Hold the button and drag to select several. On Arch the installer adds the extension that shows them |
| Applications | Files, Settings, System Monitor and the other GTK 4 windows with the shapes and colours of macOS 27 and a translucent sidebar, light and dark. Every dialog, of the applications and of the system, is a sheet of glass with capsules: the main answer in blue and the one that deletes in red. The preferences of the terminal have a slider for its opacity. VLC is installed too |
| Windows | Buttons on the left, also in Telegram, which draws its own title bar, rounded corners in every application, lamp effect when minimizing, Mission Control, a carousel of windows with <kbd>Alt</kbd>+<kbd>Tab</kbd>, search with <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Space</kbd> |
| Lock screen | From GNOME 46, <kbd>Super</kbd>+<kbd>L</kbd> shows the date and time at the top, and your picture and the password at the bottom, over your wallpaper. GNOME still asks for the password: neither it nor the time before locking changes |
| Terminal | On Arch, Console gets the best of Windows Terminal: tabs with a name and a colour, panes, a command palette, one keyboard for all the panes, and closed tabs that come back. |
| Extras | Clipboard history, window layouts, a link with your phone, scrolling with the wheel button, new documents from Files |
| Also themed | Login screen, Flatpak applications, the terminal, volume in the top right corner; the space bar previews a file. Every variant of the theme is in Tweaks |

### Notes

A notes app of its own, restyled after the Notes of macOS. It opens where you left it, even after a crash, and never asks to save. Folders, tags, checklists, tables, pictures, drawing with pen, pencil, marker and eraser, search, and `.txt` files, which open in it instead of the text editor of the system. Drag any empty place outside the note to move the window. Everything stays on your computer.

<p align="center">
  <img src=".github/shots/notes.gif" alt="Writing two notes, each one in its tab" width="100%">
</p>

### Photos

Pictures (JPEG, PNG, WebP, BMP and TIFF) open in Photos with a double click. To use another viewer, choose it in *Open With…* in Files: updates respect it. GIFs keep opening in the viewer that you had, because Photos shows only their first frame.

In Photos you can crop, straighten and rotate it, adjust its light and colour, add a filter, draw on it, remove objects, blur or change the background, or add a light. Removing objects, the background and the lights use AI models that run on your computer: the first time, it asks before downloading them and says how big they are. Your pictures never leave it. *Revert* brings back the original after saving.

*Format* saves it as JPEG, PNG, WebP, TIFF or BMP, next to the original, which stays as it is. In Files, *Convert to* does the same without opening anything, with several files at once, and also with videos (MP4, MOV, MKV, WebM, or only their sound as MP3) and with sounds (MP3, M4A, WAV, FLAC, OGG). A video that already fits in the new format is copied without losing quality, which takes seconds; the others are encoded again, with a bar and a button to cancel. Files with transparent parts get a white background in JPEG and BMP, and of an animated picture only its first frame is converted.

<p align="center">
  <img src=".github/shots/convert.gif" alt="Choosing three pictures and converting them to JPEG from the menu of Files" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="Circling the spoon in a picture to remove it, then a filter" width="100%">
</p>

### Chrome

On 64-bit PCs (amd64), Trasluz installs Google Chrome from Google's signed repository, makes it the default browser and gives it Safari-like colours through the GTK theme, light and dark. It does not touch your Chrome profiles. Chrome keeps its own shapes and buttons, so it will not be a copy of Safari. On ARM it keeps your browser.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome with the start page and a new tab" width="100%">
</p>

### Snipping bar

<kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> opens a glass bar: snip a rectangle, a freeform, a window or the screen, record, pick a colour or copy the text of an image. The bar closes at once and leaves the result in the clipboard and in *Pictures/Screenshots* or *Videos/Recordings*.

It remembers the last thing you did: open it and press <kbd>Enter</kbd> or <kbd>Space</kbd> to do it again. To mark a snip with the pen, the highlighter, lines, arrows, rectangles and ellipses, choose *Draw on it* in the notice, or turn on *Draw after the snip* in the bar. The options say whether it copies and saves.

If the bar covers what you want to snip, drag it by any part without buttons; the next time it opens in its usual place. Or turn on *Hide the bar until the pointer is near* in its options: it leaves a small handle and comes back when you approach it.

<p align="center">
  <img src=".github/shots/snip.gif" alt="Snipping a rectangle: the bar closes, the notice offers to draw on it, and an ellipse and an arrow mark the spoon" width="100%">
</p>

### Liquid Glass and icons

On GNOME 46 and later, open *Settings > Appearance* to turn Liquid Glass on or off for windows, the dock, menus and widgets. It shows what is really behind, other windows too. Choose *Clear* or *Tinted* and adjust the blur (30 by default). Under *Icons and Widgets*, choose *Tinted* to pick a colour or follow the system accent. Ubuntu 22.04 keeps its current look.

In *Appearance*, choose **MacTahoe** for the paired day and night wallpapers. The default is Golden Gate. Calendar, Calculator and other GTK 4 windows follow the glass settings while open. Files keeps the file list opaque and uses glass in the sidebar. Applications that draw their own backgrounds may stay opaque. The Calculator launcher uses a compact basic window unless you already saved a size or a custom launcher.

The installer also enables [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/) and [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/) on supported versions. Scroll over the workspace numbers to switch desktops.

<p align="center">
  <img src=".github/shots/glass.gif" alt="Liquid Glass off and on in Settings, and the icons of the dock changing colour" width="100%">
</p>

### Terminal

On Arch, Console gets the best of Windows Terminal. <kbd>F2</kbd> renames the tab and <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> opens a palette with every command: colours, panes, or typing in all the panes at once. The keys are in [Usage](#usage).

<p align="center">
  <img src=".github/shots/terminal.gif" alt="Naming two tabs, a colour from the palette, three panes, and one command typed in all of them" width="100%">
</p>

### Windows and layouts

<kbd>Super</kbd>+<kbd>Z</kbd> offers halves, thirds, quarters and more; you can also drag a window to a side or a corner. Drag it to the top edge, over the clock, and the layouts appear there: go down to choose one, or let go to maximize. <kbd>Super</kbd>+<kbd>Tab</kbd> spreads all the windows over the wallpaper, and they minimize into their icon in the dock.

## Demo

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="The film of Trasluz" width="100%"></a>
</p>

<sub>32 seconds, in English, with sound. On [the website](https://eyver.top/trasluz/film/) it has subtitles in nine languages.</sub>

## Screenshots

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="The desktop with Trasluz: Golden Gate wallpaper, widgets, clear top bar and dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="The system menu, the Control Center and the change from light to dark" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="Settings changing the desktop from light to dark" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control: all the windows spread over the wallpaper" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="A window folding into its icon in the dock, and coming back" width="100%">
</p>

## Installation

Open a terminal in your desktop.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

It updates the system, installs Node.js, Python, Obsidian, GitHub CLI and other tools, and then sets up the desktop. For the desktop alone, use the line below. Google Chrome comes from the AUR, and the script builds its package itself.

</details>

<details open>
<summary><b>Ubuntu and Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="The install line typed in the terminal, and the banner of Trasluz" width="760">
</p>

It asks for your password once, shows its banner and works on its own. At the end the computer restarts after 20 seconds: save your work first, or press <kbd>Ctrl</kbd>+<kbd>C</kbd> to restart later. If something fails, it says what and does not restart.

The first time, it copies the whole system with Timeshift, which can take several minutes. If the disk has no room, it says so and goes on without the copy.

</details>

<details>
<summary><b>Keeping your browser</b></summary>

It also installs Google Chrome and makes it your default browser. To keep yours:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>A fresh Debian 13</b></summary>

On a fresh Debian 13 with GNOME, the [Debian setup guide (Spanish)](DEBIAN-ES.md) also prepares APT, codecs, Flathub and applications, and then runs this same installer.

</details>

## Usage

| To… | Do this |
| --- | --- |
| **Snip or record the screen** | <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>, and <kbd>Enter</kbd> to repeat the last one |
| **See what you copied** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **Arrange a window** | <kbd>Super</kbd>+<kbd>Z</kbd>, or drag it to a side or a corner |
| **See all the windows** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **Edit a photo** | Double-click it in Files, or right-click it and choose *Edit* |
| **Change the format of pictures, videos or sounds** | Right-click them in Files and choose *Convert to* |
| **Change the glass or the icons** | *Settings > Appearance*, from GNOME 46 |
| **Change between light and dark** | The Dark Style switch in the Control Center |
| **Remove a widget** | Right-click it |
| **Update** | The line in [Update](#update) |
| **Undo everything** | The line in [Go back](#go-back) |

<details>
<summary><b>Shortcuts</b></summary>

The ones of Windows 11. A key you already use for a shortcut of your own stays yours.

| Keys | Action |
|---|---|
| <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | Snip, record, copy text or pick a colour |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | Clipboard history · window layouts |
| <kbd>Super</kbd>+<kbd>arrows</kbd> | Move the window to a side, maximize it or put it back |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | All the windows · carousel of windows |
| <kbd>Super</kbd>+<kbd>L</kbd> | Lock the screen |
| <kbd>Super</kbd>+<kbd>D</kbd> or <kbd>Super</kbd>+<kbd>M</kbd> | Show the desktop |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | Files · Settings · Accessibility |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | Run a command · search |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | Notifications · quick settings |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | System menu · emoji, which are copied |
| <kbd>Super</kbd>+<kbd>1</kbd> to <kbd>9</kbd> | Application of the dock. With <kbd>Shift</kbd>, a new window of it |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | New desktop · close it |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> and <kbd>→</kbd> | Change desktop |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | System Monitor · close the window |
| <kbd>Super</kbd>+<kbd>Print</kbd> | The whole screen in a file |

On 22.04, <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, <kbd>Shift</kbd> with a number and <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> do not have these actions.

</details>

<details>
<summary><b>Terminal shortcuts</b></summary>

These work in Console, on Arch.

| Keys | Action |
|---|---|
| <kbd>F2</kbd> | Rename the tab, also with a double click on it or on the title |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Command palette, with everything below and more |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> | Split the pane · to the right · down |
| <kbd>Alt</kbd>+<kbd>arrows</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>arrows</kbd> | Go to another pane · resize it |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | Duplicate the tab · close the pane |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | Clear · full screen |

In `htop`, `btop`, `mc` and `dialog`, which use <kbd>F2</kbd> themselves, rename with a double click. A name lasts as long as its tab.

</details>

<details>
<summary><b>Glass and icons from a terminal</b></summary>

You can also try clear glass and blue icons from a terminal. The schema comes with the extension, so `gsettings` needs its folder.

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
<summary><b>Theme options</b></summary>

Some options of the [MacTahoe theme](https://github.com/vinceliuice/MacTahoe-gtk-theme) exclude each other, so the video decides. To choose another, add it after `-s --`:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| Option | Result |
|---|---|
| `--shell -i apple` | Icon in the Activities button: `apple`, `ubuntu`, `tux`, `gnome`, `debian`... |
| `--shell -h bigger` | Height of the top bar: `smaller` or `bigger` |
| `--shell -sf` | Smaller text in the top bar and menus |
| `--shell -ns` | Menus without shadow |
| `--round` | Maximized windows keep their round corners |
| `--darker` | Darker dark variants |
| `-f` | Fixed accent colour |
| `-HD` | Sizes for high definition screens |

</details>

### Your phone

1. Install KDE Connect on the phone, connect it to the same network as the computer and open it.
2. Choose this computer and tap *Request pairing*.
3. Accept on the computer, after checking that both show the same key.

Everything you copy is shared, passwords included. To avoid it, turn the clipboard off in *Mobile Settings*, in the quick settings of the top bar. If you had KDE Connect on the computer, it stays and this is not installed.

## Update

This line brings the latest theme, icons and extensions, and what is new in Trasluz:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

When there is a new version, a notice offers to run it. The desktop looks for it once a day at most, in a public file of this repository, and sends nothing about you. To turn the notice off:

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

It keeps what you changed: settings, colours, the dock, shortcuts, templates and extensions you turned off or removed, your theme options and your Firefox preferences. It does not reinstall a Chrome you removed or change your default browser. If you installed Trasluz before it brought Chrome, the update does not add it: run the install line, which sets everything as on the first day.

### Coming from Bisel

Bisel is now Trasluz. Run the update line above: it turns your `~/.bisel` folder into `~/.trasluz` and gives what Bisel left (the extensions, Notes, Photos and your dock) its new names, so that updating and going back still find it. Nothing is lost.

If you already have both folders, it says so and touches neither of them: join them yourself.

## Compatibility

The project has tests that install these versions of Ubuntu and Debian in a clean container, start a real GNOME Shell and check the extensions; they run on pull requests and can be started by hand in [GitHub Actions](.github/workflows/test.yml). The login and lock screens and the desktop of Debian run in [virtual machines](.github/workflows/iso-vm.yml). The links download the official image (64-bit PC) directly:

| System | GNOME | Result | Download |
|---|---|---|---|
| Arch Linux | 51 | Everything | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | No desktop widgets, rounded corners in every application, clock on the right, system menu, application menus, Mission Control, volume in the corner or lock screen of its own. The snipping bar is the one of GNOME, the clipboard only keeps text, which you paste with <kbd>Ctrl</kbd>+<kbd>V</kbd>, and the wheel scrolls only in browsers | [ISO, 4.8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | Everything but the application menus and, in Files, *Send to phone* | [ISO, 6.3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | Everything. Canonical no longer updates this version | [ISO, 5.7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | Everything | [ISO, 6.5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | Everything | [ISO, 6.6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | Everything | [ISO, 0.8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian is the lightest one: its official image downloads the rest while it installs. Leave the root password empty in the installer, so that your user can use `sudo`, choose GNOME, and before the line above run `sudo apt install curl`.

It needs the GNOME desktop. On Kubuntu, Xubuntu or Ubuntu Server it stops without changing anything.

The menus of an application come from its keyboard shortcuts, and on Ubuntu 22.04 and 24.04 and on Debian 13 an application that is already open changes between light and dark when you close it and open it again.

## Go back

Before it changes a setting, it saves all of them in `~/.trasluz/system/backup-<date>`, along with your GTK 4 folder, your Flatpak permissions and the `user.js` and `chrome` of each Firefox profile. To restore the oldest copy, the one from before the first install, close Firefox and run:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Everything Trasluz adds to your home is in one hidden folder, `~/.trasluz`; where GNOME needs it in another place there is a link. Files that only work in their own place stay there: browser profiles, Flatpak permissions, your document templates, the fonts and, where snaps are installed, the icons. Going back removes the folder and its links. Your notes, your original photos and the saved settings go to `~/.local/share`.

Your previous default browser, text editor and picture viewer come back; Chrome with its data and VLC stay installed.

It also puts back the login screen of Arch, Ubuntu or Debian and removes Notes, but not what you wrote in it, the templates that are still empty and the ports that it opened in the firewall for the phone. Then log out and back in. The extensions, themes, icons and packages stay on the disk, unused.

The login screen is one for the whole computer, so the other users see it too. On Ubuntu 22.04 and 24.04 it shares its style with the desktop, so their top bar and menus change as well. When Ubuntu updates its own theme, that screen goes back to normal: run the update line to theme it.

On Debian 13 it stays themed after an update. When GNOME itself is updated, run the update line to rebuild that screen with its new files.

On Arch no file of GNOME is changed: the style is laid over it, only in that screen, and it is made again on its own each time GNOME Shell is updated.

### The whole system

If the desktop does not start, or you want the packages back as they were too, go back to the copy made before the first install. Your files in `/home` stay as they are now. In a terminal, or in the text console that <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd> opens, run:

```sh
sudo timeshift --restore
```

Choose the copy called "Before Golden Gate" and accept the options it proposes. To delete the copies and free their space: `sudo timeshift --delete-all`.

## Building from source

You do not need this to install Trasluz: the installer downloads its programs already compiled. Notes, Photos, the scrolling and the pieces for Files and Settings are written in Rust; the rest is JavaScript for GNOME Shell, CSS and Bash.

On Ubuntu 22.04 or later, with the [Rust toolchain](https://rustup.rs/):

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

The programs are in `target/release/`. The complete build, the one of the releases, is [`test/build.sh`](test/build.sh).

## Notes and limits

- It is a likeness, not macOS. Menus, windows and applications are still those of GNOME.
- Google Chrome needs amd64. On Arch it comes from the AUR.
- Notes, Photos and their entries in Files are in English, Spanish and Chinese.
- The pictures come from the automatic tests. Physical hardware has not been tested.

## Contributing

Something looks wrong on your desktop? [Open an issue](https://github.com/eyverode/trasluz/issues) with your system, your version of GNOME and a picture. Pull requests are welcome. How to do it is in [Contributing](CONTRIBUTING.md). To report a vulnerability, follow the [security policy](SECURITY.md): in private, never in an issue.

## License

Trasluz is licensed under [MIT](LICENSE). The changes for GNOME 51 in [`ports/`](ports/gnome-51) keep the [GPL-3.0](ports/LICENSE) of their extensions, and the licences of the other parts are in [NOTICE.txt](NOTICE.txt).

## Acknowledgements

The look is the work of others, downloaded from their own pages when you run the script: [GWfox-T](https://github.com/akkva/GWfox-T) by akkva for Firefox (MPL-2.0, with [our addition for Linux](firefox/linux.css)), the [macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors) gathered by Juwan-Hwang, whose drawing is Apple's, [MacTahoe theme](https://github.com/vinceliuice/MacTahoe-gtk-theme) and [icons](https://github.com/vinceliuice/MacTahoe-icon-theme) by vinceliuice, the icons of macOS 27 gathered by [ljmng7](https://github.com/ljmng7/macOS27-system-icons) (their layers, from which your computer draws the dark ones) and [zagnut531](https://github.com/zagnut531/macOS-27-Icons) (the light ones), whose drawing is Apple's, the folder of [folderify](https://github.com/lgarron/folderify) by lgarron, [Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) and [Search Light](https://github.com/icedman/search-light) by icedman, with [changes for GNOME 51](ports/gnome-51) by nilaymallikk, smolpupperino, juanresendiz813 and HackerShohag, under the [GPL-3.0](ports/LICENSE) as both extensions, [Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab) by dsheeler, [Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) and [Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/) by Arnis K, [Global Menu](https://github.com/Unmade760/orbit-global-menu) by Unmade, [Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator) by Tudmotu, [Tiling Shell](https://github.com/domferr/tilingshell) by domferr, [Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners) by flexagoon, [GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect) by Andy Holmes, [Timeshift](https://github.com/linuxmint/timeshift) by Linux Mint, the interface of Notes, from [NotesCTL](https://github.com/viticci/notesctl), and the authors of each extension. The update notice, the bar that adapts to the wallpaper and the Iridescence idea come from seeing [macOS Golden Gate for KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde) by lestercorderomurillo; no code or art was taken from it. San Francisco is Apple's font and has its own licence; this repository does not include it. Not affiliated with Apple or Canonical.

Google Chrome is Google's software, under its own terms.

macOS is a trademark of Apple Inc. This project is not affiliated with or endorsed by Apple.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
