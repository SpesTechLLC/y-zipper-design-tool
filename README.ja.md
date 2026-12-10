# Y-Zipper for SolidCraft

作者版の形状で直線ストリップや着脱式スライダーを作る場合は、**Y-Zipper Original for SolidCraft** を使います。MakerWorldの作者版3MFを入力し、幅と歯の形を保ったままストリップの長さを選べます。[作者版の操作ガイド](docs/original.ja.md)

SolidCraft上で、3本のストリップから成るY-Zipperを設計するプラグインです。直線と円弧の組み立て、直線の平面展開、短い試験片をネイティブソリッドとして生成します。［モデル］リボンとSolidCraft標準MCPが同じRust/WASMの設計ロジックを使います。

![SolidCraftが生成した100 mm直線型](examples/images/straight-100.png)

1. SolidCraft 0.58.0の［環境設定 → プラグイン］で `y-zipper-0.2.0.zip` をインストールします。
2. 空のデザインを開き、［モデル → プラグイン］の **Generate Y-Zipper** を選びます。既定値で全長100 mmの直線型を作れます。 **Validate Design** で条件を確認できます。
3. 保存は `.sc` を選びます。 **Regenerate Model** にモデルIDと変更したい寸法を入力すると同じIDで更新できます。STEP、STL、3MFはSolidCraft標準のエクスポートを使います。

最初の造形は **Generate Fit Coupons → fit** の32 mm・4歯・3本を推奨します。Bambu A1の初期条件は0.4 mmノズル、0.2 mm積層、クリアランス0.25 mmです。組み合わせの実機検証はこれからです。材料と比較試験については[利用ガイド](docs/user-guide.md)を参照してください。

Codexには「SolidCraftの `y-zipper.validate` で全長300 mm、断面幅30 mmの直線を検証し、組み立て状態で生成してIDと測定結果を教えて」と依頼できます。[AI向け手順](docs/ai-usage.md)・[プロンプト例](examples/prompts.md)

v0.2.0では **Generate Slider** と **Generate Joint** で現行の直線ストリップ用の試作品を生成できます。[部品の使い方とA1用キット](docs/fittings.ja.md)

v0.2.0の歯は、交互の突起がかみ合う試験形状です。[上流解析](docs/upstream-analysis.md)・[検証結果](docs/validation.md)・[ロードマップ](docs/roadmap.md)
