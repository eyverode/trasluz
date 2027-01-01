<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>어디서나 배경화면이 비칩니다.</strong></p>
  <p>Arch, Ubuntu, Debian의 GNOME에 macOS 27 Golden Gate의 모습을 입힙니다. 데스크톱, Notes, Chrome, 매일 쓰는 단축키까지.</p>
  <p><sub>이전 이름은 Bisel입니다. <a href="#bisel을-쓰셨다면">달라지는 점을 확인하세요.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="최신 릴리스"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="다운로드"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="지원 환경">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="라이선스: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">웹사이트</a> ·
    <a href="https://eyver.top/trasluz/#film">소개 영상 보기</a> ·
    <a href="#설치">설치</a> ·
    <a href="#기능">기능</a> ·
    <a href="#사용법">사용법</a> ·
    <a href="#호환성">호환성</a> ·
    <a href="#되돌리기">되돌리기</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">문제 신고</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · 한국어 · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. 어디서나 배경화면이 비치는, Arch·Ubuntu·Debian용 macOS 스타일 데스크톱" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Trasluz를 쓰는 이유

GNOME을 손수 Mac처럼 꾸미려면 테마, 아이콘, 포인터, 글꼴, 여러 확장 기능을 각자의 페이지에서 내 GNOME 버전에 맞는 것으로 일일이 모아야 합니다. 여기서는 한 줄이면 되고, 또 한 줄이면 모두 원래대로 돌아옵니다.

| | Trasluz | 직접 설정 |
| --- | --- | --- |
| 설치 | **터미널에 한 줄** | 테마, 아이콘, 포인터, 글꼴, 확장 기능을 하나씩 |
| 내 GNOME 버전 | **42부터 51까지 작동하는 것을 알아서 선택** | 확장 기능마다 직접 확인 |
| 업데이트 | **한 줄이면 되고, 바꾼 설정은 그대로** | 구성 요소마다 따로 |
| 되돌리기 | **한 줄이면 이전 설정으로** | 잊지 않고 저장해 둔 것만 |
| 메모, 사진 편집기, 캡처 막대 | **포함** | 테마에는 없음 |
| 구성 요소 직접 고르기 | 테마 옵션 제공, 지운 것은 다시 설치하지 않음 | **무엇이든 자유롭게** |

<sub>처음 설치할 때 디스크에 공간이 있으면 Timeshift로 시스템 전체도 복사해 둡니다. 시스템별로 제공되는 기능은[호환성](#호환성) 항목에 있습니다.</sub>

## 목차

- [Trasluz를 쓰는 이유](#trasluz를-쓰는-이유)
- [기능](#기능)
- [데모](#데모)
- [스크린샷](#스크린샷)
- [설치](#설치)
- [사용법](#사용법)
- [업데이트](#업데이트)
- [호환성](#호환성)
- [되돌리기](#되돌리기)
- [소스에서 빌드](#소스에서-빌드)
- [참고 사항](#참고-사항)
- [기여하기](#기여하기)
- [라이선스](#라이선스)
- [감사의 말](#감사의-말)
- [스타 기록](#스타-기록)

## 기능

| 구성 요소 | 제공되는 것 |
|---|---|
| 모양 | 셸과 GTK용 MacTahoe 테마, macOS 27의 밝은·어두운 아이콘과 폴더, macOS 27 포인터, SF Pro와 SF Mono, 파란색 강조색. 밝은 모드와 어두운 모드는 '다크 스타일' 스위치를 따르며 화면 전체가 부드럽게 전환됩니다 |
| 배경화면 | 직접 만든 Golden Gate와 Iridescence, 각각 밝은 버전과 어두운 버전 |
| Firefox | macOS 27의 둥근 도구 막대, 탭, 메뉴. 창 버튼 세 개는 왼쪽 |
| 상단 막대 | 왼쪽에는 시스템 메뉴와 앱 메뉴, 오른쪽에는 시계와 알림, 유리 느낌의 메뉴. 밝은 배경화면에서는 글자가 검게 바뀝니다 |
| 제어 센터 | 빠른 설정을 macOS 제어 센터처럼 배치합니다. 각 스위치는 하나의 알약 모양이며 켜져 있으면 전체가 파란색입니다. 화살표를 누르면 메뉴가 열리고 나머지 부분을 누르면 켜고 꺼집니다 |
| Dock | 애니메이션 지원. 파일, Notes, Chrome, 터미널, 다운로드, 휴지통, 앱 그리드 |
| 위젯 | 바탕화면의 달력, 시계, 배터리, 날씨. 창에서 작업하는 동안에는 유리처럼 바뀝니다. 날씨는 GNOME 날씨 앱에 도시를 등록하면 나타납니다. 주 화면에서 끌면 가장 가까운 격자 위치에 자리를 잡고 그대로 남습니다. 오른쪽 클릭으로 제거합니다 |
| 바탕화면 아이콘 | 바탕화면 폴더의 파일과 드라이브를 오른쪽 위부터 표시합니다. 버튼을 누른 채 끌면 여러 개를 선택할 수 있습니다. Arch에서는 설치 스크립트가 이를 표시하는 확장 기능을 추가합니다 |
| 앱 | 파일, 설정, 시스템 감시 등 GTK 4 창에 macOS 27의 모양과 색, 반투명 사이드바를 적용하며 밝은 모드와 어두운 모드를 모두 지원합니다. 앱과 시스템의 모든 대화 상자는 알약 모양 버튼이 있는 유리 패널입니다. 주요 선택은 파란색, 삭제는 빨간색입니다. 터미널 환경설정에는 불투명도 슬라이더가 있습니다. VLC도 함께 설치됩니다 |
| 창 | 버튼은 왼쪽(제목 표시줄을 직접 그리는 Telegram 포함), 모든 앱의 둥근 모서리, 최소화할 때의 요술램프 효과, Mission Control, <kbd>Alt</kbd>+<kbd>Tab</kbd> 창 캐러셀, <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Space</kbd> 검색 |
| 잠금 화면 | GNOME 46부터는 <kbd>Super</kbd>+<kbd>L</kbd>을 누르면 배경화면 위쪽에 날짜와 시간, 아래쪽에 사용자 사진과 암호 입력란이 나타납니다. 암호는 여전히 GNOME이 확인하며, 암호와 잠금까지의 시간은 바뀌지 않습니다 |
| 터미널 | Arch에서는 Console에 Windows Terminal의 장점이 더해집니다. 이름과 색을 지정하는 탭, 창 분할, 명령 팔레트, 모든 분할 창 동시 입력, 닫은 탭 다시 열기. |
| 기타 | 클립보드 기록, 창 배치, 휴대전화 연동, 휠 버튼 스크롤, 파일에서 새 문서 만들기 |
| 함께 적용되는 곳 | 로그인 화면, Flatpak 앱, 터미널, 오른쪽 위 음량 표시. 스페이스 바로 파일을 미리 봅니다. 테마의 모든 변형은 'GNOME 기능 개선'에서 고를 수 있습니다 |

### Notes

macOS의 메모를 본떠 새로 다듬은 전용 메모 앱입니다. 비정상 종료 뒤에도 마지막으로 보던 곳에서 열리며 저장할지 묻지 않습니다. 폴더, 태그, 체크리스트, 표, 그림, 펜·연필·마커·지우개로 그리기, 검색을 지원하고, `.txt` 파일은 시스템 텍스트 편집기 대신 이 앱에서 열립니다. 메모 바깥의 빈 곳을 끌면 창이 이동합니다. 모든 내용은 내 컴퓨터에만 남습니다.

<p align="center">
  <img src=".github/shots/notes.gif" alt="메모 두 개를 각각의 탭에서 작성하는 모습" width="100%">
</p>

### Photos

그림(JPEG, PNG, WebP, BMP, TIFF)은 두 번 클릭하면 Photos에서 열립니다. 다른 뷰어를 쓰려면 파일에서 *다른 프로그램으로 열기…*로 고르세요. 업데이트해도 선택이 유지됩니다. Photos는 첫 프레임만 보여 주므로 GIF는 쓰던 뷰어에서 그대로 열립니다.

Photos에서는 자르기, 수평 맞추기, 회전, 빛과 색 조절, 필터, 그리기, 개체 지우기, 배경 흐리게 하기나 바꾸기, 조명 추가를 할 수 있습니다. 개체 지우기, 배경, 조명 기능은 내 컴퓨터에서 돌아가는 AI 모델을 사용합니다. 처음에는 용량을 알려 주고 내려받을지 묻습니다. 사진은 컴퓨터 밖으로 나가지 않습니다. 저장한 뒤에도 *Revert*로 원본을 되살릴 수 있습니다.

*Format*은 원본은 그대로 두고 옆에 JPEG, PNG, WebP, TIFF, BMP로 저장합니다. 파일의 *Convert to*를 쓰면 아무것도 열지 않고 같은 작업을 여러 파일에 한꺼번에 할 수 있으며, 동영상(MP4, MOV, MKV, WebM 또는 소리만 MP3)과 오디오(MP3, M4A, WAV, FLAC, OGG)도 지원합니다. 새 형식에 그대로 담을 수 있는 동영상은 화질 손실 없이 몇 초 만에 복사하고, 나머지는 진행 막대와 취소 버튼을 보여 주며 다시 인코딩합니다. JPEG와 BMP에서는 투명한 부분이 흰색이 되고, 움직이는 그림은 첫 프레임만 변환합니다.

<p align="center">
  <img src=".github/shots/convert.gif" alt="그림 세 개를 골라 파일의 메뉴에서 JPEG로 변환하는 모습" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="사진 속 숟가락에 동그라미를 쳐 지운 뒤 필터를 적용하는 모습" width="100%">
</p>

### Chrome

64비트 PC(amd64)에서는 Google의 서명된 저장소에서 Google Chrome을 설치해 기본 브라우저로 지정하고, GTK 테마를 통해 Safari와 비슷한 밝은·어두운 색을 입힙니다. Chrome 프로필은 건드리지 않습니다. 모양과 버튼은 Chrome 그대로이므로 Safari의 복제품은 아닙니다. ARM에서는 쓰던 브라우저가 유지됩니다.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="시작 페이지와 새 탭이 열린 Chrome" width="100%">
</p>

### 캡처 막대

<kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>를 누르면 유리 느낌의 막대가 열립니다. 사각형, 자유형, 창, 전체 화면 캡처, 녹화, 색 추출, 이미지 속 글자 복사를 할 수 있습니다. 막대는 바로 닫히고, 결과는 클립보드와 *사진/스크린샷* 또는 *동영상/화면 녹화*에 남습니다.

마지막 작업을 기억하므로, 막대를 열고 <kbd>Enter</kbd>나 <kbd>Space</kbd>를 누르면 다시 실행합니다. 펜, 형광펜, 선, 화살표, 사각형, 타원으로 표시하려면 알림에서 *Draw on it*을 고르거나 막대에서 *Draw after the snip*을 켜세요. 복사와 저장 여부는 옵션에서 정합니다.

막대가 캡처할 부분을 가리면 버튼이 없는 곳을 잡고 끌어 옮기세요. 다음에 열 때는 원래 자리에 나타납니다. 옵션에서 *Hide the bar until the pointer is near*를 켜면 작은 손잡이만 남고, 포인터를 가까이 가져가면 다시 나타납니다.

<p align="center">
  <img src=".github/shots/snip.gif" alt="사각형을 캡처하면 막대가 닫히고, 알림에서 그리기를 골라 타원과 화살표로 숟가락을 표시하는 모습" width="100%">
</p>

### Liquid Glass와 아이콘

GNOME 46부터 *설정 > 모양*에서 창, Dock, 메뉴, 위젯의 Liquid Glass를 켜고 끌 수 있습니다. 다른 창을 포함해 실제로 뒤에 있는 것이 비쳐 보입니다. *투명* 또는 *색조*를 고르고 흐림 정도(기본값 30)를 조절하세요. *아이콘과 위젯*에서 *색조*를 고르면 색을 직접 지정하거나 시스템 강조색을 따를 수 있습니다. Ubuntu 22.04는 지금 모습을 유지합니다.

*모양*에서 **MacTahoe**를 고르면 낮과 밤이 짝을 이루는 배경화면이 적용됩니다. 기본값은 Golden Gate입니다. 달력, 계산기 등 GTK 4 창은 열려 있는 상태에서도 유리 설정을 따릅니다. 파일은 파일 목록을 불투명하게 두고 사이드바에 유리 효과를 씁니다. 배경을 직접 그리는 앱은 불투명하게 남을 수 있습니다. 저장해 둔 창 크기나 사용자 지정 실행기가 없으면 계산기는 작은 기본 모드 창으로 열립니다.

설치 스크립트는 지원하는 버전에서 [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/), [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/)도 켭니다. 작업 공간 번호 위에서 휠을 돌리면 데스크톱이 전환됩니다.

<p align="center">
  <img src=".github/shots/glass.gif" alt="설정에서 Liquid Glass를 껐다 켜고, Dock 아이콘의 색이 바뀌는 모습" width="100%">
</p>

### 터미널

Arch에서는 Console에 Windows Terminal의 장점이 더해집니다. <kbd>F2</kbd>로 탭 이름을 바꾸고, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>로 색, 분할 창, 전체 동시 입력 등 모든 명령이 담긴 팔레트를 엽니다. 단축키는[사용법](#사용법) 항목에 있습니다.

<p align="center">
  <img src=".github/shots/terminal.gif" alt="탭 두 개에 이름을 붙이고, 팔레트에서 색을 고르고, 분할 창 세 곳에 명령 하나를 동시에 입력하는 모습" width="100%">
</p>

### 창과 배치

<kbd>Super</kbd>+<kbd>Z</kbd>를 누르면 2분할, 3분할, 4분할 등이 나타납니다. 창을 가장자리나 모서리로 끌어도 됩니다. 위쪽 끝의 시계 위로 끌면 배치가 나타나는데, 아래로 내려 하나를 고르거나 그대로 놓아 최대화합니다. <kbd>Super</kbd>+<kbd>Tab</kbd>은 모든 창을 배경화면 위에 펼치고, 최소화한 창은 Dock의 자기 아이콘으로 들어갑니다.

## 데모

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="Trasluz 영상" width="100%"></a>
</p>

<sub>32초, 영어, 소리 있음. [웹사이트](https://eyver.top/trasluz/film/)에서는 9개 언어 자막과 함께 볼 수 있습니다.</sub>

## 스크린샷

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="Trasluz를 적용한 데스크톱: Golden Gate 배경화면, 위젯, 투명한 상단 막대와 Dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="시스템 메뉴, 제어 센터, 밝은 모드에서 어두운 모드로의 전환" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="설정에서 데스크톱을 밝은 모드에서 어두운 모드로 바꾸는 모습" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control: 모든 창이 배경화면 위에 펼쳐진 모습" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="창이 Dock 아이콘으로 접혀 들어갔다가 돌아오는 모습" width="100%">
</p>

## 설치

데스크톱에서 터미널을 여세요.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

시스템을 업데이트하고 Node.js, Python, Obsidian, GitHub CLI 등의 도구를 설치한 뒤 데스크톱을 구성합니다. 데스크톱만 원하면 아래의 줄을 사용하세요. Google Chrome은 AUR에서 가져오며, 패키지는 스크립트가 직접 빌드합니다.

</details>

<details open>
<summary><b>Ubuntu와 Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="터미널에 설치 명령을 입력하고 Trasluz 배너가 나타나는 모습" width="760">
</p>

암호를 한 번 묻고 배너를 보여 준 뒤 알아서 진행합니다. 끝나면 20초 뒤에 컴퓨터가 다시 시작되므로, 먼저 작업을 저장하거나 <kbd>Ctrl</kbd>+<kbd>C</kbd>를 눌러 나중에 다시 시작하세요. 문제가 생기면 무엇이 실패했는지 알려 주고 다시 시작하지 않습니다.

처음에는 Timeshift로 시스템 전체를 복사하므로 몇 분 걸릴 수 있습니다. 디스크에 공간이 없으면 알려 주고 복사 없이 계속합니다.

</details>

<details>
<summary><b>쓰던 브라우저 유지하기</b></summary>

Google Chrome도 설치해 기본 브라우저로 지정합니다. 쓰던 브라우저를 유지하려면 다음과 같이 하세요.

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>갓 설치한 Debian 13</b></summary>

GNOME과 함께 갓 설치한 Debian 13에서는 [Debian 설정 안내서(스페인어)](DEBIAN-ES.md)가 APT, 코덱, Flathub, 앱까지 준비한 다음 같은 설치 스크립트를 실행합니다.

</details>

## 사용법

| 하려는 일 | 방법 |
| --- | --- |
| **화면 캡처 또는 녹화** | <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>, 마지막 작업 반복은 <kbd>Enter</kbd> |
| **복사한 내용 보기** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **창 배치** | <kbd>Super</kbd>+<kbd>Z</kbd>, 또는 가장자리나 모서리로 끌기 |
| **모든 창 보기** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **사진 편집** | 파일에서 두 번 클릭하거나, 오른쪽 클릭 후 *Edit* |
| **그림, 동영상, 오디오 형식 바꾸기** | 파일에서 오른쪽 클릭 후 *Convert to* |
| **유리 효과나 아이콘 바꾸기** | *설정 > 모양*(GNOME 46 이상) |
| **밝은 모드와 어두운 모드 전환** | 제어 센터의 '다크 스타일' 스위치 |
| **위젯 제거** | 오른쪽 클릭 |
| **업데이트** | [업데이트](#업데이트)의 명령 |
| **모두 되돌리기** | [되돌리기](#되돌리기)의 명령 |

<details>
<summary><b>단축키</b></summary>

Windows 11의 단축키와 같습니다. 직접 만든 단축키에 이미 쓰는 키는 그대로 둡니다.

| 키 | 동작 |
|---|---|
| <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | 캡처, 녹화, 글자 복사, 색 추출 |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | 클립보드 기록 · 창 배치 |
| <kbd>Super</kbd>+<kbd>방향키</kbd> | 창을 한쪽에 붙이기, 최대화, 원래대로 |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | 모든 창 · 창 캐러셀 |
| <kbd>Super</kbd>+<kbd>L</kbd> | 화면 잠그기 |
| <kbd>Super</kbd>+<kbd>D</kbd> 또는 <kbd>Super</kbd>+<kbd>M</kbd> | 바탕화면 보기 |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | 파일 · 설정 · 접근성 |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | 명령 실행 · 검색 |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | 알림 · 빠른 설정 |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | 시스템 메뉴 · 이모지(복사됨) |
| <kbd>Super</kbd>+<kbd>1</kbd> ~ <kbd>9</kbd> | Dock의 앱. <kbd>Shift</kbd>와 함께 누르면 새 창 |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | 새 데스크톱 · 닫기 |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> 및 <kbd>→</kbd> | 데스크톱 전환 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | 시스템 감시 · 창 닫기 |
| <kbd>Super</kbd>+<kbd>PrtSc</kbd> | 전체 화면을 파일로 저장 |

22.04에서는 <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, 숫자와 함께 누르는 <kbd>Shift</kbd>, <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd>에 이 기능이 없습니다.

</details>

<details>
<summary><b>터미널 단축키</b></summary>

Arch의 Console에서 작동합니다.

| 키 | 동작 |
|---|---|
| <kbd>F2</kbd> | 탭 이름 바꾸기(탭이나 제목을 두 번 클릭해도 됨) |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | 명령 팔레트(아래 기능과 그 밖의 모든 명령) |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> | 분할 · 오른쪽으로 · 아래로 |
| <kbd>Alt</kbd>+<kbd>방향키</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>방향키</kbd> | 다른 분할 창으로 이동 · 크기 조절 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | 탭 복제 · 분할 창 닫기 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | 화면 지우기 · 전체 화면 |

<kbd>F2</kbd>를 자체적으로 쓰는 `htop`, `btop`, `mc`, `dialog`에서는 두 번 클릭해 이름을 바꾸세요. 이름은 탭이 열려 있는 동안 유지됩니다.

</details>

<details>
<summary><b>터미널에서 유리 효과와 아이콘 설정하기</b></summary>

투명한 유리와 파란 아이콘은 터미널에서도 시험해 볼 수 있습니다. 스키마가 확장 기능에 들어 있으므로 `gsettings`에 해당 폴더를 알려 주어야 합니다.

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
<summary><b>테마 옵션</b></summary>

[MacTahoe 테마](https://github.com/vinceliuice/MacTahoe-gtk-theme)의 일부 옵션은 함께 쓸 수 없어 영상 속 모습을 기준으로 합니다. 다른 것을 고르려면 `-s --` 뒤에 추가하세요.

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| 옵션 | 결과 |
|---|---|
| `--shell -i apple` | '현재 활동' 버튼의 아이콘: `apple`, `ubuntu`, `tux`, `gnome`, `debian` 등 |
| `--shell -h bigger` | 상단 막대 높이: `smaller` 또는 `bigger` |
| `--shell -sf` | 상단 막대와 메뉴의 글자를 작게 |
| `--shell -ns` | 그림자 없는 메뉴 |
| `--round` | 최대화한 창도 둥근 모서리 유지 |
| `--darker` | 더 짙은 어두운 변형 |
| `-f` | 고정 강조색 |
| `-HD` | 고해상도 화면용 크기 |

</details>

### 휴대전화 연동

1. 휴대전화에 KDE Connect를 설치하고 컴퓨터와 같은 네트워크에 연결한 뒤 실행하세요.
2. 이 컴퓨터를 고르고 *Request pairing*을 누르세요.
3. 양쪽에 같은 키가 표시되는지 확인한 뒤 컴퓨터에서 수락하세요.

암호를 포함해 복사한 모든 것이 공유됩니다. 원하지 않으면 상단 막대 빠른 설정의 GSConnect 설정에서 클립보드를 끄세요. 컴퓨터에 이미 KDE Connect가 있으면 그대로 두고 이 기능은 설치하지 않습니다.

## 업데이트

다음 한 줄이면 최신 테마, 아이콘, 확장 기능과 Trasluz의 새 기능이 설치됩니다.

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

새 버전이 나오면 알림에서 바로 실행할 수 있습니다. 데스크톱은 하루에 많아야 한 번 이 저장소의 공개 파일을 확인할 뿐, 사용자에 관한 어떤 정보도 보내지 않습니다. 알림을 끄려면 다음을 실행하세요.

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

바꾼 내용은 그대로 유지됩니다. 설정, 색, Dock, 단축키, 끄거나 지운 서식 파일과 확장 기능, 테마 옵션, Firefox 환경설정이 해당합니다. 지운 Chrome을 다시 설치하거나 기본 브라우저를 바꾸지 않습니다. Chrome이 포함되기 전의 Trasluz를 설치했다면 업데이트로는 추가되지 않습니다. 설치 명령을 실행하면 첫날처럼 모두 설정됩니다.

### Bisel을 쓰셨다면

Bisel은 이제 Trasluz입니다. 위의 업데이트 명령을 실행하세요. `~/.bisel` 폴더가 `~/.trasluz`로 바뀌고, Bisel이 남긴 것(확장 기능, Notes, Photos, Dock 항목)에 새 이름이 붙어 업데이트와 되돌리기가 계속 찾을 수 있습니다. 사라지는 것은 없습니다.

두 폴더가 이미 모두 있으면 이를 알리고 어느 쪽도 건드리지 않습니다. 직접 합치세요.

## 호환성

이 프로젝트에는 아래 Ubuntu와 Debian 버전을 깨끗한 컨테이너에 설치하고 실제 GNOME Shell을 띄워 확장 기능을 검사하는 테스트가 있습니다. 테스트는 pull request에서 실행되며[GitHub Actions](.github/workflows/test.yml)에서 직접 시작할 수도 있습니다. 로그인·잠금 화면과 Debian 데스크톱은[가상 머신](.github/workflows/iso-vm.yml)에서 검사합니다. 링크를 누르면 공식 이미지(64비트 PC)를 바로 내려받습니다.

| 시스템 | GNOME | 지원 범위 | 다운로드 |
|---|---|---|---|
| Arch Linux | 51 | 전체 | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | 바탕화면 위젯, 모든 앱의 둥근 모서리, 오른쪽 시계, 시스템 메뉴, 앱 메뉴, Mission Control, 모서리 음량 표시, 자체 잠금 화면이 없습니다. 캡처 막대는 GNOME의 것이고, 클립보드는 글자만 보관하며 <kbd>Ctrl</kbd>+<kbd>V</kbd>로 붙여 넣고, 휠 스크롤은 브라우저에서만 됩니다 | [ISO,4.8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | 앱 메뉴와 파일의 휴대전화로 보내기를 제외한 전체 | [ISO,6.3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | 전체. Canonical은 이 버전의 업데이트를 중단했습니다 | [ISO,5.7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | 전체 | [ISO,6.5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | 전체 | [ISO,6.6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | 전체 | [ISO,0.8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian이 가장 가볍습니다. 공식 이미지는 나머지를 설치하면서 내려받습니다. 설치 프로그램에서 root 암호를 비워 두어 내 사용자가 `sudo`를 쓸 수 있게 하고, GNOME을 선택한 뒤, 위의 명령 전에 `sudo apt install curl`을 실행하세요.

GNOME 데스크톱이 필요합니다. Kubuntu, Xubuntu, Ubuntu Server에서는 아무것도 바꾸지 않고 멈춥니다.

앱의 메뉴는 그 앱의 키보드 단축키로 만들어집니다. Ubuntu 22.04와 24.04, Debian 13에서는 이미 열려 있는 앱을 닫았다가 다시 열어야 밝은 모드와 어두운 모드가 바뀝니다.

## 되돌리기

설정을 바꾸기 전에 모든 설정을 `~/.trasluz/system/backup-<날짜>`에 저장합니다. GTK 4 폴더, Flatpak 권한, 각 Firefox 프로필의 `user.js`와 `chrome`도 함께 저장합니다. 가장 오래된 사본, 즉 처음 설치하기 전 상태로 되돌리려면 Firefox를 닫고 다음을 실행하세요.

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Trasluz가 홈에 추가하는 것은 모두 숨김 폴더 `~/.trasluz` 하나에 들어 있고, GNOME이 다른 위치를 요구하는 곳에는 링크를 둡니다. 제자리에서만 작동하는 파일은 그대로 둡니다. 브라우저 프로필, Flatpak 권한, 문서 서식 파일, 글꼴, 그리고 snap이 설치된 경우의 아이콘입니다. 되돌리면 폴더와 링크가 제거되고, 메모와 원본 사진, 저장된 설정은 `~/.local/share`로 옮겨집니다.

이전의 기본 브라우저, 텍스트 편집기, 그림 뷰어가 돌아옵니다. Chrome과 그 데이터, VLC는 설치된 채로 남습니다.

Arch, Ubuntu, Debian의 로그인 화면도 되돌리고 Notes를 제거합니다. 다만 Notes에 쓴 내용, 아직 비어 있는 서식 파일, 휴대전화를 위해 방화벽에 연 포트는 남습니다. 그런 다음 로그아웃했다가 다시 로그인하세요. 확장 기능, 테마, 아이콘, 패키지는 쓰이지 않은 채 디스크에 남습니다.

로그인 화면은 컴퓨터 전체에 하나뿐이므로 다른 사용자에게도 보입니다. Ubuntu 22.04와 24.04에서는 데스크톱과 스타일을 공유하므로 다른 사용자의 상단 막대와 메뉴도 바뀝니다. Ubuntu가 자체 테마를 업데이트하면 화면이 원래대로 돌아가므로, 업데이트 명령을 실행해 다시 적용하세요.

Debian 13에서는 업데이트 후에도 테마가 유지됩니다. GNOME 자체가 업데이트되면 업데이트 명령을 실행해 새 파일로 화면을 다시 만드세요.

Arch에서는 GNOME의 파일을 하나도 바꾸지 않습니다. 스타일은 이 화면에만 덧씌워지며 GNOME Shell이 업데이트될 때마다 자동으로 다시 만들어집니다.

### 시스템 전체

데스크톱이 시작되지 않거나 패키지까지 예전 상태로 되돌리려면 처음 설치하기 전에 만든 사본으로 돌아가세요. `/home`의 파일은 지금 그대로 남습니다. 터미널이나 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd>로 여는 텍스트 콘솔에서 다음을 실행하세요.

```sh
sudo timeshift --restore
```

"Before Golden Gate"라는 사본을 고르고 제안되는 옵션을 그대로 받아들이세요. 사본을 지워 공간을 확보하려면 `sudo timeshift --delete-all`.

## 소스에서 빌드

Trasluz를 설치할 때는 빌드가 필요 없습니다. 설치 스크립트가 미리 컴파일된 프로그램을 내려받습니다. Notes, Photos, 스크롤 기능, 파일과 설정용 모듈은 Rust로, 나머지는 GNOME Shell용 JavaScript, CSS, Bash로 작성되었습니다.

Ubuntu 22.04 이상에서[Rust 도구 모음](https://rustup.rs/)을 준비합니다.

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

프로그램은 `target/release/`에 생성됩니다. 릴리스에 쓰는 전체 빌드 스크립트는[`test/build.sh`](test/build.sh)입니다.

## 참고 사항

- macOS를 닮게 한 것이지 macOS가 아닙니다. 메뉴, 창, 앱은 여전히 GNOME의 것입니다.
- Google Chrome에는 amd64가 필요합니다. Arch에서는 AUR에서 가져옵니다.
- Notes, Photos와 파일 앱 안의 해당 메뉴는 영어, 스페인어, 중국어로 제공됩니다.
- 이미지는 자동 테스트에서 나온 것입니다. 실제 하드웨어에서는 테스트하지 않았습니다.

## 기여하기

데스크톱에서 이상하게 보이는 것이 있나요? 시스템, GNOME 버전, 화면 사진을 담아[issue를 열어](https://github.com/eyverode/trasluz/issues) 주세요. pull request도 환영합니다. 방법은[Contributing](CONTRIBUTING.md)(영어)에 있습니다. 취약점은[보안 정책](SECURITY.md)에 따라 issue가 아닌 비공개로 알려 주세요.

## 라이선스

Trasluz는[MIT](LICENSE) 라이선스를 따릅니다.[`ports/`](ports/gnome-51)의 GNOME 51용 변경 사항은 해당 확장 기능의[GPL-3.0](ports/LICENSE)을 유지하며, 그 밖의 구성 요소의 라이선스는 다음 파일에 있습니다:[NOTICE.txt](NOTICE.txt)입니다.

## 감사의 말

이 모습은 다른 이들의 작업이며, 스크립트를 실행할 때 각자의 페이지에서 내려받습니다. akkva의 Firefox용[GWfox-T](https://github.com/akkva/GWfox-T)(MPL-2.0,[Linux용 추가분](firefox/linux.css) 포함), Juwan-Hwang이 모은[macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors)(그림은 Apple의 것), vinceliuice의[MacTahoe 테마](https://github.com/vinceliuice/MacTahoe-gtk-theme)와[아이콘](https://github.com/vinceliuice/MacTahoe-icon-theme),[ljmng7](https://github.com/ljmng7/macOS27-system-icons)(레이어를 받아 내 컴퓨터가 어두운 아이콘을 그립니다)와[zagnut531](https://github.com/zagnut531/macOS-27-Icons)(밝은 아이콘)이 모은 macOS 27 아이콘(그림은 Apple의 것), lgarron의[folderify](https://github.com/lgarron/folderify)에서 가져온 폴더, icedman의[Dash2Dock Animated](https://github.com/icedman/dash2dock-lite)와[Search Light](https://github.com/icedman/search-light)(nilaymallikk, smolpupperino, juanresendiz813, HackerShohag의[GNOME 51용 변경 사항](ports/gnome-51) 포함, 두 확장 기능과 같은[GPL-3.0](ports/LICENSE)), dsheeler의[Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab), Arnis K의[Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/)와[Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/), Unmade의[Global Menu](https://github.com/Unmade760/orbit-global-menu), Tudmotu의[Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator), domferr의[Tiling Shell](https://github.com/domferr/tilingshell), flexagoon의[Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners), Andy Holmes의[GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect), Linux Mint의[Timeshift](https://github.com/linuxmint/timeshift), Notes 화면의 바탕이 된[NotesCTL](https://github.com/viticci/notesctl), 그리고 각 확장 기능의 제작자들. 업데이트 알림, 배경화면에 맞춰 바뀌는 막대, Iridescence 아이디어는 lestercorderomurillo의[KDE용 macOS Golden Gate](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde)를 보고 얻었으며, 코드나 그림은 가져오지 않았습니다. San Francisco는 자체 라이선스가 있는 Apple의 글꼴이며 이 저장소에는 포함되지 않습니다. Apple 및 Canonical과 관련이 없습니다.

Google Chrome은 Google의 소프트웨어이며 자체 약관이 적용됩니다.

macOS는 Apple Inc.의 상표입니다. 이 프로젝트는 Apple과 제휴하거나 Apple의 보증을 받지 않았습니다.

## 스타 기록

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="스타 기록" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
