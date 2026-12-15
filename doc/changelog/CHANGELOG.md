# Changelog

## [Unreleased]

## [v0.1.0-rc1] - 2026-12-15

預發布，測試用，不是正式版。

### Added
- `mark_offset::compute` 從遮罩找出 mark A、B 的特徵點，計算相對目標點的二維偏移，以公尺輸出光學或機體座標系的結果（#7）
- 輸入的遮罩清單為空或遮罩沒有前景時，回報找不到對應 mark 的狀態與原因，該 mark 的偏移量為 `NaN`（#7）
- `Settings::validate_static` 可在取得影像尺寸前檢查任務設定（#24）
- README 說明函式庫的輸入、輸出與驗證方式，並提供以合成矩形遮罩計算偏移量的 Rust 範例（#48）
- `just e2e` 在開發容器內讀取合成遮罩與設定，執行偏移計算並逐項比對預期值（#62）

### Changed
- 移除 ROS 外層，只保留可獨立使用的 Rust 演算法函式庫（#46）
- 核心 crate 改名為 `geometry_compensation_core`（#55）
- Docker 開發映像改用純 Rust 工具鏈，測試容器改用 bridge 網路（#47、#29）
- 本機映像名稱改用 `@basename`，讓不同目錄的工作樹各自使用獨立映像（#52）
- CI 改用合併佇列（merge queue），並在 gate 執行 `cargo fmt --all --check` 與 `cargo clippy`，將警告視為錯誤（#54、#33、#34）

### Fixed
- mark 只有一列或一欄時，若用來換算尺度的像素跨度為零，`scale_m_per_px` 改為輸出 `NaN`，避免回傳無限大（#61）
- 註解檢查會略過 heredoc 內的測試資料，避免誤判（#37）
