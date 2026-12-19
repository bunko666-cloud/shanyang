# Changelog

## 0.1.0 — 2026-12-19

- 首次發布台灣長鬃山羊（`shanyang`）0.1.0：台灣門牌拆解與正規化、TWD97 TM2 二度分帶 ↔ WGS84 座標互轉與輕量空間運算 PostgreSQL 19 Rust (`pgrx 0.19.5`) 擴充套件，零 PostGIS 依賴。
- 提供 16 支 `IMMUTABLE STRICT PARALLEL SAFE` 公開函式：6 支台灣門牌與中文數字函式、4 支 TWD97 ↔ WGS84 與度分秒座標函式、6 支距離／方位角／外接矩形／點在多邊形內／Geohash 輕量空間函式。
- TWD97 反算採用 Snyder 級數加牛頓修正，全台灣 11×11 網格來回誤差 < 1e-6 公尺，與 PostGIS 3.7 `ST_Transform`（EPSG:3826 / 3825）一致。
- 完成 `cargo test --lib`（26 / 26）、PostgreSQL 19.0 `tests/verify.sql`（178 / 178）與 `shanyang_portable` 37,212 × 3 三方對照驗證。
