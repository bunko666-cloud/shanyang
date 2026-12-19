
//! Layer 2 & 3: TWD97 TM2 <-> WGS84 (GRS80), bounds, DMS, haversine, bearing, bbox, point-in-polygon, geohash.

use crate::address::{to_halfwidth, ParamError, R};
use serde_json::json;

fn err<T>(m: impl Into<String>) -> R<T> {
    Err(ParamError(m.into()))
}

// GRS80
const A: f64 = 6378137.0;
const B: f64 = 6356752.314245;
const K0: f64 = 0.9999;
const DX: f64 = 250000.0;
const DY: f64 = 0.0;

fn check_zone(zone: i32) -> R<f64> {
    match zone {
        121 | 119 => Ok((zone as f64).to_radians()),
        _ => err(format!("zone must be 121 (Taiwan main island) or 119 (Penghu/Kinmen/Matsu), got {zone}")),
    }
}

pub fn check_latlon(lat: f64, lon: f64) -> R<()> {
    if !lat.is_finite() || !lon.is_finite() {
        return err("latitude/longitude must be finite numbers");
    }
    if !(-90.0..=90.0).contains(&lat) {
        return err(format!("latitude out of range [-90, 90]: {lat}"));
    }
    if !(-180.0..=180.0).contains(&lon) {
        return err(format!("longitude out of range [-180, 180]: {lon}"));
    }
    Ok(())
}

fn round_to(v: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    let r = (v * f).round() / f;
    if r == 0.0 { 0.0 } else { r }
}

fn meridian_arc(phi: f64, e2: f64) -> f64 {
    A * ((1.0 - e2 / 4.0 - 3.0 * e2 * e2 / 64.0 - 5.0 * e2 * e2 * e2 / 256.0) * phi
        - (3.0 * e2 / 8.0 + 3.0 * e2 * e2 / 32.0 + 45.0 * e2 * e2 * e2 / 1024.0) * (2.0 * phi).sin()
        + (15.0 * e2 * e2 / 256.0 + 45.0 * e2 * e2 * e2 / 1024.0) * (4.0 * phi).sin()
        - (35.0 * e2 * e2 * e2 / 3072.0) * (6.0 * phi).sin())
}

/// Forward TM: returns (x, y)
pub fn wgs84_to_twd97_xy(lat: f64, lon: f64, zone: i32) -> R<(f64, f64)> {
    let lon0 = check_zone(zone)?;
    check_latlon(lat, lon)?;
    let e2 = (A * A - B * B) / (A * A);
    let ep2 = (A * A - B * B) / (B * B);
    let phi = lat.to_radians();
    let lam = lon.to_radians();
    let n = A / (1.0 - e2 * phi.sin().powi(2)).sqrt();
    let t = phi.tan().powi(2);
    let c = ep2 * phi.cos().powi(2);
    let aa = (lam - lon0) * phi.cos();
    let m = meridian_arc(phi, e2);
    let x = DX + K0 * n * (aa + (1.0 - t + c) * aa.powi(3) / 6.0
        + (5.0 - 18.0 * t + t * t + 72.0 * c - 58.0 * ep2) * aa.powi(5) / 120.0);
    let y = DY + K0 * (m + n * phi.tan() * (aa * aa / 2.0
        + (5.0 - t + 9.0 * c + 4.0 * c * c) * aa.powi(4) / 24.0
        + (61.0 - 58.0 * t + t * t + 600.0 * c - 330.0 * ep2) * aa.powi(6) / 720.0));
    Ok((x, y))
}

/// Inverse TM: returns (lat, lon) in degrees
pub fn twd97_to_wgs84_ll(x: f64, y: f64, zone: i32) -> R<(f64, f64)> {
    let lon0 = check_zone(zone)?;
    if !x.is_finite() || !y.is_finite() {
        return err("x/y must be finite numbers");
    }
    let e2 = (A * A - B * B) / (A * A);
    let ep2 = (A * A - B * B) / (B * B);
    let e1 = (1.0 - (1.0 - e2).sqrt()) / (1.0 + (1.0 - e2).sqrt());
    let m = (y - DY) / K0;
    let mu = m / (A * (1.0 - e2 / 4.0 - 3.0 * e2 * e2 / 64.0 - 5.0 * e2 * e2 * e2 / 256.0));
    let p1 = mu
        + (3.0 * e1 / 2.0 - 27.0 * e1.powi(3) / 32.0) * (2.0 * mu).sin()
        + (21.0 * e1 * e1 / 16.0 - 55.0 * e1.powi(4) / 32.0) * (4.0 * mu).sin()
        + (151.0 * e1.powi(3) / 96.0) * (6.0 * mu).sin()
        + (1097.0 * e1.powi(4) / 512.0) * (8.0 * mu).sin();
    let c1 = ep2 * p1.cos().powi(2);
    let t1 = p1.tan().powi(2);
    let s2 = p1.sin().powi(2);
    let n1 = A / (1.0 - e2 * s2).sqrt();
    let r1 = A * (1.0 - e2) / (1.0 - e2 * s2).powf(1.5);
    let d = (x - DX) / (n1 * K0);
    let phi = p1 - (n1 * p1.tan() / r1)
        * (d * d / 2.0 - (5.0 + 3.0 * t1 + 10.0 * c1 - 4.0 * c1 * c1 - 9.0 * ep2) * d.powi(4) / 24.0
            + (61.0 + 90.0 * t1 + 298.0 * c1 + 45.0 * t1 * t1 - 252.0 * ep2 - 3.0 * c1 * c1) * d.powi(6) / 720.0);
    let lam = lon0
        + (d - (1.0 + 2.0 * t1 + c1) * d.powi(3) / 6.0
            + (5.0 - 2.0 * c1 + 28.0 * t1 - 3.0 * c1 * c1 + 8.0 * ep2 + 24.0 * t1 * t1) * d.powi(5) / 120.0)
            / p1.cos();
    // Iterative refinement against the forward series (deterministic, up to 3 steps) for sub-micrometre round-trip.
    let mut lat = phi.to_degrees();
    let mut lon = lam.to_degrees();
    for _ in 0..3 {
        let (fx, fy) = wgs84_to_twd97_xy(lat, lon, zone)?;
        let ex = x - fx;
        let ey = y - fy;
        if ex.abs() < 1e-9 && ey.abs() < 1e-9 {
            break;
        }
        let h = 1e-6;
        let (x_lat, y_lat) = wgs84_to_twd97_xy(lat + h, lon, zone)?;
        let (x_lon, y_lon) = wgs84_to_twd97_xy(lat, lon + h, zone)?;
        let a11 = (x_lat - fx) / h;
        let a21 = (y_lat - fy) / h;
        let a12 = (x_lon - fx) / h;
        let a22 = (y_lon - fy) / h;
        let det = a11 * a22 - a12 * a21;
        if det == 0.0 {
            break;
        }
        lat += (ex * a22 - a12 * ey) / det;
        lon += (a11 * ey - ex * a21) / det;
    }
    Ok((lat, lon))
}

pub fn twd97_to_wgs84_json(x: f64, y: f64, zone: i32) -> R<serde_json::Value> {
    let (lat, lon) = twd97_to_wgs84_ll(x, y, zone)?;
    Ok(json!({"lat": round_to(lat, 9), "lon": round_to(lon, 9)}))
}

pub fn wgs84_to_twd97_json(lat: f64, lon: f64, zone: i32) -> R<serde_json::Value> {
    let (x, y) = wgs84_to_twd97_xy(lat, lon, zone)?;
    Ok(json!({"x": round_to(x, 4), "y": round_to(y, 4)}))
}

/// Taiwan + outlying islands bounding boxes (inclusive).
pub fn tw_in_bounds(lat: f64, lon: f64) -> bool {
    if !lat.is_finite() || !lon.is_finite() {
        return false;
    }
    const BOXES: &[(f64, f64, f64, f64)] = &[
        (21.80, 25.40, 119.90, 122.10), // main island + Green/Orchid/etc.
        (23.10, 23.85, 119.30, 119.75), // Penghu
        (24.35, 24.55, 118.20, 118.55), // Kinmen
        (25.90, 26.40, 119.85, 120.55), // Matsu
        (20.60, 20.80, 116.65, 116.80), // Dongsha
        (10.30, 10.45, 114.30, 114.45), // Taiping (Nansha)
    ];
    BOXES.iter().any(|&(a, b, c, d)| lat >= a && lat <= b && lon >= c && lon <= d)
}

pub fn dms_to_dd(dms: &str) -> R<f64> {
    let h = to_halfwidth(dms);
    let cs: Vec<char> = h.trim().chars().collect();
    let mut i = 0usize;
    let n = cs.len();
    let skip_ws = |cs: &[char], mut i: usize| {
        while i < cs.len() && cs[i].is_whitespace() {
            i += 1;
        }
        i
    };
    let read_number = |cs: &[char], mut i: usize| -> Option<(f64, usize)> {
        let s = i;
        let mut dot = false;
        while i < cs.len() && (cs[i].is_ascii_digit() || (cs[i] == '.' && !dot)) {
            if cs[i] == '.' {
                dot = true;
            }
            i += 1;
        }
        if i == s {
            return None;
        }
        let t: String = cs[s..i].iter().collect();
        t.parse::<f64>().ok().map(|v| (v, i))
    };
    let mut sign = 1.0f64;
    i = skip_ws(&cs, i);
    if i < n && (cs[i] == '-' || cs[i] == '+') {
        if cs[i] == '-' {
            sign = -1.0;
        }
        i += 1;
    }
    i = skip_ws(&cs, i);
    // leading hemisphere letter
    let mut hemi: Option<char> = None;
    if i < n && matches!(cs[i].to_ascii_uppercase(), 'N' | 'S' | 'E' | 'W') {
        hemi = Some(cs[i].to_ascii_uppercase());
        i += 1;
    }
    i = skip_ws(&cs, i);
    let (deg, j) = read_number(&cs, i).ok_or(ParamError(format!("invalid DMS: no degrees in {dms:?}")))?;
    i = j;
    let deg_is_int = !cs[..j].contains(&'.') ;
    i = skip_ws(&cs, i);
    let is_deg_mark = |c: char| matches!(c, '°' | 'd' | 'D' | '度');
    if i < n && is_deg_mark(cs[i]) {
        i += 1;
    }
    let mut minutes = 0.0;
    let mut seconds = 0.0;
    let mut have_min = false;
    i = skip_ws(&cs, i);
    if i < n && cs[i].is_ascii_digit() {
        if !deg_is_int {
            return err(format!("invalid DMS: fractional degrees followed by more numbers in {dms:?}"));
        }
        let (m, j) = read_number(&cs, i).unwrap();
        minutes = m;
        have_min = true;
        i = j;
        i = skip_ws(&cs, i);
        if i < n && matches!(cs[i], '\'' | '′' | 'm' | 'M' | '分') {
            i += 1;
        }
        i = skip_ws(&cs, i);
        if i < n && cs[i].is_ascii_digit() {
            let (s, j) = read_number(&cs, i).unwrap();
            seconds = s;
            i = j;
            i = skip_ws(&cs, i);
            if i < n && matches!(cs[i], '"' | '″' | '”' | 's' | 'S' | '秒') {
                // careful: 'S' could be hemisphere; only consume as seconds mark if not followed by end? 'S' after seconds is ambiguous.
                if cs[i] != 'S' || (i + 1 < n && !cs[i + 1].is_whitespace() && false) {
                    i += 1;
                }
            }
        }
    }
    i = skip_ws(&cs, i);
    if i < n && matches!(cs[i].to_ascii_uppercase(), 'N' | 'S' | 'E' | 'W') {
        if hemi.is_some() {
            return err(format!("invalid DMS: duplicate hemisphere in {dms:?}"));
        }
        hemi = Some(cs[i].to_ascii_uppercase());
        i += 1;
    }
    i = skip_ws(&cs, i);
    if i != n {
        let rest: String = cs[i..].iter().collect();
        return err(format!("invalid DMS: unexpected {rest:?} in {dms:?}"));
    }
    if have_min && minutes >= 60.0 {
        return err(format!("invalid DMS: minutes must be < 60 in {dms:?}"));
    }
    if seconds >= 60.0 {
        return err(format!("invalid DMS: seconds must be < 60 in {dms:?}"));
    }
    if deg < 0.0 {
        return err(format!("invalid DMS"));
    }
    let mut v = deg + minutes / 60.0 + seconds / 3600.0;
    if let Some(hc) = hemi {
        if matches!(hc, 'S' | 'W') {
            if sign < 0.0 {
                return err(format!("invalid DMS: both '-' and {hc} in {dms:?}"));
            }
            v = -v;
        }
        let limit = if matches!(hc, 'N' | 'S') { 90.0 } else { 180.0 };
        if v.abs() > limit {
            return err(format!("DMS value out of range for {hc}: {dms:?}"));
        }
    }
    v *= sign;
    if v.abs() > 180.0 {
        return err(format!("DMS value out of range: {dms:?}"));
    }
    Ok(round_to(v, 10))
}

pub const EARTH_R: f64 = 6371008.8;

pub fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> R<f64> {
    check_latlon(lat1, lon1)?;
    check_latlon(lat2, lon2)?;
    let p1 = lat1.to_radians();
    let p2 = lat2.to_radians();
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    let h = h.min(1.0);
    Ok(2.0 * EARTH_R * h.sqrt().asin())
}

pub fn bearing_deg(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> R<f64> {
    check_latlon(lat1, lon1)?;
    check_latlon(lat2, lon2)?;
    let p1 = lat1.to_radians();
    let p2 = lat2.to_radians();
    let dl = (lon2 - lon1).to_radians();
    let y = dl.sin() * p2.cos();
    let x = p1.cos() * p2.sin() - p1.sin() * p2.cos() * dl.cos();
    let mut b = y.atan2(x).to_degrees();
    b = (b + 360.0) % 360.0;
    if b >= 360.0 {
        b -= 360.0;
    }
    Ok(b)
}

pub fn bbox_deg(lat: f64, lon: f64, radius_m: f64) -> R<serde_json::Value> {
    check_latlon(lat, lon)?;
    if !radius_m.is_finite() || radius_m < 0.0 {
        return err(format!("radius_m must be >= 0, got {radius_m}"));
    }
    let dlat = (radius_m / EARTH_R).to_degrees();
    let min_lat = (lat - dlat).max(-90.0);
    let max_lat = (lat + dlat).min(90.0);
    let (min_lon, max_lon) = if min_lat <= -90.0 || max_lat >= 90.0 {
        (-180.0, 180.0)
    } else {
        let max_abs = lat.abs().max(min_lat.abs()).max(max_lat.abs());
        let coslat = max_abs.to_radians().cos();
        let dlon = (radius_m / (EARTH_R * coslat)).to_degrees();
        if dlon >= 180.0 {
            (-180.0, 180.0)
        } else {
            (lon - dlon, lon + dlon)
        }
    };
    Ok(json!({
        "min_lat": round_to(min_lat, 9),
        "max_lat": round_to(max_lat, 9),
        "min_lon": round_to(min_lon, 9),
        "max_lon": round_to(max_lon, 9),
    }))
}

fn on_segment(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> bool {
    let eps = 1e-12;
    let cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
    let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-300);
    if (cross / len).abs() > eps {
        return false;
    }
    let dot = (px - ax) * (bx - ax) + (py - ay) * (by - ay);
    let l2 = (bx - ax).powi(2) + (by - ay).powi(2);
    dot >= -eps && dot <= l2 + eps
}

/// polygon: JSON array of [lat, lon]
pub fn point_in_polygon(lat: f64, lon: f64, polygon: &serde_json::Value) -> R<bool> {
    check_latlon(lat, lon)?;
    let arr = polygon.as_array().ok_or(ParamError("polygon must be a JSON array of [lat, lon] pairs".into()))?;
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(arr.len());
    for (k, v) in arr.iter().enumerate() {
        let p = v.as_array().ok_or(ParamError(format!("polygon vertex {k} must be a [lat, lon] array")))?;
        if p.len() != 2 {
            return err(format!("polygon vertex {k} must have exactly 2 numbers"));
        }
        let a = p[0].as_f64().ok_or(ParamError(format!("polygon vertex {k} latitude must be a number")))?;
        let b = p[1].as_f64().ok_or(ParamError(format!("polygon vertex {k} longitude must be a number")))?;
        check_latlon(a, b).map_err(|e| ParamError(format!("polygon vertex {k}: {}", e.0)))?;
        pts.push((a, b));
    }
    if pts.len() >= 2 && pts.first() == pts.last() {
        pts.pop();
    }
    if pts.len() < 3 {
        return err(format!("polygon must have at least 3 distinct vertices, got {}", pts.len()));
    }
    // boundary check (x = lon, y = lat)
    let (px, py) = (lon, lat);
    let n = pts.len();
    let mut inside = false;
    for k in 0..n {
        let (ay, ax) = pts[k];
        let (by, bx) = pts[(k + 1) % n];
        if on_segment(px, py, ax, ay, bx, by) {
            return Ok(true);
        }
        if (ay > py) != (by > py) {
            let xint = ax + (py - ay) * (bx - ax) / (by - ay);
            if px < xint {
                inside = !inside;
            }
        }
    }
    Ok(inside)
}

const B32: &[u8] = b"0123456789bcdefghjkmnpqrstuvwxyz";

pub fn geohash_encode(lat: f64, lon: f64, precision: i32) -> R<String> {
    check_latlon(lat, lon)?;
    if !(1..=12).contains(&precision) {
        return err(format!("precision must be between 1 and 12, got {precision}"));
    }
    let (mut lat_min, mut lat_max) = (-90.0f64, 90.0f64);
    let (mut lon_min, mut lon_max) = (-180.0f64, 180.0f64);
    let mut out = String::new();
    let mut bit = 0;
    let mut ch: usize = 0;
    let mut even = true;
    while out.len() < precision as usize {
        if even {
            let mid = (lon_min + lon_max) / 2.0;
            if lon >= mid {
                ch = ch * 2 + 1;
                lon_min = mid;
            } else {
                ch *= 2;
                lon_max = mid;
            }
        } else {
            let mid = (lat_min + lat_max) / 2.0;
            if lat >= mid {
                ch = ch * 2 + 1;
                lat_min = mid;
            } else {
                ch *= 2;
                lat_max = mid;
            }
        }
        even = !even;
        bit += 1;
        if bit == 5 {
            out.push(B32[ch] as char);
            bit = 0;
            ch = 0;
        }
    }
    Ok(out)
}

pub fn geohash_decode(hash: &str) -> R<serde_json::Value> {
    let h = hash.trim().to_ascii_lowercase();
    let len = h.chars().count();
    if len == 0 || len > 12 {
        return err(format!("geohash length must be between 1 and 12, got {len}"));
    }
    let (mut lat_min, mut lat_max) = (-90.0f64, 90.0f64);
    let (mut lon_min, mut lon_max) = (-180.0f64, 180.0f64);
    let mut even = true;
    for c in h.bytes() {
        let idx = B32.iter().position(|&b| b == c).ok_or(ParamError(format!("invalid geohash character {:?}", c as char)))?;
        for b in (0..5).rev() {
            let bit = (idx >> b) & 1;
            if even {
                let mid = (lon_min + lon_max) / 2.0;
                if bit == 1 { lon_min = mid; } else { lon_max = mid; }
            } else {
                let mid = (lat_min + lat_max) / 2.0;
                if bit == 1 { lat_min = mid; } else { lat_max = mid; }
            }
            even = !even;
        }
    }
    Ok(json!({
        "lat": round_to((lat_min + lat_max) / 2.0, 9),
        "lon": round_to((lon_min + lon_max) / 2.0, 9),
        "min_lat": round_to(lat_min, 9),
        "max_lat": round_to(lat_max, 9),
        "min_lon": round_to(lon_min, 9),
        "max_lon": round_to(lon_max, 9),
    }))
}
