# 作者版Y-ZipperをSolidCraftで生成する

**Y-Zipper Original for SolidCraft** は、jiaji3DPが公開したMakerWorldの作者版3MFから、直線ストリップ3本または着脱式スライダー一式を生成します。歯、球状の突起と受け穴、薄いブリッジ、ガイドレールは作者のメッシュを保持します。スライダーは分離部と収束部、それぞれのロック部品を作者の相対位置で読み込みます。[作者の3MF](https://makerworld.com/models/2658782#profileId-2940552)

## SolidCraft 0.58.0

1. ［環境設定 → プラグイン］で `y-zipper-original-0.3.0.zip` をインストールします。
2. ［プラグイン］メニューの **Generate from Original Y-Zipper** を選び、作者の3MFを指定します。
3. **Parts** で `strips` または `slider` を選びます。ストリップの長さを空欄にすると作者版の224.18 mmになります。長さを指定すると、3.92 mmの1周期単位で最も近い長さに調整します。95 mmを指定すると94.82 mmになり、実長は読み込み結果で確認できます。
4. 新しい設計を `.sc` で保存できます。ストリップの対応長は約32.10〜247.70 mm、断面幅は23 mmです。歯の寸法や断面幅は固定です。読み込んだ設計では形状をメッシュボディとして扱います。

長さ変更は、作者版の両端を保持し、軸方向の繰り返し部分を増減します。つなぎ目に幅0.02 mmの接続面を作ります。元の長さとスライダーは形状をそのまま使い、印刷面上の位置だけを整えます。

作者版3MFにロッド接続用の継手は含まれていません。この拡張で生成できるのは、直線ストリップとスライダーです。論文の継手や曲線型の形状一致には、それぞれの元モデルが必要です。[MITの研究資料](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html)

## MCP

SolidCraftに拡張をインストールし、`file.import` を呼び出します。新規デザインに開き、操作結果に部品数と実長を返します。

```json
{
  "path": "C:/path/to/Y-zipper-original.3mf",
  "format": "y-zipper-original.generate",
  "options": {"plate": "strips", "length_mm": 95}
}
```

スライダーを作る場合は `"options": {"plate": "slider"}` を指定します。

## Bambu A1

作者版はA1の0.4 mmノズル、0.20 mm積層、ストリップに **Bambu TPU for AMS**、スライダーに **Bambu PLA Basic** を指定しています。生成した3MFは形状と配置を持つため、Bambu Studioで実際に使用するプリンタと材料の設定を選んでください。スライダーは分離部と収束部の2オブジェクトを構成部品ごとに分割せず、プレート上の高さを保ちます。

## ビルドと出典

```powershell
./scripts/build-original.ps1 -Source3mf "C:/path/to/Y-zipper-original.3mf"
```

オプションの `-Source3mf` を指定すると、作者形状との比較、対応周期すべての長さとメッシュ境界、SolidCraftでの読み込みと再保存を検証します。

ツールのコードはMITです。入力3MFとそれに由来する形状の作者は jiaji3DP で、作者版はCC BY-NC-SA 4.0です。プラグインにはメッシュを含めず、ローカルで選択した3MFから生成します。[MakerWorld掲載モデル](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)
