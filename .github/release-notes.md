Meletrix ZOOM75 Wireless を管理する Windows 用アプリの最初の公開版です。個人が作った非公式のアプリで、Meletrix とは関係ありません。

## できること

- 6レイヤーのキー割り当て（日本語入力の切り替えを含む）
- ライト、マクロの設定
- ディスプレイへのPC情報、画像、GIFの表示
- 設定の保存と、書き込み前の自動バックアップ
- 配色やキーの形など、アプリの見た目の調整

## 使い方

1. 下の `ZOOM75-Manager-0.1.0-windows-x64.zip` をダウンロードして展開します。
2. `ZOOM75 Manager.exe` を開きます。インストールは不要です。

署名のないアプリなので、初回に「WindowsによってPCが保護されました」と表示されることがあります。

## 対応環境

- 64ビット版の Windows 11 または Windows 10（動作確認は Windows 11 のみ）
- USB接続の ZOOM75 Wireless（USB ID `1EA7:CED3`、ANSI 配列）
- 画像とGIFの送信には、PCのBluetoothと2Uディスプレイが必要です

## 確認できていないこと

この版は画面の仕組みを作り替えた直後のもので、仮想のキーボードでのみ動作を確かめています。作り替える前の版では、実機でキーとライトの書き込み、画像とGIFの送信を確認しました。

マクロの書き込みと、ライトを電源を切っても残るように保存する操作は、実機ではまだ試していません。CPU温度の表示には [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) が必要で、こちらも未確認です。
