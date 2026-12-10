# Y-Zipper for SolidCraft

**Y-Zipper Original for SolidCraft** は、MakerWorldの作者版3MFから直線ストリップ3本と着脱式スライダーを生成します。

**新しく生成するたびに作者版3MFが必要です。** プラグインZIPと作者版3MFは別々に入手します。保存した `.sc` はSolidCraftで、書き出した3MFはBambu Studioなどでそのまま開けます。[作者版3MFの入手先](https://makerworld.com/models/2658782#profileId-2940552)

![SolidCraftで長さ95 mmを指定して94.82 mmのストリップ3本を生成し、着脱式スライダーの分離部と収束部を表示するデモ](examples/images/original-workflow.gif)

## 作者版3MFから生成する

1. GitHub Actionsでこのブランチの成功した実行を開き、成果物 `y-zipper-review` から `y-zipper-original-0.3.0.zip` を取り出します。SolidCraft 0.58.0の［環境設定 → プラグイン］でZIPをインストールします。[GitHub Actionsのビルド](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. jiaji3DPの作者版3MFをダウンロードします。［プラグイン］の **Generate from Original Y-Zipper** を実行し、その3MFを選びます。[MakerWorldの作者版3MF](https://makerworld.com/models/2658782#profileId-2940552)
3. **Parts** で `strips` を選びます。**Strip length (mm)** が空欄なら元の224.18 mmです。長さを指定すると元の3.92 mm周期に合わせて調整され、95 mmの指定では94.82 mmのストリップが3本できます。
4. 同じコマンドで `slider` を選ぶと、分離部・収束部・ロック部品が一式で生成されます。生成した設計は `.sc` で保存でき、印刷には3MFで書き出せます。[MCPと印刷の操作ガイド](docs/original.ja.md)

GIFは、jiaji3DPの形状を使ってSolidCraftで生成したモデルを表示しています。[元モデル](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

[ビルドと検証の手順](docs/original.ja.md#ビルドと出典) · [English](README.md)
