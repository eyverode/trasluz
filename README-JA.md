<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>どこにいても、壁紙が透けて見える。</strong></p>
  <p>Arch、Ubuntu、Debian の GNOME を macOS 27 Golden Gate の見た目にします。デスクトップ、Notes、Chrome、毎日使うキーボードショートカットまで。</p>
  <p><sub>旧名は Bisel です。 <a href="#bisel-をお使いだった方へ">変わる点はこちら。</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="最新リリース"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="ダウンロード数"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="対応環境">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="ライセンス: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">ウェブサイト</a> ·
    <a href="https://eyver.top/trasluz/#film">紹介動画を見る</a> ·
    <a href="#インストール">インストール</a> ·
    <a href="#機能">機能</a> ·
    <a href="#使い方">使い方</a> ·
    <a href="#対応状況">対応状況</a> ·
    <a href="#元に戻す">元に戻す</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">不具合の報告</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · 日本語 · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz。どこにいても壁紙が透けて見える、Arch、Ubuntu、Debian 向けの macOS 風デスクトップ" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Trasluz を使う理由

GNOME を手作業で Mac 風にするには、テーマ、アイコン、ポインター、フォント、そしてたくさんの拡張機能を、それぞれの配布ページから自分の GNOME に合う版を探して集める必要があります。Trasluz なら 1 行で済み、もう 1 行ですべて元に戻せます。

| | Trasluz | 手作業 |
| --- | --- | --- |
| インストール | **ターミナルに 1 行** | テーマ、アイコン、ポインター、フォント、拡張機能を 1 つずつ |
| お使いの GNOME | **42 から 51 まで、動くものを自動で選びます** | 拡張機能ごとに自分で確認 |
| アップデート | **1 行で完了し、変更した設定はそのまま** | 部品ごとに別々に |
| 元に戻す | **1 行で以前の設定に戻ります** | 保存しておいた分だけ |
| メモ、写真編集、切り取りバー | **付属** | テーマには含まれません |
| 部品を自分で選ぶ | テーマのオプションがあり、削除したものは戻りません | **何でも自由** |

<sub>初回はディスクに空きがあれば、Timeshift でシステム全体のコピーも作ります。システムごとに使える機能は[対応状況](#対応状況)をご覧ください。</sub>

## 目次

- [Trasluz を使う理由](#trasluz-を使う理由)
- [機能](#機能)
- [デモ](#デモ)
- [スクリーンショット](#スクリーンショット)
- [インストール](#インストール)
- [使い方](#使い方)
- [アップデート](#アップデート)
- [対応状況](#対応状況)
- [元に戻す](#元に戻す)
- [ソースからビルド](#ソースからビルド)
- [注意点](#注意点)
- [コントリビュート](#コントリビュート)
- [ライセンス](#ライセンス)
- [謝辞](#謝辞)
- [スター数の推移](#スター数の推移)

## 機能

| 項目 | 内容 |
|---|---|
| 見た目 | シェルと GTK 向けの MacTahoe テーマ、macOS 27 のアイコンとフォルダー（ライトとダーク）、macOS 27 のポインター、SF Pro と SF Mono、青のアクセントカラー。ライトとダークは「ダークスタイル」のスイッチに合わせ、画面全体がなめらかに切り替わります |
| 壁紙 | オリジナルの Golden Gate と Iridescence。それぞれライト版とダーク版があります |
| Firefox | macOS 27 の丸みのあるツールバー、タブ、メニュー。ウィンドウの 3 つのボタンは左側 |
| トップバー | 左にシステムメニューとアプリのメニュー、右に時計と通知、ガラス調のメニュー。明るい壁紙の上では文字が黒になります |
| コントロールセンター | クイック設定を macOS のコントロールセンター風に配置。各スイッチは 1 つのカプセル型で、オンの間は全体が青になります。矢印でメニューを開き、それ以外の部分でオンとオフを切り替えます |
| Dock | アニメーション付き。ファイル、Notes、Chrome、端末、ダウンロード、ゴミ箱、アプリ一覧 |
| ウィジェット | カレンダー、時計、バッテリー、天気をデスクトップに表示し、ウィンドウで作業中はガラス調になります。天気は GNOME の天気アプリに都市を登録すると表示されます。メイン画面ではドラッグでき、いちばん近いグリッドの位置に収まってそのまま残ります。右クリックで削除できます |
| デスクトップアイコン | デスクトップフォルダーのファイルとドライブを右上から並べます。ボタンを押したままドラッグすると複数選択できます。Arch では表示用の拡張機能をインストーラーが追加します |
| アプリ | ファイル、設定、システムモニターなどの GTK 4 ウィンドウが macOS 27 の形と色になり、サイドバーは半透明に。ライトとダークに対応します。アプリとシステムのすべてのダイアログはカプセル型ボタンのガラスパネルで、主な選択肢は青、削除は赤。端末の設定には不透明度のスライダーがあります。VLC も一緒にインストールされます |
| ウィンドウ | ボタンは左側（独自のタイトルバーを描く Telegram も同様）、全アプリで角丸、最小化のジニーエフェクト、Mission Control、<kbd>Alt</kbd>+<kbd>Tab</kbd> のウィンドウカルーセル、<kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Space</kbd> の検索 |
| ロック画面 | GNOME 46 以降は <kbd>Super</kbd>+<kbd>L</kbd> で、壁紙の上部に日付と時刻、下部にユーザー画像とパスワード欄が表示されます。パスワードを確認するのは引き続き GNOME で、パスワードもロックまでの時間も変わりません |
| ターミナル | Arch では Console に Windows Terminal の便利な機能が加わります。名前と色を付けられるタブ、ペイン分割、コマンドパレット、全ペインへの同時入力、閉じたタブの復元。 |
| その他 | クリップボード履歴、ウィンドウレイアウト、スマートフォン連携、ホイールボタンでのスクロール、ファイルからの新規ドキュメント作成 |
| テーマ適用先 | ログイン画面、Flatpak アプリ、端末、右上の音量表示。スペースキーでファイルをプレビューできます。テーマの全バリエーションは「GNOME Tweaks」で選べます |

### Notes

macOS のメモを意識して作り直した専用のメモアプリです。異常終了のあとでも前回の続きから開き、保存の確認は出ません。フォルダー、タグ、チェックリスト、表、画像、ペン・鉛筆・マーカー・消しゴムでの描画、検索に対応し、`.txt` ファイルはシステムのテキストエディターではなくこのアプリで開きます。メモの外の余白をドラッグするとウィンドウを移動できます。データはすべてお使いのコンピューターに残ります。

<p align="center">
  <img src=".github/shots/notes.gif" alt="2 つのメモをそれぞれのタブで書いている様子" width="100%">
</p>

### Photos

画像（JPEG、PNG、WebP、BMP、TIFF）はダブルクリックで Photos が開きます。別のビューアーを使いたい場合は、ファイルの*別のアプリで開く…*で選んでください。アップデート後もその選択は保たれます。Photos は最初のコマしか表示しないため、GIF はこれまでのビューアーで開きます。

Photos ではトリミング、傾き補正、回転、明るさと色の調整、フィルター、描き込み、物体の消去、背景のぼかしや差し替え、ライトの追加ができます。物体の消去、背景、ライトにはお使いのコンピューターで動く AI モデルを使います。初回はダウンロードの前にサイズを示して確認します。画像が外に送られることはありません。保存後でも *Revert* で元の画像に戻せます。

*Format* は元の画像を残したまま、隣に JPEG、PNG、WebP、TIFF、BMP で保存します。ファイルの *Convert to* なら何も開かずに同じことができ、複数ファイルをまとめて処理できるほか、動画（MP4、MOV、MKV、WebM、または音声だけを MP3）や音声（MP3、M4A、WAV、FLAC、OGG）にも対応します。新しい形式にそのまま収まる動画は画質を落とさず数秒でコピーし、それ以外は進行状況バーと中止ボタンを表示して再エンコードします。JPEG と BMP では透明部分が白になり、アニメーション画像は最初のコマだけを変換します。

<p align="center">
  <img src=".github/shots/convert.gif" alt="3 枚の画像を選び、ファイルのメニューから JPEG に変換する様子" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="写真のスプーンを丸で囲んで消し、フィルターをかける様子" width="100%">
</p>

### Chrome

64 ビット PC（amd64）では、Google の署名付きリポジトリから Google Chrome をインストールして既定のブラウザーにし、GTK テーマを通じて Safari に近い配色（ライトとダーク）にします。Chrome のプロファイルには触れません。形やボタンは Chrome のままなので、Safari の複製にはなりません。ARM では今のブラウザーを使い続けます。

<p align="center">
  <img src=".github/shots/chrome.gif" alt="スタートページと新しいタブを表示した Chrome" width="100%">
</p>

### 切り取りバー

<kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> でガラス調のバーが開きます。矩形、自由形状、ウィンドウ、画面全体の切り取り、録画、色の抽出、画像内の文字のコピーができます。バーはすぐに閉じ、結果はクリップボードと*ピクチャ/スクリーンショット*または*ビデオ/画面録画*に保存されます。

直前の操作を覚えているので、開いて <kbd>Enter</kbd> か <kbd>Space</kbd> を押せば同じことを繰り返せます。ペン、蛍光ペン、直線、矢印、矩形、楕円で書き込むには、通知の *Draw on it* を選ぶか、バーの *Draw after the snip* をオンにします。コピーや保存をするかはオプションで決められます。

バーが切り取りたい場所を隠すときは、ボタンのない部分をドラッグしてください。次に開くと元の位置に戻ります。オプションの *Hide the bar until the pointer is near* をオンにすると小さな取っ手だけが残り、ポインターを近づけると現れます。

<p align="center">
  <img src=".github/shots/snip.gif" alt="矩形を切り取るとバーが閉じ、通知から書き込みを選んで、楕円と矢印でスプーンを示す様子" width="100%">
</p>

### Liquid Glass とアイコン

GNOME 46 以降は*設定 > 外観*で、ウィンドウ、Dock、メニュー、ウィジェットの Liquid Glass を切り替えられます。ほかのウィンドウも含め、実際に後ろにあるものが透けて見えます。*透明*か*色付き*を選び、ぼかしの強さ（既定は 30）を調整します。*アイコンとウィジェット*で*色付き*を選ぶと、色を指定するかシステムのアクセントカラーに合わせられます。Ubuntu 22.04 は今の見た目のままです。

*外観*で **MacTahoe** を選ぶと、昼と夜が対になった壁紙になります。既定は Golden Gate です。カレンダー、電卓などの GTK 4 ウィンドウは、開いたままでもガラスの設定が反映されます。ファイルは一覧を不透明にし、サイドバーにガラスを使います。背景を独自に描くアプリは不透明のままになることがあります。電卓は、サイズや独自のランチャーを保存していなければ、コンパクトな基本モードで開きます。

インストーラーは対応する版で [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/)、[Space Bar](https://extensions.gnome.org/extension/5090/space-bar/)、[Vitals](https://extensions.gnome.org/extension/1460/vitals/)、[Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/) も有効にします。ワークスペース番号の上でホイールを回すとデスクトップが切り替わります。

<p align="center">
  <img src=".github/shots/glass.gif" alt="設定で Liquid Glass をオフとオンにし、Dock のアイコンの色が変わる様子" width="100%">
</p>

### 端末

Arch では Console に Windows Terminal の便利な機能が加わります。<kbd>F2</kbd> でタブ名を変更、<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> で色、ペイン、全ペイン同時入力などの全コマンドが並ぶパレットが開きます。キーの一覧は[使い方](#使い方)をご覧ください。

<p align="center">
  <img src=".github/shots/terminal.gif" alt="2 つのタブに名前を付け、パレットで色を選び、3 つのペインすべてに同じコマンドを入力する様子" width="100%">
</p>

### ウィンドウとレイアウト

<kbd>Super</kbd>+<kbd>Z</kbd> で 2 分割、3 分割、4 分割などを選べます。ウィンドウを画面の端や角にドラッグしてもかまいません。上端の時計の上まで運ぶとレイアウトが現れます。下へ動かして選ぶか、そのまま離して最大化します。<kbd>Super</kbd>+<kbd>Tab</kbd> はすべてのウィンドウを壁紙の上に広げ、最小化したウィンドウは Dock の自分のアイコンに収まります。

## デモ

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="Trasluz の映像" width="100%"></a>
</p>

<sub>32秒、英語、音声あり。[ウェブサイト](https://eyver.top/trasluz/film/)では9言語の字幕付きで見られます。</sub>

## スクリーンショット

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="Trasluz のデスクトップ。Golden Gate の壁紙、ウィジェット、透明なトップバー、Dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="システムメニュー、コントロールセンター、ライトからダークへの切り替え" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="設定でデスクトップをライトからダークに切り替える様子" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control。すべてのウィンドウが壁紙の上に広がっています" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="ウィンドウが Dock のアイコンに吸い込まれ、戻ってくる様子" width="100%">
</p>

## インストール

デスクトップで端末を開きます。

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

システムを更新し、Node.js、Python、Obsidian、GitHub CLI などのツールを入れてから、デスクトップを設定します。デスクトップだけでよい場合は下の行を使ってください。Google Chrome は AUR から取得し、パッケージはスクリプトが自分でビルドします。

</details>

<details open>
<summary><b>Ubuntu と Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="端末にインストールの 1 行を入力し、Trasluz のバナーが表示される様子" width="760">
</p>

パスワードを一度だけ尋ね、バナーを表示したあとは自動で進みます。最後に 20 秒後に再起動するので、先に作業を保存するか、<kbd>Ctrl</kbd>+<kbd>C</kbd> を押してあとで再起動してください。失敗した場合は何が起きたかを表示し、再起動しません。

初回は Timeshift でシステム全体をコピーするため、数分かかることがあります。ディスクに空きがなければ、その旨を表示してコピーなしで続行します。

</details>

<details>
<summary><b>今のブラウザーを使い続ける</b></summary>

Google Chrome もインストールして既定のブラウザーにします。今のブラウザーを残すには次のようにします。

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>インストール直後の Debian 13</b></summary>

GNOME を入れた直後の Debian 13 では、[Debian セットアップガイド（スペイン語）](DEBIAN-ES.md)が APT、コーデック、Flathub、アプリも準備してから、同じインストーラーを実行します。

</details>

## 使い方

| やりたいこと | 操作 |
| --- | --- |
| **画面を切り取る・録画する** | <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>。直前の操作は <kbd>Enter</kbd> で繰り返せます |
| **コピーした内容を見る** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **ウィンドウを並べる** | <kbd>Super</kbd>+<kbd>Z</kbd>、または画面の端か角にドラッグ |
| **すべてのウィンドウを見る** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **写真を編集する** | ファイルでダブルクリックするか、右クリックして *Edit* |
| **画像、動画、音声の形式を変える** | ファイルで右クリックして *Convert to* |
| **ガラスやアイコンを変える** | *設定 > 外観*（GNOME 46 以降） |
| **ライトとダークを切り替える** | コントロールセンターの「ダークスタイル」スイッチ |
| **ウィジェットを削除する** | 右クリック |
| **アップデート** | [アップデート](#アップデート)の 1 行 |
| **すべて元に戻す** | [元に戻す](#元に戻す)の 1 行 |

<details>
<summary><b>キーボードショートカット</b></summary>

Windows 11 と同じ割り当てです。ご自分のショートカットで使っているキーはそのまま残ります。

| キー | 操作 |
|---|---|
| <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | 切り取り、録画、文字のコピー、色の抽出 |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | クリップボード履歴 · ウィンドウレイアウト |
| <kbd>Super</kbd>+<kbd>矢印キー</kbd> | ウィンドウを端に寄せる、最大化する、元に戻す |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | すべてのウィンドウ · ウィンドウカルーセル |
| <kbd>Super</kbd>+<kbd>L</kbd> | 画面をロック |
| <kbd>Super</kbd>+<kbd>D</kbd> または <kbd>Super</kbd>+<kbd>M</kbd> | デスクトップを表示 |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | ファイル · 設定 · アクセシビリティ |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | コマンドを実行 · 検索 |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | 通知 · クイック設定 |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | システムメニュー · 絵文字（コピーされます） |
| <kbd>Super</kbd>+<kbd>1</kbd> 〜 <kbd>9</kbd> | Dock のアプリ。<kbd>Shift</kbd> を加えると新しいウィンドウ |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | 新しいデスクトップ · 閉じる |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> と <kbd>→</kbd> | デスクトップを切り替え |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | システムモニター · ウィンドウを閉じる |
| <kbd>Super</kbd>+<kbd>PrtSc</kbd> | 画面全体をファイルに保存 |

22.04 では、<kbd>Super</kbd>+<kbd>A</kbd>、<kbd>Super</kbd>+<kbd>X</kbd>、<kbd>Shift</kbd> と数字、<kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> にこれらの機能はありません。

</details>

<details>
<summary><b>端末のキーボードショートカット</b></summary>

Arch の Console で使えます。

| キー | 操作 |
|---|---|
| <kbd>F2</kbd> | タブ名を変更（タブやタイトルのダブルクリックでも可） |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | コマンドパレット（以下の操作とその他すべて） |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> | ペインを分割 · 右へ · 下へ |
| <kbd>Alt</kbd>+<kbd>矢印キー</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>矢印キー</kbd> | 別のペインへ移動 · サイズ変更 |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | タブを複製 · ペインを閉じる |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | 画面消去 · 全画面 |

<kbd>F2</kbd> を自分で使う `htop`、`btop`、`mc`、`dialog` では、ダブルクリックで名前を変更します。名前はタブを閉じるまで有効です。

</details>

<details>
<summary><b>端末からガラスとアイコンを設定する</b></summary>

透明なガラスと青いアイコンは端末からも試せます。スキーマは拡張機能に含まれるため、`gsettings` にそのフォルダーを指定します。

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
<summary><b>テーマのオプション</b></summary>

[MacTahoe テーマ](https://github.com/vinceliuice/MacTahoe-gtk-theme)の一部のオプションは同時に使えないため、動画の見た目を優先しています。別のものを選ぶには `-s --` のあとに追加します。

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| オプション | 効果 |
|---|---|
| `--shell -i apple` | 「アクティビティ」ボタンのアイコン: `apple`、`ubuntu`、`tux`、`gnome`、`debian` など |
| `--shell -h bigger` | トップバーの高さ: `smaller` または `bigger` |
| `--shell -sf` | トップバーとメニューの文字を小さく |
| `--shell -ns` | 影のないメニュー |
| `--round` | 最大化したウィンドウも角丸のまま |
| `--darker` | より濃いダーク版 |
| `-f` | アクセントカラーを固定 |
| `-HD` | 高解像度画面向けのサイズ |

</details>

### スマートフォン連携

1. スマートフォンに KDE Connect を入れ、コンピューターと同じネットワークにつないで開きます。
2. このコンピューターを選び、*Request pairing* をタップします。
3. 両方に同じ鍵が表示されていることを確かめてから、コンピューター側で承認します。

コピーしたものはパスワードも含めてすべて共有されます。共有したくない場合は、トップバーのクイック設定にある GSConnect の設定でクリップボードをオフにしてください。すでに KDE Connect が入っているコンピューターではそのまま残し、この機能はインストールしません。

## アップデート

次の 1 行で、最新のテーマ、アイコン、拡張機能と Trasluz の新機能が入ります。

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

新しい版が出ると通知から実行できます。デスクトップは多くても 1 日 1 回、このリポジトリの公開ファイルを確認するだけで、あなたの情報は何も送りません。通知を止めるには次を実行します。

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

変更した内容は保たれます。設定、色、Dock、ショートカット、無効化や削除をしたテンプレートと拡張機能、テーマのオプション、Firefox の設定が対象です。削除した Chrome を入れ直したり、既定のブラウザーを変えたりはしません。Chrome が同梱される前の Trasluz を入れた場合、アップデートでは追加されません。インストールの行を実行すると、初回と同じ状態に設定されます。

### Bisel をお使いだった方へ

Bisel は Trasluz に名前が変わりました。上のアップデートの行を実行すると、`~/.bisel` フォルダーが `~/.trasluz` になり、Bisel が残したもの（拡張機能、Notes、Photos、Dock の登録）も新しい名前に置き換わるので、アップデートと復元がそのまま働きます。何も失われません。

両方のフォルダーがすでにある場合は、その旨を表示してどちらにも手を付けません。ご自身で統合してください。

## 対応状況

プロジェクトには、これらの版の Ubuntu と Debian をまっさらなコンテナーにインストールし、実際の GNOME Shell を起動して拡張機能を確認するテストがあります。テストは pull request で実行され、[GitHub Actions](.github/workflows/test.yml)から手動でも起動できます。ログイン画面、ロック画面、Debian のデスクトップは[仮想マシン](.github/workflows/iso-vm.yml)で確認します。リンクから公式イメージ（64 ビット PC）を直接ダウンロードできます。

| システム | GNOME | 対応 | ダウンロード |
|---|---|---|---|
| Arch Linux | 51 | すべて | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | デスクトップのウィジェット、全アプリの角丸、右側の時計、システムメニュー、アプリのメニュー、Mission Control、右上の音量表示、専用のロック画面はありません。切り取りバーは GNOME 標準のもので、クリップボードはテキストだけを保持して <kbd>Ctrl</kbd>+<kbd>V</kbd> で貼り付け、ホイールスクロールはブラウザー内のみです | [ISO、4.8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | アプリのメニューと、ファイルからのスマートフォン送信を除くすべて | [ISO、6.3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | すべて。Canonical はこの版の更新を終了しています | [ISO、5.7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | すべて | [ISO、6.5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | すべて | [ISO、6.6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | すべて | [ISO、0.8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

いちばん軽いのは Debian で、公式イメージは残りをインストール中にダウンロードします。インストーラーで root パスワードを空欄にして自分のユーザーが `sudo` を使えるようにし、GNOME を選び、上の行の前に `sudo apt install curl` を実行してください。

GNOME デスクトップが必要です。Kubuntu、Xubuntu、Ubuntu Server では何も変更せずに停止します。

アプリのメニューは、そのアプリのキーボードショートカットから作られます。Ubuntu 22.04 と 24.04、Debian 13 では、起動中のアプリは一度閉じて開き直すとライトとダークが切り替わります。

## 元に戻す

設定を変える前に、すべての設定を `~/.trasluz/system/backup-<日付>` に保存します。GTK 4 のフォルダー、Flatpak の権限、各 Firefox プロファイルの `user.js` と `chrome` も一緒です。いちばん古いコピー、つまり初回インストール前の状態に戻すには、Firefox を閉じて次を実行します。

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Trasluz がホームに追加するものは、隠しフォルダー `~/.trasluz` にまとまっています。GNOME が別の場所を必要とする箇所にはリンクを置きます。決まった場所でしか動かないものはそのままです。ブラウザーのプロファイル、Flatpak の権限、ドキュメントのテンプレート、フォント、snap がある場合のアイコンがこれに当たります。元に戻すとフォルダーとリンクは削除され、メモ、元の写真、保存した設定は `~/.local/share` に移ります。

以前の既定のブラウザー、テキストエディター、画像ビューアーが戻ります。Chrome とそのデータ、VLC はインストールされたままです。

Arch、Ubuntu、Debian のログイン画面も元に戻し、Notes を削除します。ただし、Notes に書いた内容、空のままのテンプレート、スマートフォン用にファイアウォールで開けたポートは残ります。そのあと一度ログアウトしてログインし直してください。拡張機能、テーマ、アイコン、パッケージは使われないままディスクに残ります。

ログイン画面はコンピューター全体で 1 つなので、ほかのユーザーにも同じ画面が表示されます。Ubuntu 22.04 と 24.04 ではデスクトップとスタイルを共有するため、ほかのユーザーのトップバーやメニューも変わります。Ubuntu がテーマを更新すると画面は標準に戻るので、アップデートの行を実行して適用し直してください。

Debian 13 では更新後もテーマが保たれます。GNOME 本体が更新されたら、アップデートの行を実行して新しいファイルで画面を作り直してください。

Arch では GNOME のファイルを一切変更しません。スタイルはこの画面だけに重ねて適用され、GNOME Shell が更新されるたびに自動で作り直されます。

### システム全体

デスクトップが起動しない場合や、パッケージも元の状態に戻したい場合は、初回インストール前のコピーに戻します。`/home` のファイルは今のままです。端末か、<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd> で開くテキストコンソールで次を実行します。

```sh
sudo timeshift --restore
```

“Before Golden Gate” という名前のコピーを選び、提示される選択肢をそのまま受け入れてください。コピーを削除して空き容量を戻すには `sudo timeshift --delete-all` を実行します。

## ソースからビルド

Trasluz のインストールにビルドは必要ありません。インストーラーはコンパイル済みのプログラムをダウンロードします。Notes、Photos、スクロール機能、ファイルと設定向けの部品は Rust で、それ以外は GNOME Shell 用の JavaScript、CSS、Bash で書かれています。

Ubuntu 22.04 以降と[Rust ツールチェーン](https://rustup.rs/)を使います。

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

プログラムは `target/release/` に出力されます。リリースで使う完全なビルドは[`test/build.sh`](test/build.sh)です。

## 注意点

- macOS に似せたもので、macOS ではありません。メニュー、ウィンドウ、アプリは GNOME のままです。
- Google Chrome には amd64 が必要です。Arch では AUR から取得します。
- Notes、Photos と、ファイル内のそれらの項目の表示言語は英語、スペイン語、中国語です。
- 画像は自動テストで撮影したものです。実機ではテストしていません。

## コントリビュート

デスクトップの表示がおかしいときは、システム、GNOME のバージョン、画像を添えて[issue を作成](https://github.com/eyverode/trasluz/issues)してください。pull request も歓迎します。手順は[Contributing](CONTRIBUTING.md)（英語）にあります。脆弱性の報告は[セキュリティポリシー](SECURITY.md)に従い、issue ではなく非公開でお願いします。

## ライセンス

Trasluz は[MIT](LICENSE) ライセンスです。[`ports/`](ports/gnome-51) にある GNOME 51 向けの変更は、元の拡張機能の[GPL-3.0](ports/LICENSE) を引き継ぎます。そのほかの構成要素のライセンスは次のファイルにあります:[NOTICE.txt](NOTICE.txt)です。

## 謝辞

この見た目はほかの作者の成果物で、スクリプトの実行時に各配布ページからダウンロードします: akkva による Firefox 用の[GWfox-T](https://github.com/akkva/GWfox-T)（MPL-2.0、[Linux 向けの追加分](firefox/linux.css)付き）、Juwan-Hwang がまとめた[macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors)（図柄は Apple のもの）、vinceliuice の[MacTahoe テーマ](https://github.com/vinceliuice/MacTahoe-gtk-theme)と[アイコン](https://github.com/vinceliuice/MacTahoe-icon-theme)、[ljmng7](https://github.com/ljmng7/macOS27-system-icons)（レイヤーからお使いのコンピューターがダーク版を描画）と[zagnut531](https://github.com/zagnut531/macOS-27-Icons)（ライト版）がまとめた macOS 27 のアイコン（図柄は Apple のもの）、lgarron の[folderify](https://github.com/lgarron/folderify) のフォルダー、icedman の[Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) と[Search Light](https://github.com/icedman/search-light)（nilaymallikk、smolpupperino、juanresendiz813、HackerShohag による[GNOME 51 向けの変更](ports/gnome-51)付き。両拡張機能と同じ[GPL-3.0](ports/LICENSE)）、dsheeler の[Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab)、Arnis K の[Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) と[Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/)、Unmade の[Global Menu](https://github.com/Unmade760/orbit-global-menu)、Tudmotu の[Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator)、domferr の[Tiling Shell](https://github.com/domferr/tilingshell)、flexagoon の[Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners)、Andy Holmes の[GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect)、Linux Mint の[Timeshift](https://github.com/linuxmint/timeshift)、Notes の画面のもとになった[NotesCTL](https://github.com/viticci/notesctl)、そして各拡張機能の作者の皆さん。アップデート通知、壁紙に合わせて変わるバー、Iridescence の着想は、lestercorderomurillo の[KDE 版 macOS Golden Gate](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde) を見て得たもので、コードや画像は使っていません。San Francisco は Apple のフォントで独自のライセンスがあり、このリポジトリには含まれません。Apple および Canonical とは関係ありません。

Google Chrome は Google のソフトウェアで、独自の利用規約が適用されます。

macOS は Apple Inc. の商標です。本プロジェクトは Apple と提携しておらず、承認も受けていません。

## スター数の推移

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="スター数の推移" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
