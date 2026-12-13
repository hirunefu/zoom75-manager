# ZOOM75 Manager

Meletrix ZOOM75 Wireless を管理する Windows 用のデスクトップアプリです。Rust と [GPUI](https://www.gpui.rs) で作っています。個人が作った非公式のアプリで、Meletrix とは関係ありません。

![キー配列の画面](docs/keys.png)

## できること

- **配列**: 6レイヤーのキー割り当て。長押しと同時押しにも対応。日本語入力のオン、オフ、切り替えも選べる（切り替えの「半/全」は、アプリがタスクトレイで動いている間だけ働く）
- **ライト**: 光り方、色、明るさ、速さの変更
- **ディスプレイ**: CPU、GPU、ファン、通信速度、時計の表示
- **画像とGIF**: 好きな画像をディスプレイに表示（Bluetoothで送信）
- **マクロ**: 16個のマクロの編集とキー操作の録画
- **保存**: 設定の保存と、書き込み前の自動バックアップ
- **見た目**: 配色、キーの形、フォント、動きの調整

![6種類の配色](docs/colorways.png)

## ダウンロード

[Releases](https://github.com/hirunefu/zoom75-manager/releases) から zip をダウンロードして展開し、`ZOOM75 Manager.exe` を開きます。インストールは不要です。

## 開発状況

最新の公開版は 0.1.3 です。開発者の実機（2Uディスプレイ付き）で、キーとライトの書き込みを確認しています。画像とGIFの送信は、画面を GPUI に作り替える前の版で確認しました。マクロは実機に書き込めましたが、割り当てたキーを押しても動かなかったことがあり、原因は分かっていません。

対応機種は USB ID `1EA7:CED3`、ANSI 配列の ZOOM75 Wireless です。ファームウェアの書き換えは行いません。

CPU温度を表示するには [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) の Remote Web Server が必要です。

## ビルド

Rust、Visual Studio の C++ ビルドツールと Windows SDK、PowerShell 7 が必要です。

```powershell
pwsh -NoProfile -File scripts/dev.ps1 cargo build --release
```

`target\release\zoom75-manager.exe` ができます。環境変数 `ZOOM75_SIM=1` を設定して起動すると、キーボードがなくても仮想のキーボードで動きます。

テストは次のコマンドで実行します。

```powershell
pwsh -NoProfile -File scripts/dev.ps1 cargo test --workspace
```

## リリース

1. `app/Cargo.toml` のバージョンと `.github/release-notes.md` を更新して push します。
2. GitHub の Actions で「Release」を実行すると、ビルド済みの zip を付けた下書きができます。
3. 下書きを確認して公開すると、バージョンのタグが付きます。

## 参考にした資料

通信の仕様は、次のプロジェクトの資料と実機の観察をもとに実装しました。

- [craigsblackie/zoom75-linux](https://github.com/craigsblackie/zoom75-linux)
- [MHooijberg/Zoom75-Wireless-Firmware](https://github.com/MHooijberg/Zoom75-Wireless-Firmware)

## ライセンス

[MIT](LICENSE)

使っているライブラリなどのライセンス文は、配布用の zip の `THIRD-PARTY-LICENSES.txt` にまとめています。

アプリに含めているフォントは MIT ではなく、SIL Open Font License 1.1 で提供されています。

- [Gen Interface JP](https://github.com/yamatoiizuka/gen-interface-jp)（[ライセンス](app/assets/fonts/GenInterfaceJP-LICENSE.txt)）。収録する文字をラテン文字と JIS X 0208 に絞っています
- [Martian Mono](https://github.com/evilmartians/mono)（[ライセンス](app/assets/fonts/MartianMono-LICENSE.txt)）
