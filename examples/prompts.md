# Prompts for a SolidCraft-connected agent

- 「空のSolidCraft設計を使い、モデルを変更せずに全長300 mm、断面幅30 mmの直線型Y-Zipperを検証して。歯数、実ピッチ、警告を確認してから組み立て状態を生成し、モデルIDを教えて。」
- 「開いている設計のYZ-001を調べ、設計トークンを取得してから断面幅だけ30 mmにして。同じIDのまま、生成後の測定結果を確認して。」
- 「半径150 mm、左曲げ90°の円弧型Y-Zipperを組み立て状態で作って。ソリッドが3つで干渉が0件か確認して。」
- 「0.15、0.20、0.25、0.30 mmのクリアランス試験片を作って。各3本を1組にして、造形台ごとに出力して。」
- 「全長420 mmの直線モデルの展開形状を256 × 256 × 256 mmの造形範囲に分割して。組ごとのボディ名を教えて。」
- 「Y-Zipperを保存してから、通常のSolidCraftコマンドで先端にセンサ取付台を追加して。ネイティブCADの別ファイルに保存し、形状を測定して。」

Use the current document only when explicitly requested. Confirm fit differences with a short physical coupon before considering longer strips.
