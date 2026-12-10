# Y-Zipper for SolidCraft

**Y-Zipper Original for SolidCraft** は、MakerWorldの作者版3MFから直線ストリップ3本と着脱式スライダーを生成します。

![SolidCraftで長さ95 mmを指定して94.82 mmのストリップ3本を生成し、着脱式スライダーの分離部と収束部を表示するデモ](examples/images/original-workflow.gif)

## 作者版3MFから生成する

1. GitHub Actionsでこのブランチの成功した実行を開き、成果物 `y-zipper-review` から `y-zipper-original-0.3.0.zip` を取り出します。SolidCraft 0.58.0の［環境設定 → プラグイン］でZIPをインストールします。[GitHub Actionsのビルド](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. jiaji3DPの作者版3MFをダウンロードします。［プラグイン］の **Generate from Original Y-Zipper** を実行し、その3MFを選びます。[MakerWorldの作者版3MF](https://makerworld.com/models/2658782#profileId-2940552)
3. **Parts** で `strips` を選びます。**Strip length (mm)** が空欄なら元の224.18 mmです。長さを指定すると元の3.92 mm周期に合わせて調整され、95 mmの指定では94.82 mmのストリップが3本できます。
4. 同じコマンドで `slider` を選ぶと、分離部・収束部・ロック部品が一式で生成されます。生成した設計は `.sc` で保存でき、印刷には3MFで書き出せます。[MCPと印刷の操作ガイド](docs/original.ja.md)

GIFは、jiaji3DPの形状を使ってSolidCraftで生成したモデルを表示しています。[元モデル](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

## パラメトリック試作版

SolidCraft上で、3本のストリップから成るY-Zipperを設計するプラグインです。直線と円弧の組み立て、直線の平面展開、短い試験片をネイティブソリッドとして生成します。［モデル］リボンとSolidCraft標準MCPが同じRust/WASMの設計ロジックを使います。

![SolidCraftが生成した100 mm直線型](examples/images/straight-100.png)

1. SolidCraft 0.58.0の［環境設定 → プラグイン］で `y-zipper-0.2.0.zip` をインストールします。
2. 空のデザインを開き、［モデル → プラグイン］の **Generate Y-Zipper** を選びます。既定値で全長100 mmの直線型を作れます。 **Validate Design** で条件を確認できます。
3. 保存は `.sc` を選びます。 **Regenerate Model** にモデルIDと変更したい寸法を入力すると同じIDで更新できます。STEP、STL、3MFはSolidCraft標準のエクスポートを使います。

最初の造形は **Generate Fit Coupons → fit** の32 mm・4歯・3本を推奨します。Bambu A1の初期条件は0.4 mmノズル、0.2 mm積層、クリアランス0.25 mmです。組み合わせの実機検証はこれからです。材料と比較試験については[利用ガイド](docs/user-guide.md)を参照してください。

Codexには「SolidCraftの `y-zipper.validate` で全長300 mm、断面幅30 mmの直線を検証し、組み立て状態で生成してIDと測定結果を教えて」と依頼できます。[AI向け手順](docs/ai-usage.md)・[プロンプト例](examples/prompts.md)

v0.2.0では **Generate Slider** と **Generate Joint** で現行の直線ストリップ用の試作品を生成できます。[部品の使い方とA1用キット](docs/fittings.ja.md)

v0.2.0の歯は、交互の突起がかみ合う試験形状です。[上流解析](docs/upstream-analysis.md)・[検証結果](docs/validation.md)・[ロードマップ](docs/roadmap.md)
