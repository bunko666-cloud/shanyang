
//! 台灣長鬃山羊 (shanyang) 0.1.0 — Taiwan address parsing/normalization, TWD97 TM2 <-> WGS84
//! geodetic conversion and lightweight spatial functions, without PostGIS.
//! All public functions are IMMUTABLE + PARALLEL SAFE pure functions.

use pgrx::prelude::*;

mod address;
mod geo;

::pgrx::pg_module_magic!(name, version);

fn fail(msg: String) -> ! {
    ereport!(
        ERROR,
        PgSqlErrorCode::ERRCODE_INVALID_PARAMETER_VALUE,
        format!("shanyang: {msg}")
    );
}

fn ok<T>(r: Result<T, address::ParamError>) -> T {
    match r {
        Ok(v) => v,
        Err(address::ParamError(m)) => fail(m),
    }
}

// ---------------- Layer 1
#[pg_extern(immutable, parallel_safe)]
fn shanyang_tw_cn_to_int(val: &str) -> i32 {
    ok(address::tw_cn_to_int(val))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_tw_int_to_cn(val: i32) -> String {
    ok(address::tw_int_to_cn(val))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_tw_city_normalize(val: &str) -> String {
    address::tw_city_normalize(val)
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_parse_tw_address(addr: &str) -> pgrx::JsonB {
    pgrx::JsonB(address::parse_address(addr).to_json())
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_normalize_tw_address(addr: &str) -> String {
    address::parse_address(addr).normalized()
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_tw_address_key(addr: &str) -> String {
    address::parse_address(addr).key()
}

// ---------------- Layer 2
#[pg_extern(immutable, parallel_safe)]
fn shanyang_twd97_to_wgs84(x: f64, y: f64, zone: default!(i32, "121")) -> pgrx::JsonB {
    pgrx::JsonB(ok(geo::twd97_to_wgs84_json(x, y, zone)))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_wgs84_to_twd97(lat: f64, lon: f64, zone: default!(i32, "121")) -> pgrx::JsonB {
    pgrx::JsonB(ok(geo::wgs84_to_twd97_json(lat, lon, zone)))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_tw_in_bounds(lat: f64, lon: f64) -> bool {
    geo::tw_in_bounds(lat, lon)
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_dms_to_dd(dms: &str) -> f64 {
    ok(geo::dms_to_dd(dms))
}

// ---------------- Layer 3
#[pg_extern(immutable, parallel_safe)]
fn shanyang_haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    ok(geo::haversine_m(lat1, lon1, lat2, lon2))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_bearing_deg(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    ok(geo::bearing_deg(lat1, lon1, lat2, lon2))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_bbox_deg(lat: f64, lon: f64, radius_m: f64) -> pgrx::JsonB {
    pgrx::JsonB(ok(geo::bbox_deg(lat, lon, radius_m)))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_point_in_polygon(lat: f64, lon: f64, polygon: pgrx::JsonB) -> bool {
    ok(geo::point_in_polygon(lat, lon, &polygon.0))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_geohash_encode(lat: f64, lon: f64, precision: default!(i32, "7")) -> String {
    ok(geo::geohash_encode(lat, lon, precision))
}

#[pg_extern(immutable, parallel_safe)]
fn shanyang_geohash_decode(hash: &str) -> pgrx::JsonB {
    pgrx::JsonB(ok(geo::geohash_decode(hash)))
}

#[cfg(test)]
mod tests {
    use crate::address::*;
    use crate::geo::*;
    use serde_json::json;

    #[test]
    fn cn_to_int_basic() {
        assert_eq!(tw_cn_to_int("四").unwrap(), 4);
        assert_eq!(tw_cn_to_int("十二").unwrap(), 12);
        assert_eq!(tw_cn_to_int("廿一").unwrap(), 21);
        assert_eq!(tw_cn_to_int("卅五").unwrap(), 35);
        assert_eq!(tw_cn_to_int("三百零五").unwrap(), 305);
        assert_eq!(tw_cn_to_int("１２３").unwrap(), 123);
        assert_eq!(tw_cn_to_int("十").unwrap(), 10);
        assert_eq!(tw_cn_to_int("二十").unwrap(), 20);
        assert_eq!(tw_cn_to_int("一百零五").unwrap(), 105);
        assert_eq!(tw_cn_to_int("一千零五").unwrap(), 1005);
        assert_eq!(tw_cn_to_int("一萬零一").unwrap(), 10001);
    }

    #[test]
    fn cn_to_int_basement_and_errors() {
        assert_eq!(tw_cn_to_int("地下一").unwrap(), -1);
        assert_eq!(tw_cn_to_int("B1").unwrap(), -1);
        assert_eq!(tw_cn_to_int("b2").unwrap(), -2);
        assert_eq!(tw_cn_to_int("地下二樓").unwrap(), -2);
        assert_eq!(tw_cn_to_int("Ｂ３").unwrap(), -3);
        assert!(tw_cn_to_int("abc").is_err());
        assert!(tw_cn_to_int("").is_err());
        assert!(tw_cn_to_int("1二").is_err());
        assert!(tw_cn_to_int("B0").is_err());
    }

    #[test]
    fn int_to_cn() {
        assert_eq!(tw_int_to_cn(1).unwrap(), "一");
        assert_eq!(tw_int_to_cn(4).unwrap(), "四");
        assert_eq!(tw_int_to_cn(10).unwrap(), "十");
        assert_eq!(tw_int_to_cn(12).unwrap(), "十二");
        assert_eq!(tw_int_to_cn(20).unwrap(), "二十");
        assert_eq!(tw_int_to_cn(21).unwrap(), "二十一");
        assert_eq!(tw_int_to_cn(105).unwrap(), "一百零五");
        assert_eq!(tw_int_to_cn(110).unwrap(), "一百一十");
        assert_eq!(tw_int_to_cn(1005).unwrap(), "一千零五");
        assert_eq!(tw_int_to_cn(1010).unwrap(), "一千零一十");
        assert_eq!(tw_int_to_cn(10001).unwrap(), "一萬零一");
        assert_eq!(tw_int_to_cn(99999).unwrap(), "九萬九千九百九十九");
        assert_eq!(tw_int_to_cn(-1).unwrap(), "地下一");
        assert!(tw_int_to_cn(100000).is_err());
        assert!(tw_int_to_cn(-100).is_err());
    }

    #[test]
    fn cn_roundtrip() {
        for v in 1..=99999 {
            assert_eq!(tw_cn_to_int(&tw_int_to_cn(v).unwrap()).unwrap(), v);
        }
        for v in -99..0 {
            assert_eq!(tw_cn_to_int(&tw_int_to_cn(v).unwrap()).unwrap(), v);
        }
    }

    #[test]
    fn city_normalize() {
        assert_eq!(tw_city_normalize("台北市"), "臺北市");
        assert_eq!(tw_city_normalize("台北縣板橋市"), "新北市板橋區");
        assert_eq!(tw_city_normalize("臺北縣"), "新北市");
        assert_eq!(tw_city_normalize("桃園縣中壢市"), "桃園市中壢區");
        assert_eq!(tw_city_normalize("台中縣豐原市"), "臺中市豐原區");
        assert_eq!(tw_city_normalize("台南縣"), "臺南市");
        assert_eq!(tw_city_normalize("高雄縣鳳山市"), "高雄市鳳山區");
        assert_eq!(tw_city_normalize("台東縣"), "臺東縣");
        assert_eq!(tw_city_normalize("新竹市"), "新竹市");
        assert_eq!(tw_city_normalize("嘉義市"), "嘉義市");
        assert_eq!(tw_city_normalize("臺北市大安區"), "臺北市大安區");
    }

    #[test]
    fn parse_messy_addresses() {
        let p = parse_address("臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２");
        assert_eq!(p.city.as_deref(), Some("臺北市"));
        assert_eq!(p.district.as_deref(), Some("大安區"));
        assert_eq!(p.road.as_deref(), Some("忠孝東路"));
        assert_eq!(p.section, Some(4));
        assert_eq!(p.lane.as_deref(), Some("216"));
        assert_eq!(p.alley.as_deref(), Some("27"));
        assert_eq!(p.number.as_deref(), Some("1"));
        assert_eq!(p.floor, Some(3));
        assert_eq!(p.sub_floor, Some(2));
        assert_eq!(p.rest, None);

        let p = parse_address("106台北市大安區復興南路一段390號2樓之1");
        assert_eq!(p.zip.as_deref(), Some("106"));
        assert_eq!(p.number.as_deref(), Some("390"));
        assert_eq!(p.sub_floor, Some(1));

        let p = parse_address("新北市板橋區文化路一段１８８巷７弄３號之２，５樓");
        assert_eq!(p.number.as_deref(), Some("3"));
        assert_eq!(p.sub_number.as_deref(), Some("2"));
        assert_eq!(p.floor, Some(5));

        let p = parse_address("台北縣板橋市文化路1段188巷7弄3-2號B1");
        assert_eq!(p.city.as_deref(), Some("新北市"));
        assert_eq!(p.district.as_deref(), Some("板橋區"));
        assert_eq!(p.sub_number.as_deref(), Some("2"));
        assert_eq!(p.floor, Some(-1));

        let p = parse_address("高雄市前鎮區成功二路25號地下二樓");
        assert_eq!(p.floor, Some(-2));
    }

    #[test]
    fn normalize_equivalents() {
        let a = shanyang_norm("台北市忠孝東路4段216巷27弄1號3樓之2");
        let b = shanyang_norm("臺北市大安區忠孝東路四段２１６巷２７弄１號３Ｆ－２");
        assert_eq!(a, "臺北市忠孝東路四段216巷27弄1號3樓之2");
        assert_eq!(b, "臺北市大安區忠孝東路四段216巷27弄1號3樓之2");
        assert_eq!(
            shanyang_norm("新北市板橋區文化路一段１８８巷７弄３號之２，５樓"),
            "新北市板橋區文化路一段188巷7弄3號之2,5樓"
        );
    }
    fn shanyang_norm(s: &str) -> String {
        parse_address(s).normalized()
    }

    #[test]
    fn address_key() {
        let k1 = parse_address("106台北市大安區復興南路一段390號2樓之1").key();
        let k2 = parse_address("臺北市大安區復興南路１段３９０號２Ｆ-１").key();
        assert_eq!(k1, "臺北市|大安區|復興南路|1||||390||2|1|");
        assert_eq!(k1, k2);
    }

    #[test]
    fn taipei101_forward_inverse() {
        let (x, y) = wgs84_to_twd97_xy(25.033964, 121.564468, 121).unwrap();
        // PostGIS 3.7 ST_Transform(4326 -> 3826): 306962.31994202593, 2769658.2226569955
        assert!((x - 306962.3199).abs() < 0.01, "x={x}");
        assert!((y - 2769658.2227).abs() < 0.01, "y={y}");
        let (lat, lon) = twd97_to_wgs84_ll(x, y, 121).unwrap();
        let back = haversine_m(lat, lon, 25.033964, 121.564468).unwrap();
        assert!(back < 1e-6, "round trip {back} m");
        let (lat2, lon2) = twd97_to_wgs84_ll(306954.8, 2769635.7, 121).unwrap();
        // spec approximate pair (306954.8, 2769635.7) is ~23 m from the exact TM2 of (25.033964, 121.564468)
        assert!((lat2 - 25.033964).abs() < 1e-3);
        assert!((lon2 - 121.564468).abs() < 1e-3);
    }

    #[test]
    fn zone119_kinmen_penghu() {
        for (lat, lon) in [(24.4367, 118.3186), (23.5658, 119.5793)] {
            let (x, y) = wgs84_to_twd97_xy(lat, lon, 119).unwrap();
            assert!((x - 250000.0).abs() < 100000.0, "x={x}");
            let (a, b) = twd97_to_wgs84_ll(x, y, 119).unwrap();
            assert!(haversine_m(a, b, lat, lon).unwrap() < 1e-6);
        }
        assert!(wgs84_to_twd97_xy(25.0, 121.0, 120).is_err());
        assert!(twd97_to_wgs84_ll(1.0, 1.0, 0).is_err());
    }

    #[test]
    fn bounds() {
        assert!(tw_in_bounds(25.033964, 121.564468));
        assert!(tw_in_bounds(23.5658, 119.5793));
        assert!(tw_in_bounds(24.4367, 118.3186));
        assert!(tw_in_bounds(26.16, 119.94));
        assert!(!tw_in_bounds(0.0, 0.0));
        assert!(!tw_in_bounds(121.564468, 25.033964)); // swapped
    }

    #[test]
    fn dms() {
        assert!((dms_to_dd("25°02'02.3\"N").unwrap() - (25.0 + 2.0 / 60.0 + 2.3 / 3600.0)).abs() < 1e-9);
        assert!((dms_to_dd("121°33'52.1\"E").unwrap() - (121.0 + 33.0 / 60.0 + 52.1 / 3600.0)).abs() < 1e-9);
        assert!((dms_to_dd("25d 2m 2.3s N").unwrap() - (25.0 + 2.0 / 60.0 + 2.3 / 3600.0)).abs() < 1e-9);
        assert!((dms_to_dd("25 02 02.3 S").unwrap() + (25.0 + 2.0 / 60.0 + 2.3 / 3600.0)).abs() < 1e-9);
        assert!((dms_to_dd("２５°０２′０２．３″Ｎ").unwrap() - (25.0 + 2.0 / 60.0 + 2.3 / 3600.0)).abs() < 1e-9);
        assert!(dms_to_dd("abc").is_err());
        assert!(dms_to_dd("25 61 00").is_err());
        assert!(dms_to_dd("").is_err());
    }

    #[test]
    fn haversine_taipei_kaohsiung() {
        // Taipei 101 <-> Kaohsiung 85 Sky Tower (22.611694, 120.300028)
        let d = haversine_m(25.033964, 121.564468, 22.611694, 120.300028).unwrap();
        assert!((d - 299000.0).abs() < 3000.0, "d={d}");
        assert_eq!(haversine_m(25.0, 121.0, 25.0, 121.0).unwrap(), 0.0);
        assert!(haversine_m(91.0, 0.0, 0.0, 0.0).is_err());
    }

    #[test]
    fn bearing() {
        let b = bearing_deg(0.0, 0.0, 1.0, 0.0).unwrap();
        assert!(b.abs() < 1e-9);
        let b = bearing_deg(0.0, 0.0, 0.0, 1.0).unwrap();
        assert!((b - 90.0).abs() < 1e-9);
        let b = bearing_deg(0.0, 0.0, -1.0, 0.0).unwrap();
        assert!((b - 180.0).abs() < 1e-9);
        let b = bearing_deg(25.033964, 121.564468, 22.611694, 120.300028).unwrap();
        assert!(b > 180.0 && b < 230.0, "b={b}");
    }

    #[test]
    fn bbox() {
        let v = bbox_deg(25.033964, 121.564468, 1000.0).unwrap();
        let min_lat = v["min_lat"].as_f64().unwrap();
        let max_lat = v["max_lat"].as_f64().unwrap();
        assert!(min_lat < 25.033964 && max_lat > 25.033964);
        let d = haversine_m(25.033964, 121.564468, max_lat, v["max_lon"].as_f64().unwrap()).unwrap();
        assert!(d >= 1000.0);
        assert!(bbox_deg(25.0, 121.0, -1.0).is_err());
    }

    #[test]
    fn pip() {
        let sq = json!([[0, 0], [0, 10], [10, 10], [10, 0]]);
        assert!(point_in_polygon(5.0, 5.0, &sq).unwrap());
        assert!(!point_in_polygon(15.0, 5.0, &sq).unwrap());
        assert!(point_in_polygon(0.0, 5.0, &sq).unwrap()); // edge
        assert!(point_in_polygon(0.0, 0.0, &sq).unwrap()); // vertex
        let closed = json!([[0, 0], [0, 10], [10, 10], [10, 0], [0, 0]]);
        assert!(point_in_polygon(5.0, 5.0, &closed).unwrap());
        assert!(point_in_polygon(5.0, 5.0, &json!([[0, 0], [1, 1]])).is_err());
        assert!(point_in_polygon(5.0, 5.0, &json!({"a": 1})).is_err());
        assert!(point_in_polygon(5.0, 5.0, &json!([[0, 0], [0, "x"], [1, 1]])).is_err());
    }

    #[test]
    fn geohash_vectors() {
        assert_eq!(geohash_encode(57.64911, 10.40744, 11).unwrap(), "u4pruydqqvj");
        assert_eq!(geohash_encode(42.6, -5.6, 5).unwrap(), "ezs42");
        let g = geohash_encode(25.033964, 121.564468, 9).unwrap();
        let d = geohash_decode(&g).unwrap();
        let lat = d["lat"].as_f64().unwrap();
        let lon = d["lon"].as_f64().unwrap();
        assert!(haversine_m(lat, lon, 25.033964, 121.564468).unwrap() < 5.0);
        assert!(geohash_encode(0.0, 0.0, 0).is_err());
        assert!(geohash_encode(0.0, 0.0, 13).is_err());
        assert!(geohash_decode("").is_err());
        assert!(geohash_decode("abc!").is_err());
        assert!(geohash_decode("w").is_ok());
    }
}


#[cfg(test)]
mod extra_tests {
    use crate::address::*;
    use crate::geo::*;
    use serde_json::json;

    #[test]
    fn road_with_chinese_numeral_kept() {
        let p = parse_address("高雄市前鎮區成功二路25號地下二樓");
        assert_eq!(p.road.as_deref(), Some("成功二路"));
        assert_eq!(p.district.as_deref(), Some("前鎮區"));
        assert_eq!(p.floor, Some(-2));
    }

    #[test]
    fn village_neighborhood_and_zip6() {
        let p = parse_address("111036臺北市士林區陽明里5鄰仰德大道三段12號");
        assert_eq!(p.zip.as_deref(), Some("111036"));
        assert_eq!(p.village.as_deref(), Some("陽明里"));
        assert_eq!(p.neighborhood, Some(5));
        assert_eq!(p.road.as_deref(), Some("仰德大道"));
        assert_eq!(p.normalized(), "臺北市士林區仰德大道三段12號");
    }

    #[test]
    fn room_and_separator() {
        let p = parse_address("台中市西屯區台灣大道三段99號12樓之3 1203室");
        assert_eq!(p.room.as_deref(), Some("1203"));
        assert_eq!(p.normalized(), "臺中市西屯區台灣大道三段99號12樓之3,1203室");
    }

    #[test]
    fn old_county_city_merge() {
        let p = parse_address("桃園縣中壢市中央西路二段30號");
        assert_eq!(p.city.as_deref(), Some("桃園市"));
        assert_eq!(p.district.as_deref(), Some("中壢區"));
        assert_eq!(tw_city_normalize("高雄縣鳳山市"), "高雄市鳳山區");
    }

    #[test]
    fn inverse_matches_postgis_reference() {
        let (lat, lon) = twd97_to_wgs84_ll(306962.31994202593, 2769658.2226569955, 121).unwrap();
        assert!((lat - 25.033964).abs() < 1e-9, "lat={lat}");
        assert!((lon - 121.564468).abs() < 1e-9, "lon={lon}");
        let (x, _) = wgs84_to_twd97_xy(24.4367, 118.3186, 119).unwrap();
        assert!((x - 180908.14425845467).abs() < 1e-4);
    }

    #[test]
    fn geohash_decode_known() {
        let d = geohash_decode("ezs42").unwrap();
        assert!((d["lat"].as_f64().unwrap() - 42.605).abs() < 0.03);
        assert!((d["lon"].as_f64().unwrap() + 5.603).abs() < 0.03);
        let d = geohash_decode("u4pruydqqvj").unwrap();
        assert!((d["lat"].as_f64().unwrap() - 57.64911).abs() < 1e-4);
        assert!((d["lon"].as_f64().unwrap() - 10.40744).abs() < 1e-4);
        assert!(geohash_decode("ezs4a").is_err());
        assert!(geohash_decode("0123456789bcd").is_err());
    }

    #[test]
    fn pip_concave_and_outside() {
        let l = json!([[0, 0], [0, 4], [2, 4], [2, 2], [4, 2], [4, 0]]);
        assert!(point_in_polygon(1.0, 1.0, &l).unwrap());
        assert!(!point_in_polygon(3.0, 3.0, &l).unwrap());
        assert!(point_in_polygon(2.0, 3.0, &l).unwrap());
    }

    #[test]
    fn dms_variants() {
        assert!((dms_to_dd("25.5").unwrap() - 25.5).abs() < 1e-12);
        assert!((dms_to_dd("-25 30").unwrap() + 25.5).abs() < 1e-12);
        assert!((dms_to_dd("W 121 30 0").unwrap() + 121.5).abs() < 1e-12);
        assert!((dms_to_dd("25度02分02.3秒N").unwrap() - (25.0 + 2.0 / 60.0 + 2.3 / 3600.0)).abs() < 1e-9);
        assert!(dms_to_dd("25 30 N E").is_err());
        assert!(dms_to_dd("95 0 0 N").is_err());
    }

    #[test]
    fn bbox_contains_circle() {
        let lat0 = 25.033964;
        let lon0 = 121.564468;
        let r = 5000.0;
        let v = bbox_deg(lat0, lon0, r).unwrap();
        for k in 0..360 {
            let b = (k as f64).to_radians();
            let dlat = (r / EARTH_R).to_degrees() * b.cos();
            let dlon = (r / EARTH_R).to_degrees() * b.sin() / lat0.to_radians().cos();
            let (la, lo) = (lat0 + dlat, lon0 + dlon);
            assert!(la >= v["min_lat"].as_f64().unwrap() - 1e-6 && la <= v["max_lat"].as_f64().unwrap() + 1e-6);
            assert!(lo >= v["min_lon"].as_f64().unwrap() - 1e-6 && lo <= v["max_lon"].as_f64().unwrap() + 1e-6);
        }
    }
}
