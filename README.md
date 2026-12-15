# geometry_compensation

## 用途

Rust 函式庫 `geometry_compensation_core` 的 `mark_offset::compute` 從遮罩找出 mark 的特徵點，計算它相對於目標點的偏移，並將像素距離換算成公尺。

## 輸入

- **mark 遮罩（mask）**：用 `Mask::new(width, height, pixels)` 建立。像素逐列排列，非零值代表前景。所有參與計算的遮罩須同尺寸。
- **已知尺寸**：以 mark 的實際高度或寬度（公尺）除以外框對應的像素跨度，得到每像素的公尺數。也可直接指定尺度，或讓 mark B 沿用 mark A 的尺度。
- **相機內參**：若以主點為目標，將主點的 `cx`、`cy` 分別填入 `Target.col_px`、`Target.row_px`。
- **任務設定**：在 `Settings` 中啟用 mark A，視需要啟用 mark B。各自指定搜尋區域、遮罩選取方式、最小跨度、特徵點、目標點與尺度來源。呼叫 `compute` 時用 `OutputFrame` 選擇輸出座標系。

## 輸出

`Outcome.marks` 依 A、B 順序列出已啟用的 mark。每筆包含特徵點的像素座標、尺度與偏移（公尺）。先檢查 `status` 是否為 `Status::Ok`。找不到 mark 或外框太小時，`reason` 會說明原因。設定錯誤或遮罩尺寸不一致時，`compute` 回傳 `Err(ComputeError)`。

| 座標系 | dx | dy | dz |
| --- | --- | --- | --- |
| optical | 向右為正 | 向下為正 | NaN |
| body | NaN | −optical dx | −optical dy |

## 驗證

在專案根目錄使用 Rust 1.85 或更新版本執行測試與[合成資料範例](core/examples/synthetic.rs)。

```sh
cargo test
cargo run --example synthetic
```

範例在記憶體中建立矩形遮罩。矩形從第 380 列到第 430 列，含首尾共 51 列，已知高度為 0.102 m，尺度為 0.002 m/px。矩形中心 (750, 405) 相對於合成主點 (700.0, 415.0) 向右 50 px、向上 10 px，因此預期輸出為

```text
optical dx=0.100 m dy=-0.020 m
```
