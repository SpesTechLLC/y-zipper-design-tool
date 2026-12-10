# Y-Zipper for SolidCraft

**Y-Zipper Direct for SolidCraft** は、作者版3MFなしで直線レール3本と着脱式スライダーを生成します。論文とGrasshopper定義に基づき、波形の歯、球状の突起と受け穴、ガイド溝、回転ロックをSolidCraftのソリッドとして作ります。 [論文と図版](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [Grasshopper定義の解析](docs/upstream-analysis.md)

![SolidCraftで直接生成した平置きレール、閉じた状態の三角断面、分離部と収束部](examples/images/direct-workflow.gif)

## SolidCraftで直接生成する

1. GitHub Actionsの成功した実行で、成果物 `y-zipper-review` から `y-zipper-direct-0.4.0.zip` を取り出します。SolidCraft 0.58.0の［環境設定 → プラグイン］でZIPをインストールします。 [GitHub Actionsのビルド](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. ［プラグイン］で **Generate straight rails** を実行します。既定値は各レール8歯、長さ63.58 mmです。**Layout** を `flat` にすると印刷用に平置きされ、`closed` にすると閉じた状態が見られます。
3. 新規デザインで **Generate locking slider** を実行します。収束部と分離部が印刷向きで並びます。**Running clearance** はガイドと回転ロックの隙間で、既定値は0.38 mmです。
4. 各デザインを `.sc` で保存し、印刷する場合は3MFに書き出します。レールとスライダーは別ファイルにすると、Bambu Studioで材料を個別に設定できます。

直線レールは8 mmピッチです。スライダーの寸法は論文の図から再設計しており、作者版との互換性と印刷後の嵌合は未確認です。曲線、コイル、ねじれに沿うレールの生成はTODOに記録しています。 [ロードマップ](docs/roadmap.md)

## ビルドと試し刷り用データ

Rust 1.94.1（`wasm32-unknown-unknown`）、wasm-tools 1.264.0、PowerShell 7、Node.js、SolidCraft CLI 0.58.0で `pwsh -File scripts/build.ps1` を実行します。`dist/y-zipper-direct-0.4.0.zip` ができます。次のコマンドで、8歯のレールとスライダーの `.sc` と3MFを `dist/direct-a1` に出力できます。

```powershell
node scripts/verify-mcp.mjs dist/y-zipper-direct-0.4.0.zip --direct dist/direct-a1
```

## 作者版3MFから生成する

MakerWorldで配布されている形状を使う場合は、**Y-Zipper Original for SolidCraft** と作者版3MFを使います。

![作者版3MFを読み込んでレールとスライダーを生成するデモ](examples/images/original-workflow.gif)

1. GitHub Actionsでこのブランチの成功した実行を開き、成果物 `y-zipper-review` から `y-zipper-original-0.3.0.zip` を取り出します。SolidCraft 0.58.0の［環境設定 → プラグイン］でZIPをインストールします。[GitHub Actionsのビルド](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. jiaji3DPの作者版3MFをダウンロードします。［プラグイン］の **Generate from Original Y-Zipper** を実行し、その3MFを選びます。[MakerWorldの作者版3MF](https://makerworld.com/models/2658782#profileId-2940552)
3. **Parts** で `strips` を選びます。**Strip length (mm)** が空欄なら元の224.18 mmです。長さを指定すると元の3.92 mm周期に合わせて調整され、95 mmの指定では94.82 mmのストリップが3本できます。
4. 同じコマンドで `slider` を選ぶと、分離部・収束部・ロック部品が一式で生成されます。生成した設計は `.sc` で保存でき、印刷には3MFで書き出せます。[MCPと印刷の操作ガイド](docs/original.ja.md)

GIFは、jiaji3DPの形状を使ってSolidCraftで生成したモデルを表示しています。[元モデル](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

[ビルドと検証の手順](docs/original.ja.md#ビルドと出典) · [English](README.md)
