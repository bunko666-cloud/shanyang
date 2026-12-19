# 台灣長鬃山羊（shanyang）

<p align="center">
  <img src="assets/shanyang-logo.png" alt="台灣長鬃山羊 shanyang Logo" width="220" />
</p>

<p align="center">
  <img src="assets/shanyang-hero.png" alt="台灣長鬃山羊 shanyang — PostgreSQL 台灣門牌正規化、TWD97 座標轉換與輕量空間運算" width="760" />
</p>

**台灣野生動物 × PostgreSQL 擴充家族第 9 號成員**

**PostgreSQL 19 台灣門牌拆解與正規化、TWD97 TM2 二度分帶 ↔ WGS84 座標互轉與輕量空間運算擴充套件（Rust / `pgrx`，免 PostGIS）**

> 沒有安裝原生 Rust 擴充權限、或使用雲端託管 PostgreSQL（RDS / Aurora / Cloud SQL / PG 14–19）？請使用 100% 語意對齊、免 PostGIS 與編譯器的純 SQL / PL/pgSQL 可攜版：**[shanyang_portable](https://github.com/bunko666-cloud/shanyang_portable)**（支援 plain SQL、`CREATE EXTENSION` 與 `pg_tle`）。

## 設計哲學

`shanyang`（台灣長鬃山羊，Formosan serow）延續台灣野生動物 PostgreSQL 擴充家族的核心理念：**以函數式純函式（`IMMUTABLE STRICT PARALLEL SAFE`）讓台灣門牌解析、座標投影轉換與輕量空間運算直接在 PostgreSQL 記憶體中貼近資料執行**，不需將大量資料序列化搬運至應用層處理後再寫回，也不必為了這 16 支常用函式硬裝整套 PostGIS。

- **全部 16 支公開函式皆為 `IMMUTABLE STRICT PARALLEL SAFE`**：可直接用於 `GENERATED ALWAYS AS (...) STORED` 生成欄位、運算式索引（Expression Index）與平行查詢（Parallel Query）。
- **台灣在地門牌語意優先**：內建內政部正式寫法（`臺北市`／`臺中市`／`臺南市`／`臺東縣`）、五都升格與桃園升格舊制縣市改名（`台北縣板橋市` → `新北市板橋區`、`桃園縣中壢市` → `桃園市中壢區`、`高雄縣鳳山市` → `高雄市鳳山區`）、全形半形與中文數字（含`廿`、`卅`、`三百零五`、`地下一樓`／`B1`）正規化，並輸出固定 16 鍵 JSONB 與跨表 `JOIN` 門牌鍵。
- **高精度 TWD97 TM2 ↔ WGS84 雙向轉換**：支援本島 121° 分帶（EPSG:3826）與澎金馬 119° 分帶（EPSG:3825）；反算在 Snyder 級數後執行牛頓修正，全台灣 11×11 網格來回誤差 < 10⁻⁶ 公尺，與 PostGIS 3.7 `ST_Transform` 結果一致。
- **零外部地理函式庫依賴**：免 PostGIS、免 PROJ、免 GDAL，純 Rust 實作 Haversine 球面距離、初始方位角、外接矩形、Ray-Casting 點在多邊形內與 Geohash 編解碼。

## 功能總覽（16 支 `IMMUTABLE STRICT PARALLEL SAFE` 函式）

### 第一層：台灣門牌拆解、正規化與中文數字（6 支）

| # | 函式簽章 | 說明與範例 |
|---|---|---|
| 1 | `shanyang_tw_cn_to_int(val text) -> integer` | 中文數字／全形數字／地下樓層轉整數：`三百零五` → `305`、`廿一` → `21`、`B1`／`地下一` → `-1` |
| 2 | `shanyang_tw_int_to_cn(val integer) -> text` | 整數轉中文數字（-99..9999）：`21` → `二十一`、`105` → `一百零五`、`-1` → `地下一` |
| 3 | `shanyang_tw_city_normalize(val text) -> text` | 縣市與改制前舊縣市正規化：`台北市` → `臺北市`、`台北縣板橋市` → `新北市板橋區` |
| 4 | `shanyang_parse_tw_address(addr text) -> jsonb` | 台灣門牌拆解為固定 16 鍵 JSONB（`zip` / `city` / `district` / `village` / `neighbor` / `road` / `section` / `lane` / `alley` / `sub_alley` / `number` / `number_sub` / `floor` / `floor_sub` / `room` / `extra`） |
| 5 | `shanyang_normalize_tw_address(addr text) -> text` | 門牌標準化字串（具冪等性）：`台北市忠孝東路4段216巷27弄1號3樓之2` → `臺北市忠孝東路四段216巷27弄1號3樓之2` |
| 6 | `shanyang_tw_address_key(addr text) -> text` | 跨表去重與 `JOIN` 用正規門牌鍵：`臺北市|大安區|復興南路|1||||390||2|1|` |

### 第二層：TWD97 TM2 ↔ WGS84 座標轉換與度分秒（4 支）

| # | 函式簽章 | 說明與範例 |
|---|---|---|
| 7 | `shanyang_twd97_to_wgs84(x float8, y float8, zone int DEFAULT 121) -> jsonb` | TWD97 TM2（121° / 119°）轉 WGS84 經緯度（`lat`、`lon` 9 位小數） |
| 8 | `shanyang_wgs84_to_twd97(lat float8, lon float8, zone int DEFAULT 121) -> jsonb` | WGS84 經緯度轉 TWD97 TM2（`x`、`y` 4 位小數；台北 101 → `x=306962.3199, y=2769658.2227`） |
| 9 | `shanyang_tw_in_bounds(lat float8, lon float8) -> boolean` | 判斷經緯度是否落於台灣本島與澎金馬蘭嶼綠島合理範圍（快速抓出 `(0,0)` 或經緯寫反） |
| 10 | `shanyang_dms_to_dd(dms text) -> float8` | 度分秒轉十進位度：`25°02'02.3"N` → `25.0339722` |

### 第三層：免 PostGIS 輕量空間運算（6 支）

| # | 函式簽章 | 說明與範例 |
|---|---|---|
| 11 | `shanyang_haversine_m(lat1, lon1, lat2, lon2) -> float8` | Haversine 球面距離（公尺）；台北 101 ↔ 高雄 85 大樓 = `298472.143` m |
| 12 | `shanyang_bearing_deg(lat1, lon1, lat2, lon2) -> float8` | 初始方位角（0–360°，正北為 0°）；台北 101 → 高雄 85 大樓 = `205.784°` |
| 13 | `shanyang_bbox_deg(lat, lon, radius_m) -> jsonb` | 指定半徑（公尺）的經緯度外接矩形（`min_lat` / `max_lat` / `min_lon` / `max_lon`），用於 B-tree 粗篩 |
| 14 | `shanyang_point_in_polygon(lat, lon, polygon jsonb) -> boolean` | Ray-Casting 點在多邊形內判斷（支援邊界、頂點與凹多邊形） |
| 15 | `shanyang_geohash_encode(lat, lon, precision int DEFAULT 7) -> text` | Base32 Geohash 編碼（精度 1–12）；台北 101 → `wsqqqm2`（7 碼）／`wsqqqm293`（9 碼） |
| 16 | `shanyang_geohash_decode(hash text) -> jsonb` | Geohash 解碼回中心點與經緯度邊界 |

## 快速範例

```sql
CREATE EXTENSION shanyang;

-- 1. 門牌正規化與跨表門牌鍵（可直接進 Generated Column 與 Expression Index）
SELECT shanyang_normalize_tw_address('台北市忠孝東路4段216巷27弄1號3樓之2');
-- 臺北市忠孝東路四段216巷27弄1號3樓之2

SELECT shanyang_tw_address_key('臺北市大安區復興南路１段３９０號２樓之１');
-- 臺北市|大安區|復興南路|1||||390||2|1|

-- 2. TWD97 TM2 121 <-> WGS84 雙向轉換（台北 101）
SELECT shanyang_wgs84_to_twd97(25.033964, 121.564468);
-- {"x": 306962.3199, "y": 2769658.2227, "zone": 121}

-- 3. 台北 101 <-> 高雄 85 大樓 距離、方位角與 Geohash
SELECT
  round(shanyang_haversine_m(25.033964, 121.564468, 22.611564, 120.300338)::numeric, 3) AS dist_m,
  round(shanyang_bearing_deg(25.033964, 121.564468, 22.611564, 120.300338)::numeric, 3) AS bearing_deg,
  shanyang_geohash_encode(25.033964, 121.564468, 7) AS gh7;
```

## 建置與安裝（PostgreSQL 19 + `pgrx 0.19.5`）

```bash
cd rust
cargo pgrx package --pg-config /usr/lib/postgresql/19/bin/pg_config
# 將產生的 shanyang.so、shanyang.control 與 sql/shanyang--0.1.0.sql 安裝至 PostgreSQL 19 目錄
psql -d YOURDB -c "CREATE EXTENSION shanyang;"
```

## 驗證摘要

- **Rust 單元測試**：`cargo test --manifest-path rust/Cargo.toml --lib` **26 / 26 PASS**。
- **PostgreSQL 19.0 功能與 Catalog 驗證**：`tests/verify.sql` **178 / 178 PASS**（16/16 皆為 `IMMUTABLE STRICT PARALLEL SAFE`、無 PostGIS 依賴）。
- **PostGIS 3.7 交叉驗證**：台北 101 TWD97 座標 `(306962.3199, 2769658.2227)` 與 PostGIS `ST_Transform(..., 3826)` 一致；11×11 網格來回誤差 `< 1e-6` m；台北 101 ↔ 高雄 85 大樓球面距離 `298,472.143 m`（PostGIS 球面 `298,472.142 m`）。
- **與 `shanyang_portable` 0.1.0 三方對照**：plain / fs / `pg_tle` 各 37,212 案例（合計 111,636 次比對）全數通過、0 失敗。

## License

Apache License 2.0（見 `LICENSE`）。
