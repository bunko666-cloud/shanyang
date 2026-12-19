-- 台灣長鬃山羊 shanyang 0.1.0 — PostgreSQL 19.0 功能驗證（地址皆為公開地標／合成範例）
\set ON_ERROR_STOP off
\pset pager off
BEGIN;
SET LOCAL statement_timeout = '30s';
SET LOCAL temp_file_limit = '64MB';

CREATE TEMP TABLE chk(id serial, item text, ok boolean, got text, expected text);
CREATE FUNCTION pg_temp.ck(item text, got text, expected text) RETURNS void LANGUAGE sql AS
$$ INSERT INTO chk(item, ok, got, expected) VALUES (item, got IS NOT DISTINCT FROM expected, got, expected) $$;
CREATE FUNCTION pg_temp.ck_true(item text, got boolean) RETURNS void LANGUAGE sql AS
$$ INSERT INTO chk(item, ok, got, expected) VALUES (item, got IS TRUE, got::text, 'true') $$;
CREATE FUNCTION pg_temp.ck_err(item text, stmt text, want_state text) RETURNS void LANGUAGE plpgsql AS $$
DECLARE st text;
BEGIN
  BEGIN
    EXECUTE stmt;
    st := 'no error';
  EXCEPTION WHEN OTHERS THEN
    st := SQLSTATE;
  END;
  INSERT INTO chk(item, ok, got, expected) VALUES (item, st = want_state, st, want_state);
END $$;

\echo === T02 catalog ===
SELECT pg_temp.ck('catalog: 16 shanyang functions', count(*)::text, '16') FROM pg_proc WHERE proname LIKE 'shanyang\_%';
SELECT pg_temp.ck('catalog: all IMMUTABLE', count(*)::text, '16') FROM pg_proc WHERE proname LIKE 'shanyang\_%' AND provolatile = 'i';
SELECT pg_temp.ck('catalog: all PARALLEL SAFE', count(*)::text, '16') FROM pg_proc WHERE proname LIKE 'shanyang\_%' AND proparallel = 's';
SELECT pg_temp.ck('catalog: all STRICT', count(*)::text, '16') FROM pg_proc WHERE proname LIKE 'shanyang\_%' AND proisstrict;
SELECT pg_temp.ck('catalog: no PostGIS dependency', count(*)::text, '0') FROM pg_depend d JOIN pg_extension e ON e.oid = d.refobjid WHERE e.extname = 'postgis' AND d.objid IN (SELECT oid FROM pg_proc WHERE proname LIKE 'shanyang\_%');
SELECT pg_temp.ck('catalog: extension version', extversion, '0.1.0') FROM pg_extension WHERE extname = 'shanyang';
SELECT p.proname, p.provolatile, p.proparallel, p.proisstrict, pg_get_function_arguments(p.oid) AS args, pg_get_function_result(p.oid) AS result
FROM pg_proc p WHERE proname LIKE 'shanyang\_%' ORDER BY 1;

\echo === T03 cn_to_int ===
SELECT pg_temp.ck('cn_to_int 四', shanyang_tw_cn_to_int('四')::text, '4');
SELECT pg_temp.ck('cn_to_int 十二', shanyang_tw_cn_to_int('十二')::text, '12');
SELECT pg_temp.ck('cn_to_int 廿一', shanyang_tw_cn_to_int('廿一')::text, '21');
SELECT pg_temp.ck('cn_to_int 卅五', shanyang_tw_cn_to_int('卅五')::text, '35');
SELECT pg_temp.ck('cn_to_int 三百零五', shanyang_tw_cn_to_int('三百零五')::text, '305');
SELECT pg_temp.ck('cn_to_int １２３', shanyang_tw_cn_to_int('１２３')::text, '123');
SELECT pg_temp.ck('cn_to_int 十', shanyang_tw_cn_to_int('十')::text, '10');
SELECT pg_temp.ck('cn_to_int 一百零五', shanyang_tw_cn_to_int('一百零五')::text, '105');
SELECT pg_temp.ck('cn_to_int 一千零五', shanyang_tw_cn_to_int('一千零五')::text, '1005');
SELECT pg_temp.ck('cn_to_int 地下一', shanyang_tw_cn_to_int('地下一')::text, '-1');
SELECT pg_temp.ck('cn_to_int B1', shanyang_tw_cn_to_int('B1')::text, '-1');
SELECT pg_temp.ck('cn_to_int b2', shanyang_tw_cn_to_int('b2')::text, '-2');
SELECT pg_temp.ck('cn_to_int 地下二樓', shanyang_tw_cn_to_int('地下二樓')::text, '-2');
SELECT pg_temp.ck('cn_to_int Ｂ３', shanyang_tw_cn_to_int('Ｂ３')::text, '-3');
SELECT pg_temp.ck('cn_to_int NULL', shanyang_tw_cn_to_int(NULL)::text, NULL);
SELECT pg_temp.ck_err('cn_to_int abc -> 22023', $$SELECT shanyang_tw_cn_to_int('abc')$$, '22023');
SELECT pg_temp.ck_err('cn_to_int empty -> 22023', $$SELECT shanyang_tw_cn_to_int('')$$, '22023');
SELECT pg_temp.ck_err('cn_to_int 1二 mixed -> 22023', $$SELECT shanyang_tw_cn_to_int('1二')$$, '22023');

\echo === T04 int_to_cn ===
SELECT pg_temp.ck('int_to_cn 1', shanyang_tw_int_to_cn(1), '一');
SELECT pg_temp.ck('int_to_cn 4', shanyang_tw_int_to_cn(4), '四');
SELECT pg_temp.ck('int_to_cn 10', shanyang_tw_int_to_cn(10), '十');
SELECT pg_temp.ck('int_to_cn 12', shanyang_tw_int_to_cn(12), '十二');
SELECT pg_temp.ck('int_to_cn 21', shanyang_tw_int_to_cn(21), '二十一');
SELECT pg_temp.ck('int_to_cn 105', shanyang_tw_int_to_cn(105), '一百零五');
SELECT pg_temp.ck('int_to_cn 110', shanyang_tw_int_to_cn(110), '一百一十');
SELECT pg_temp.ck('int_to_cn 1010', shanyang_tw_int_to_cn(1010), '一千零一十');
SELECT pg_temp.ck('int_to_cn 10001', shanyang_tw_int_to_cn(10001), '一萬零一');
SELECT pg_temp.ck('int_to_cn 99999', shanyang_tw_int_to_cn(99999), '九萬九千九百九十九');
SELECT pg_temp.ck('int_to_cn -1', shanyang_tw_int_to_cn(-1), '地下一');
SELECT pg_temp.ck('int_to_cn NULL', shanyang_tw_int_to_cn(NULL), NULL);
SELECT pg_temp.ck('roundtrip 1..9999 + negatives', count(*)::text, '0') FROM (SELECT g FROM generate_series(1, 9999) g UNION ALL SELECT generate_series(-99, -1)) s WHERE shanyang_tw_cn_to_int(shanyang_tw_int_to_cn(g)) <> g;
SELECT pg_temp.ck_err('int_to_cn 100000 -> 22023', $$SELECT shanyang_tw_int_to_cn(100000)$$, '22023');
SELECT pg_temp.ck_err('int_to_cn -100 -> 22023', $$SELECT shanyang_tw_int_to_cn(-100)$$, '22023');

\echo === T05 city_normalize ===
SELECT pg_temp.ck('city 台北市', shanyang_tw_city_normalize('台北市'), '臺北市');
SELECT pg_temp.ck('city 臺北市', shanyang_tw_city_normalize('臺北市'), '臺北市');
SELECT pg_temp.ck('city 台北縣', shanyang_tw_city_normalize('台北縣'), '新北市');
SELECT pg_temp.ck('city 臺北縣板橋市', shanyang_tw_city_normalize('臺北縣板橋市'), '新北市板橋區');
SELECT pg_temp.ck('city 台北縣板橋市文化路', shanyang_tw_city_normalize('台北縣板橋市文化路'), '新北市板橋區文化路');
SELECT pg_temp.ck('city 桃園縣中壢市', shanyang_tw_city_normalize('桃園縣中壢市'), '桃園市中壢區');
SELECT pg_temp.ck('city 台中縣豐原市', shanyang_tw_city_normalize('台中縣豐原市'), '臺中市豐原區');
SELECT pg_temp.ck('city 台中市', shanyang_tw_city_normalize('台中市'), '臺中市');
SELECT pg_temp.ck('city 台南縣永康市', shanyang_tw_city_normalize('台南縣永康市'), '臺南市永康區');
SELECT pg_temp.ck('city 高雄縣鳳山市', shanyang_tw_city_normalize('高雄縣鳳山市'), '高雄市鳳山區');
SELECT pg_temp.ck('city 台東縣', shanyang_tw_city_normalize('台東縣'), '臺東縣');
SELECT pg_temp.ck('city 新竹市 preserved', shanyang_tw_city_normalize('新竹市'), '新竹市');
SELECT pg_temp.ck('city 嘉義市 preserved', shanyang_tw_city_normalize('嘉義市'), '嘉義市');
SELECT pg_temp.ck('city fullwidth space', shanyang_tw_city_normalize('　台北市 '), '臺北市');
SELECT pg_temp.ck('city NULL', shanyang_tw_city_normalize(NULL), NULL);

\echo === T06 parse ===
SELECT shanyang_parse_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２') AS sample_parse;
SELECT pg_temp.ck('parse fixed 16 keys', (SELECT count(*)::text FROM jsonb_object_keys(shanyang_parse_tw_address('x'))), '16');
SELECT pg_temp.ck('parse fullwidth lane', shanyang_parse_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２')->>'lane', '216');
SELECT pg_temp.ck('parse section', shanyang_parse_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２')->>'section', '4');
SELECT pg_temp.ck('parse 3F-2 floor', shanyang_parse_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２')->>'floor', '3');
SELECT pg_temp.ck('parse 3F-2 sub_floor', shanyang_parse_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２')->>'sub_floor', '2');
SELECT pg_temp.ck('parse zip3', shanyang_parse_tw_address('106台北市大安區復興南路一段390號2樓之1')->>'zip', '106');
SELECT pg_temp.ck('parse zip6', shanyang_parse_tw_address('106439台北市大安區復興南路一段390號')->>'zip', '106439');
SELECT pg_temp.ck('parse zip5', shanyang_parse_tw_address('10643 台北市大安區復興南路一段390號')->>'zip', '10643');
SELECT pg_temp.ck('parse zip6', shanyang_parse_tw_address('111036臺北市士林區陽明里5鄰仰德大道三段12號')->>'zip', '111036');
SELECT pg_temp.ck('parse village', shanyang_parse_tw_address('111036臺北市士林區陽明里5鄰仰德大道三段12號')->>'village', '陽明里');
SELECT pg_temp.ck('parse neighborhood', shanyang_parse_tw_address('111036臺北市士林區陽明里5鄰仰德大道三段12號')->>'neighborhood', '5');
SELECT pg_temp.ck('parse 號之2 sub_number', shanyang_parse_tw_address('新北市板橋區文化路一段１８８巷７弄３號之２，５樓')->>'sub_number', '2');
SELECT pg_temp.ck('parse ，５樓 floor', shanyang_parse_tw_address('新北市板橋區文化路一段１８８巷７弄３號之２，５樓')->>'floor', '5');
SELECT pg_temp.ck('parse 3-2號 sub_number', shanyang_parse_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1')->>'sub_number', '2');
SELECT pg_temp.ck('parse B1 floor', shanyang_parse_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1')->>'floor', '-1');
SELECT pg_temp.ck('parse old county city->district', shanyang_parse_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1')->>'district', '板橋區');
SELECT pg_temp.ck('parse 地下二樓', shanyang_parse_tw_address('高雄市前鎮區成功二路25號地下二樓')->>'floor', '-2');
SELECT pg_temp.ck('parse 前鎮區 district', shanyang_parse_tw_address('高雄市前鎮區成功二路25號地下二樓')->>'district', '前鎮區');
SELECT pg_temp.ck('parse 成功二路 road', shanyang_parse_tw_address('高雄市前鎮區成功二路25號地下二樓')->>'road', '成功二路');
SELECT pg_temp.ck('parse room 室', shanyang_parse_tw_address('台中市西屯區台灣大道三段99號12樓之3 1203室')->>'room', '1203');
SELECT pg_temp.ck('parse 縣轄市 district', shanyang_parse_tw_address('嘉義縣朴子市文化北路1號')->>'district', '朴子市');
SELECT pg_temp.ck('parse numeric types', jsonb_typeof(shanyang_parse_tw_address('台北市中山路1號2樓')->'floor'), 'number');
SELECT pg_temp.ck('parse NULL', shanyang_parse_tw_address(NULL)::text, NULL);
SELECT pg_temp.ck('parse empty -> all null', (SELECT count(*)::text FROM jsonb_each(shanyang_parse_tw_address('')) WHERE value <> 'null'::jsonb), '0');

\echo === T07 normalize ===
SELECT pg_temp.ck('normalize no district', shanyang_normalize_tw_address('台北市忠孝東路4段216巷27弄1號3樓之2'), '臺北市忠孝東路四段216巷27弄1號3樓之2');
SELECT pg_temp.ck('normalize fullwidth', shanyang_normalize_tw_address('臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２'), '臺北市大安區忠孝東路四段216巷27弄1號3樓之2');
SELECT pg_temp.ck('normalize zip stripped + 樓之', shanyang_normalize_tw_address('106台北市大安區復興南路一段390號2樓之1'), '臺北市大安區復興南路一段390號2樓之1');
SELECT pg_temp.ck('normalize sub_number + floor', shanyang_normalize_tw_address('新北市板橋區文化路一段１８８巷７弄３號之２，５樓'), '新北市板橋區文化路一段188巷7弄3號之2,5樓');
SELECT pg_temp.ck('normalize old county + B1', shanyang_normalize_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1'), '新北市板橋區文化路一段188巷7弄3號之2,地下1樓');
SELECT pg_temp.ck('normalize basement', shanyang_normalize_tw_address('高雄市前鎮區成功二路25號地下二樓'), '高雄市前鎮區成功二路25號地下2樓');
SELECT pg_temp.ck('normalize room', shanyang_normalize_tw_address('台中市西屯區台灣大道三段99號12樓之3 1203室'), '臺中市西屯區台灣大道三段99號12樓之3,1203室');
SELECT pg_temp.ck('normalize idempotent', shanyang_normalize_tw_address(shanyang_normalize_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1')), shanyang_normalize_tw_address('台北縣板橋市文化路1段188巷7弄3-2號B1'));
SELECT pg_temp.ck('normalize NULL', shanyang_normalize_tw_address(NULL), NULL);

\echo === T08 address_key ===
SELECT pg_temp.ck('key value', shanyang_tw_address_key('106台北市大安區復興南路一段390號2樓之1'), '臺北市|大安區|復興南路|1||||390||2|1|');
SELECT pg_temp.ck('key same unit equal', shanyang_tw_address_key('106台北市大安區復興南路一段390號2樓之1'), shanyang_tw_address_key('臺北市大安區復興南路１段３９０號２Ｆ-１'));
SELECT pg_temp.ck('key village/zip variants equal', shanyang_tw_address_key('111036臺北市士林區陽明里5鄰仰德大道三段12號'), shanyang_tw_address_key('台北市士林區仰德大道3段12號'));
SELECT pg_temp.ck('key old county equal', shanyang_tw_address_key('台北縣板橋市文化路1段188巷7弄3-2號'), shanyang_tw_address_key('新北市板橋區文化路一段１８８巷７弄３號之２'));
SELECT pg_temp.ck('key different floor differs', (shanyang_tw_address_key('台北市大安區復興南路一段390號2樓') <> shanyang_tw_address_key('台北市大安區復興南路一段390號3樓'))::text, 'true');
SELECT pg_temp.ck('key NULL', shanyang_tw_address_key(NULL), NULL);
-- cross-table JOIN demo
CREATE TEMP TABLE a1(id int, addr text);
CREATE TEMP TABLE a2(id int, addr text);
INSERT INTO a1 VALUES (1, '106台北市大安區復興南路一段390號2樓之1'), (2, '台北縣板橋市文化路1段188巷7弄3-2號'), (3, '高雄市前鎮區成功二路25號');
INSERT INTO a2 VALUES (10, '臺北市大安區復興南路１段３９０號２Ｆ-１'), (20, '新北市板橋區文化路一段１８８巷７弄３號之２'), (30, '高雄市前鎮區成功二路26號');
SELECT pg_temp.ck('key JOIN matches 2 pairs', count(*)::text, '2') FROM a1 JOIN a2 ON shanyang_tw_address_key(a1.addr) = shanyang_tw_address_key(a2.addr);

\echo === T09 TWD97 <-> WGS84 ===
SELECT shanyang_wgs84_to_twd97(25.033964, 121.564468) AS taipei101_twd97, shanyang_twd97_to_wgs84(306962.31994202593, 2769658.2226569955) AS taipei101_wgs84;
SELECT pg_temp.ck('101 -> TWD97 x', shanyang_wgs84_to_twd97(25.033964, 121.564468)->>'x', '306962.3199');
SELECT pg_temp.ck('101 -> TWD97 y', shanyang_wgs84_to_twd97(25.033964, 121.564468)->>'y', '2769658.2227');
SELECT pg_temp.ck('101 default zone = 121', shanyang_wgs84_to_twd97(25.033964, 121.564468)::text, shanyang_wgs84_to_twd97(25.033964, 121.564468, 121)::text);
SELECT pg_temp.ck('TWD97 -> 101 lat', round((shanyang_twd97_to_wgs84(306962.31994202593, 2769658.2226569955)->>'lat')::numeric, 8)::text, '25.03396400');
SELECT pg_temp.ck('TWD97 -> 101 lon', round((shanyang_twd97_to_wgs84(306962.31994202593, 2769658.2226569955)->>'lon')::numeric, 8)::text, '121.56446800');
SELECT pg_temp.ck_true('101 round-trip < 1e-6 m', (
  SELECT shanyang_haversine_m(25.033964, 121.564468, (g->>'lat')::float8, (g->>'lon')::float8) < 1e-6
  FROM (SELECT shanyang_twd97_to_wgs84((t->>'x')::float8, (t->>'y')::float8) g FROM (SELECT shanyang_wgs84_to_twd97(25.033964, 121.564468) t) s) q));
SELECT pg_temp.ck_true('grid round-trip max < 1e-6 m (zone 121, 11x11 grid)', (
  SELECT max(shanyang_haversine_m(lat, lon, (g->>'lat')::float8, (g->>'lon')::float8)) < 1e-6
  FROM (SELECT 21.9 + i * 0.34 AS lat, 120.0 + j * 0.2 AS lon FROM generate_series(0, 10) i, generate_series(0, 10) j) p,
  LATERAL (SELECT shanyang_twd97_to_wgs84((t->>'x')::float8, (t->>'y')::float8, 121) g FROM (SELECT shanyang_wgs84_to_twd97(lat, lon, 121) t) s) q));
SELECT pg_temp.ck('Kinmen zone 119 x', round((shanyang_wgs84_to_twd97(24.4367, 118.3186, 119)->>'x')::numeric, 3)::text, '180908.144');
SELECT pg_temp.ck('Kinmen zone 119 y', round((shanyang_wgs84_to_twd97(24.4367, 118.3186, 119)->>'y')::numeric, 3)::text, '2703557.752');
SELECT pg_temp.ck('Penghu zone 119 x', round((shanyang_wgs84_to_twd97(23.5658, 119.5793, 119)->>'x')::numeric, 3)::text, '309135.659');
SELECT pg_temp.ck_true('Kinmen zone 119 round-trip < 1e-6 m', (
  SELECT shanyang_haversine_m(24.4367, 118.3186, (g->>'lat')::float8, (g->>'lon')::float8) < 1e-6
  FROM (SELECT shanyang_twd97_to_wgs84((t->>'x')::float8, (t->>'y')::float8, 119) g FROM (SELECT shanyang_wgs84_to_twd97(24.4367, 118.3186, 119) t) s) q));
SELECT pg_temp.ck('central meridian x = 250000', (shanyang_wgs84_to_twd97(24.0, 121.0)->>'x'), '250000.0');
SELECT pg_temp.ck('TWD97 NULL', shanyang_twd97_to_wgs84(NULL, 1)::text, NULL);
SELECT pg_temp.ck('WGS84 NULL zone', shanyang_wgs84_to_twd97(25, 121, NULL)::text, NULL);
SELECT pg_temp.ck_err('zone 120 -> 22023', $$SELECT shanyang_wgs84_to_twd97(25, 121, 120)$$, '22023');
SELECT pg_temp.ck_err('zone 0 inverse -> 22023', $$SELECT shanyang_twd97_to_wgs84(250000, 2700000, 0)$$, '22023');
SELECT pg_temp.ck_err('lat 91 -> 22023', $$SELECT shanyang_wgs84_to_twd97(91, 121)$$, '22023');
SELECT pg_temp.ck_err('lon 181 -> 22023', $$SELECT shanyang_wgs84_to_twd97(25, 181)$$, '22023');
SELECT pg_temp.ck_err('NaN x -> 22023', $$SELECT shanyang_twd97_to_wgs84('NaN'::float8, 2700000)$$, '22023');

\echo === T10 in_bounds ===
SELECT pg_temp.ck('bounds Taipei 101', shanyang_tw_in_bounds(25.033964, 121.564468)::text, 'true');
SELECT pg_temp.ck('bounds Penghu', shanyang_tw_in_bounds(23.5658, 119.5793)::text, 'true');
SELECT pg_temp.ck('bounds Kinmen', shanyang_tw_in_bounds(24.4367, 118.3186)::text, 'true');
SELECT pg_temp.ck('bounds Matsu', shanyang_tw_in_bounds(26.16, 119.94)::text, 'true');
SELECT pg_temp.ck('bounds Orchid Island', shanyang_tw_in_bounds(22.05, 121.55)::text, 'true');
SELECT pg_temp.ck('bounds (0,0)', shanyang_tw_in_bounds(0, 0)::text, 'false');
SELECT pg_temp.ck('bounds swapped lon/lat', shanyang_tw_in_bounds(121.564468, 25.033964)::text, 'false');
SELECT pg_temp.ck('bounds NULL', shanyang_tw_in_bounds(NULL, 121)::text, NULL);

\echo === T11 DMS ===
SELECT pg_temp.ck('dms 25°02''02.3"N', round(shanyang_dms_to_dd('25°02''02.3"N')::numeric, 7)::text, '25.0339722');
SELECT pg_temp.ck('dms 121°33''52.1"E', round(shanyang_dms_to_dd('121°33''52.1"E')::numeric, 7)::text, '121.5644722');
SELECT pg_temp.ck('dms 25d 2m 2.3s N', round(shanyang_dms_to_dd('25d 2m 2.3s N')::numeric, 7)::text, '25.0339722');
SELECT pg_temp.ck('dms 25 02 02.3 S', round(shanyang_dms_to_dd('25 02 02.3 S')::numeric, 7)::text, '-25.0339722');
SELECT pg_temp.ck('dms fullwidth', round(shanyang_dms_to_dd('２５°０２′０２．３″Ｎ')::numeric, 7)::text, '25.0339722');
SELECT pg_temp.ck('dms decimal degrees', shanyang_dms_to_dd('25.5')::text, '25.5');
SELECT pg_temp.ck('dms W prefix', shanyang_dms_to_dd('W 121 30 0')::text, '-121.5');
SELECT pg_temp.ck('dms NULL', shanyang_dms_to_dd(NULL)::text, NULL);
SELECT pg_temp.ck_err('dms abc -> 22023', $$SELECT shanyang_dms_to_dd('abc')$$, '22023');
SELECT pg_temp.ck_err('dms minutes 61 -> 22023', $$SELECT shanyang_dms_to_dd('25 61 00')$$, '22023');
SELECT pg_temp.ck_err('dms empty -> 22023', $$SELECT shanyang_dms_to_dd('')$$, '22023');

\echo === T12 haversine / bearing ===
SELECT shanyang_haversine_m(25.033964, 121.564468, 22.611694, 120.300028) AS taipei101_to_kh85_m,
       shanyang_bearing_deg(25.033964, 121.564468, 22.611694, 120.300028) AS bearing;
SELECT pg_temp.ck('haversine 101 <-> 85 (sphere)', round(shanyang_haversine_m(25.033964, 121.564468, 22.611694, 120.300028)::numeric, 3)::text, '298472.143');
SELECT pg_temp.ck('haversine same point', shanyang_haversine_m(25, 121, 25, 121)::text, '0');
SELECT pg_temp.ck('haversine symmetric', shanyang_haversine_m(25.033964, 121.564468, 22.611694, 120.300028)::text, shanyang_haversine_m(22.611694, 120.300028, 25.033964, 121.564468)::text);
SELECT pg_temp.ck('haversine NULL', shanyang_haversine_m(25, 121, NULL, 121)::text, NULL);
SELECT pg_temp.ck_err('haversine lat 91 -> 22023', $$SELECT shanyang_haversine_m(91, 0, 0, 0)$$, '22023');
SELECT pg_temp.ck_err('haversine lon -181 -> 22023', $$SELECT shanyang_haversine_m(0, 0, 0, -181)$$, '22023');
SELECT pg_temp.ck('bearing north', round(shanyang_bearing_deg(0, 0, 1, 0)::numeric, 6)::text, '0.000000');
SELECT pg_temp.ck('bearing east', round(shanyang_bearing_deg(0, 0, 0, 1)::numeric, 6)::text, '90.000000');
SELECT pg_temp.ck('bearing south', round(shanyang_bearing_deg(0, 0, -1, 0)::numeric, 6)::text, '180.000000');
SELECT pg_temp.ck('bearing west', round(shanyang_bearing_deg(0, 0, 0, -1)::numeric, 6)::text, '270.000000');
SELECT pg_temp.ck_true('bearing in [0,360)', shanyang_bearing_deg(25.033964, 121.564468, 22.611694, 120.300028) >= 0 AND shanyang_bearing_deg(25.033964, 121.564468, 22.611694, 120.300028) < 360);
SELECT pg_temp.ck_err('bearing bad lat -> 22023', $$SELECT shanyang_bearing_deg(0, 0, -91, 0)$$, '22023');

\echo === T13 bbox ===
SELECT shanyang_bbox_deg(25.033964, 121.564468, 1000) AS bbox_1km;
SELECT pg_temp.ck_true('bbox contains center', (b->>'min_lat')::float8 < 25.033964 AND (b->>'max_lat')::float8 > 25.033964 AND (b->>'min_lon')::float8 < 121.564468 AND (b->>'max_lon')::float8 > 121.564468) FROM (SELECT shanyang_bbox_deg(25.033964, 121.564468, 1000) b) s;
SELECT pg_temp.ck_true('bbox contains all circle points within radius', (
  SELECT bool_and(la BETWEEN (b->>'min_lat')::float8 - 1e-8 AND (b->>'max_lat')::float8 + 1e-8 AND lo BETWEEN (b->>'min_lon')::float8 - 1e-8 AND (b->>'max_lon')::float8 + 1e-8)
  FROM (SELECT shanyang_bbox_deg(25.033964, 121.564468, 5000) b) s,
  LATERAL (SELECT 25.033964 + 5000/6371008.8*180/pi()*cos(radians(k)) AS la, 121.564468 + 5000/6371008.8*180/pi()*sin(radians(k))/cos(radians(25.033964)) AS lo FROM generate_series(0, 359) k) p));
SELECT pg_temp.ck('bbox radius 0 degenerates', shanyang_bbox_deg(25, 121, 0)::text, '{"max_lat": 25.0, "max_lon": 121.0, "min_lat": 25.0, "min_lon": 121.0}');
SELECT pg_temp.ck('bbox NULL', shanyang_bbox_deg(25, 121, NULL)::text, NULL);
SELECT pg_temp.ck_err('bbox radius -1 -> 22023', $$SELECT shanyang_bbox_deg(25, 121, -1)$$, '22023');
SELECT pg_temp.ck_err('bbox bad lon -> 22023', $$SELECT shanyang_bbox_deg(25, 200, 10)$$, '22023');

\echo === T14 point_in_polygon ===
SELECT pg_temp.ck('pip inside', shanyang_point_in_polygon(5, 5, '[[0,0],[0,10],[10,10],[10,0]]')::text, 'true');
SELECT pg_temp.ck('pip outside', shanyang_point_in_polygon(15, 5, '[[0,0],[0,10],[10,10],[10,0]]')::text, 'false');
SELECT pg_temp.ck('pip on edge', shanyang_point_in_polygon(0, 5, '[[0,0],[0,10],[10,10],[10,0]]')::text, 'true');
SELECT pg_temp.ck('pip on vertex', shanyang_point_in_polygon(10, 10, '[[0,0],[0,10],[10,10],[10,0]]')::text, 'true');
SELECT pg_temp.ck('pip closed ring', shanyang_point_in_polygon(5, 5, '[[0,0],[0,10],[10,10],[10,0],[0,0]]')::text, 'true');
SELECT pg_temp.ck('pip concave inside', shanyang_point_in_polygon(1, 1, '[[0,0],[0,4],[2,4],[2,2],[4,2],[4,0]]')::text, 'true');
SELECT pg_temp.ck('pip concave notch outside', shanyang_point_in_polygon(3, 3, '[[0,0],[0,4],[2,4],[2,2],[4,2],[4,0]]')::text, 'false');
SELECT pg_temp.ck('pip Taipei inside box', shanyang_point_in_polygon(25.033964, 121.564468, '[[24.9,121.4],[24.9,121.7],[25.2,121.7],[25.2,121.4]]')::text, 'true');
SELECT pg_temp.ck('pip NULL', shanyang_point_in_polygon(5, 5, NULL)::text, NULL);
SELECT pg_temp.ck_err('pip 2 vertices -> 22023', $$SELECT shanyang_point_in_polygon(5, 5, '[[0,0],[1,1]]')$$, '22023');
SELECT pg_temp.ck_err('pip object -> 22023', $$SELECT shanyang_point_in_polygon(5, 5, '{"a":1}')$$, '22023');
SELECT pg_temp.ck_err('pip string coord -> 22023', $$SELECT shanyang_point_in_polygon(5, 5, '[[0,0],[0,"x"],[1,1]]')$$, '22023');
SELECT pg_temp.ck_err('pip 3-tuple vertex -> 22023', $$SELECT shanyang_point_in_polygon(5, 5, '[[0,0,0],[0,1],[1,1]]')$$, '22023');

\echo === T15 geohash ===
SELECT shanyang_geohash_encode(25.033964, 121.564468) AS taipei101_geohash7, shanyang_geohash_decode('wsqqqm2') AS decode_wsqqqm2;
SELECT pg_temp.ck('geohash u4pruydqqvj', shanyang_geohash_encode(57.64911, 10.40744, 11), 'u4pruydqqvj');
SELECT pg_temp.ck('geohash ezs42', shanyang_geohash_encode(42.6, -5.6, 5), 'ezs42');
SELECT pg_temp.ck('geohash 101 default precision 7', shanyang_geohash_encode(25.033964, 121.564468), 'wsqqqm2');
SELECT pg_temp.ck('geohash 101 precision 9', shanyang_geohash_encode(25.033964, 121.564468, 9), 'wsqqqm293');
SELECT pg_temp.ck_true('geohash decode center within cell', (
  SELECT shanyang_haversine_m(25.033964, 121.564468, (d->>'lat')::float8, (d->>'lon')::float8) < 5
  FROM (SELECT shanyang_geohash_decode(shanyang_geohash_encode(25.033964, 121.564468, 9)) d) s));
SELECT pg_temp.ck_true('geohash decode bounds contain point', (
  SELECT 25.033964 BETWEEN (d->>'min_lat')::float8 AND (d->>'max_lat')::float8 AND 121.564468 BETWEEN (d->>'min_lon')::float8 AND (d->>'max_lon')::float8
  FROM (SELECT shanyang_geohash_decode('wsqqqm2') d) s));
SELECT pg_temp.ck('geohash decode ezs42 lat', round((shanyang_geohash_decode('ezs42')->>'lat')::numeric, 3)::text, '42.605');
SELECT pg_temp.ck('geohash uppercase accepted', shanyang_geohash_decode('EZS42')::text, shanyang_geohash_decode('ezs42')::text);
SELECT pg_temp.ck('geohash NULL', shanyang_geohash_decode(NULL)::text, NULL);
SELECT pg_temp.ck_err('geohash precision 0 -> 22023', $$SELECT shanyang_geohash_encode(0, 0, 0)$$, '22023');
SELECT pg_temp.ck_err('geohash precision 13 -> 22023', $$SELECT shanyang_geohash_encode(0, 0, 13)$$, '22023');
SELECT pg_temp.ck_err('geohash decode empty -> 22023', $$SELECT shanyang_geohash_decode('')$$, '22023');
SELECT pg_temp.ck_err('geohash decode invalid char a -> 22023', $$SELECT shanyang_geohash_decode('ezs4a')$$, '22023');
SELECT pg_temp.ck_err('geohash decode too long -> 22023', $$SELECT shanyang_geohash_decode('0123456789bcd')$$, '22023');

\echo === T16 usable in index expression / generated column ===
CREATE TEMP TABLE addr_demo(id int, addr text, k text GENERATED ALWAYS AS (shanyang_tw_address_key(addr)) STORED);
INSERT INTO addr_demo(id, addr) VALUES (1, '台北市大安區復興南路一段390號'), (2, '臺北市大安區復興南路１段３９０號');
CREATE INDEX ON addr_demo (shanyang_normalize_tw_address(addr));
SELECT pg_temp.ck('generated key column equal', count(DISTINCT k)::text, '1') FROM addr_demo;

\echo === SUMMARY ===
SELECT id, CASE WHEN ok THEN 'PASS' ELSE 'FAIL' END AS status, item, got, expected FROM chk ORDER BY id;
SELECT count(*) AS total, count(*) FILTER (WHERE ok) AS passed, count(*) FILTER (WHERE NOT ok) AS failed FROM chk;
ROLLBACK;
