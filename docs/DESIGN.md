# 台灣長鬃山羊 shanyang 0.1.0 — 設計說明

第 9 號台灣野生動物系列 PostgreSQL 擴充（Rust / pgrx 0.19.5）。免 PostGIS，16 支純函式全部 `IMMUTABLE` + `PARALLEL SAFE` + `STRICT`，演算法確定性，便於未來 `shanyang_portable`（純 PL/pgSQL / pg_tle）逐位元對齊。

## 分層
| 層 | 函式 |
|---|---|
| 1 門牌拆解與正規化 | `shanyang_tw_cn_to_int`、`shanyang_tw_int_to_cn`、`shanyang_tw_city_normalize`、`shanyang_parse_tw_address`、`shanyang_normalize_tw_address`、`shanyang_tw_address_key` |
| 2 座標轉換 | `shanyang_twd97_to_wgs84(x, y, zone DEFAULT 121)`、`shanyang_wgs84_to_twd97(lat, lon, zone DEFAULT 121)`、`shanyang_tw_in_bounds`、`shanyang_dms_to_dd` |
| 3 輕量空間 | `shanyang_haversine_m`、`shanyang_bearing_deg`、`shanyang_bbox_deg`、`shanyang_point_in_polygon`、`shanyang_geohash_encode(lat, lon, precision DEFAULT 7)`、`shanyang_geohash_decode` |

## 第一層規則
- **前處理**：全形 ASCII 轉半形、全形空白轉半形；空白、`,`、`，` 視為分隔符（保留為內部界線，不會把 `之2，5樓` 併成 `25樓`）；破折號統一為 `-`；開頭的「台灣／臺灣」移除。
- **縣市標準寫法（canonical）**：採內政部「門牌位置資料」寫法 `臺北市`、`臺中市`、`臺南市`、`臺東縣`（台→臺）。
  - 改制合併：`臺北縣／台北縣`→`新北市`；`桃園縣`→`桃園市`；`臺中縣`→`臺中市`；`臺南縣`→`臺南市`；`高雄縣`→`高雄市`。
  - 合併縣的舊縣轄市／鄉／鎮改為 `區`（例：`台北縣板橋市`→`新北市板橋區`、`桃園縣中壢市`→`桃園市中壢區`、`高雄縣鳳山市`→`高雄市鳳山區`），對照表在 `rust/src/address.rs` 的 `OLD_COUNTY_CITY`。
  - `新竹市`、`嘉義市`、`新竹縣`、`嘉義縣` 保留；未帶市／縣的簡稱（如 `台北`）在無歧義時補齊（`新竹`、`嘉義` 不補）。
- **中文數字**：接受半形／全形阿拉伯數字、中文數字（含 `廿`、`卅`、`拾`、大寫 `壹`…）、`地下N`、`BN`、`-N`；`三百零五`=305。輸出一律用 `二十`、`二十一`（不用 `廿`），負數輸出 `地下N`。`tw_int_to_cn` 範圍 `-99..=99999`，超出回 SQLSTATE 22023。
- **parse JSONB schema**：固定 16 個鍵，缺漏為 `null`，方便 `->` 取值：`zip, city, district, village, neighborhood, road, section, lane, alley, sub_alley, number, sub_number, floor, sub_floor, room, rest`。
  - 文字鍵：zip、city、district、village、road、lane、alley、sub_alley、number、sub_number、room、rest；數字鍵：neighborhood、section、floor、sub_floor（地下室為負數）。
  - lane／alley／number／sub_number 以阿拉伯數字文字輸出（中文數字會轉成阿拉伯數字）。
  - `rest` 收錄無法歸類的尾端文字；解析不會丟錯。
  - 路名中的中文數字保留（`成功二路`）；`前鎮區`、`新市區` 這類名稱內含 `鎮`／`市` 時以 `區` 為準。
- **normalize 輸出**：`city + district + road + 中文段數 + 段 + 巷 + 弄 + 衖 + 號 [之 sub_number] + 樓 [之 sub_floor] + [,] + 室`。
  - 不輸出 zip、村里、鄰（常被省略）。
  - 樓層用阿拉伯數字；地下室輸出 `地下N樓`。
  - `號之N` 後面接樓層或室時加 `,` 以免 `之2`+`5樓` 看起來像 `之25樓`；`樓之N` 後面接室時同樣加 `,`。
  - 原文沒寫的行政區不會補（無門牌資料庫），所以有寫／沒寫行政區的兩筆正規化字串仍可能不同。
  - 無法歸類的 `rest` 會附在尾端。
- **address_key**：`city|district|road|section|lane|alley|sub_alley|number|sub_number|floor|sub_floor|room`，共 12 欄、11 個 `|`；缺漏為空字串；section 用阿拉伯數字；地下室 floor 為負數。zip、村里、鄰不列入。

## 第二層規則
- TM2 正算／反算：GRS80（a = 6378137.0、b = 6356752.314245），k0 = 0.9999，dx = 250000，dy = 0，zone 121（本島）或 119（澎湖金馬），其他 zone 回 22023。
- 採用 Snyder 級數；反算後再以正算做最多 3 次牛頓修正（確定性），來回誤差遠小於 1e-6 m。
- 輸出四捨五入：經緯度 9 位小數，x/y 4 位小數。
- 參考值：台北 101 WGS84 (25.033964, 121.564468) 的精確 TM2-121 為 **x = 306962.3199、y = 2769658.2227**，與 PostGIS 3.7 `ST_Transform(4326→3826)` 一致。需求草稿中的 ≈306954.8 / ≈2769635.7 與精確值相差約 23 m，應視為近似值。
- 金門 (24.4367, 118.3186) zone 119 → x = 180908.1443、y = 2703557.7519（與 PostGIS 3825 一致）。
- `tw_in_bounds`：聯集矩形——本島含綠島蘭嶼 lat 21.80–25.40 / lon 119.90–122.10、澎湖 23.10–23.85 / 119.30–119.75、金門 24.35–24.55 / 118.20–118.55、馬祖 25.90–26.40 / 119.85–120.55、東沙 20.60–20.80 / 116.65–116.80、太平島 10.30–10.45 / 114.30–114.45。可抓出 (0,0) 與經緯度寫反。
- `dms_to_dd`：支援 `° ' "`、`d m s`、`度分秒`、空白分隔、前綴或後綴 N/S/E/W、前綴正負號、純十進位；S/W 為負。格式錯誤、分或秒 ≥ 60、重複半球回 22023。

## 第三層規則
- Haversine 使用 IUGG 平均半徑 R = 6371008.8 m。
- bearing 為起始方位角，範圍 [0, 360)。
- bbox：緯度方向用 `r / R`；經度方向用範圍內最大 |lat| 的 cos，確保整個圓都在框內；接近極點時經度取全幅。radius < 0 回 22023。輸出四捨五入到 9 位小數。
- point_in_polygon：JSON 陣列，元素為 `[lat, lon]`；開環或閉環皆可；至少 3 個頂點；點在邊界或頂點上回 `true`；結構錯誤回 22023。
- geohash：標準 Base32，precision 1..=12；decode 接受大小寫，長度 1..=12；輸出中心點與邊界，四捨五入到 9 位小數。

## 錯誤
所有參數錯誤都以 `ereport(ERROR, ERRCODE_INVALID_PARAMETER_VALUE)` 回報，SQLSTATE `22023`，訊息前綴 `shanyang: `。
