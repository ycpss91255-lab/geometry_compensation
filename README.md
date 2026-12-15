# ros_node-rs

純 Rust 核心 crate（Rust 1.85），以及其他 repo 可以直接 `FROM` 的共用映像。

## 目錄結構

```text
core/      純 Rust 核心（crate node_core），只用 log crate，不依賴 ROS
script/    just 指令的實作
test/      bats 測試、shell 測試
doc/       文件
```

## 開發

所有建置與測試都在 Docker 裡跑，host 只需要 Docker 和 just。

| 指令 | 內容 |
|---|---|
| `just build` | 建 devel 映像，在容器裡 `cargo build`（輸出在 `target/`） |
| `just test` | 建 devel-test 映像，跑 `test/bats/` 的 unit、repo、image 三組測試，含 `cargo test --workspace` |
| `just lint` | 在 devel 映像裡跑 `cargo fmt --check` 和 `cargo clippy`（警告視為錯誤） |
| `just docker run` | 進入 devel 容器的互動 shell |

本機映像名稱是 `<user>/ros_node-rs:devel`（`<user>` 是 `.env.generated` 的 `DOCKER_HUB_USER`）。devel 容器的使用者和 host 帳號相同，`.env.generated` 的 `WS_PATH` 掛載在容器的 `~/work`。

CI（`.github/workflows/main.yaml`）的 `gate` 跑 `just test`。

## 從範本建立 node repo

1. 在 GitHub 上按 **Use this template** 建立新 repo，clone 下來後先跑 `just test`，確認全部通過。
2. 改 repo 名稱：`setup.toml` 的 `[[image.rules]] rule = "string:ros_node-rs"`，以及 `.github/workflows/main.yaml` 裡的 `image_name`、`archive_name_prefix`。`publish-rust-base` job 發布的是共用映像，node repo 不需要。
3. 套件名稱在整個系統裡不能重複：把核心 crate `node_core` 改名為 `<module>_core`。要改的檔案：
   - `Cargo.toml`：`[workspace.dependencies]` 的 `node_core`。
   - `core/Cargo.toml`：`[package] name`。
   - `core/tests` 裡的 `use node_core::…` 路徑。
   - `Cargo.lock`：改完後在 devel 容器裡跑 `cargo update --workspace` 重新產生（`just build`、`just test`、`just lint` 都用 `--locked`，lock 裡還是舊名稱會失敗）。
   - 最後在 devel 容器裡跑 `cargo fmt --all`：名稱變了，rustfmt 要的 `use` 排序可能跟著變（例如 `use <module>_core` 排到 `use log` 前面），不跑的話 `just lint` 會失敗。
4. 把 `core/` 的範例處理換成你的核心邏輯。
5. `test/` 裡的測試是針對 repo 名稱寫的：照 TDD 先把測試改成新的名稱和行為，再改程式，最後 `just test`、`just lint` 都要通過。
