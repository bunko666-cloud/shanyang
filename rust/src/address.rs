
//! Layer 1: Taiwan address numeral conversion, city normalization, parsing, normalization, key.

#[derive(Debug, PartialEq)]
pub struct ParamError(pub String);

pub type R<T> = Result<T, ParamError>;

fn err<T>(m: impl Into<String>) -> R<T> {
    Err(ParamError(m.into()))
}

/// Fullwidth ASCII (FF01-FF5E) -> halfwidth; ideographic space -> space.
pub fn to_halfwidth(s: &str) -> String {
    s.chars()
        .map(|c| {
            let u = c as u32;
            if (0xFF01..=0xFF5E).contains(&u) {
                char::from_u32(u - 0xFEE0).unwrap()
            } else if c == '\u{3000}' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

fn digit_val(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '０'..='９' => Some(c as u32 - '０' as u32),
        '零' | '〇' | '○' | 'Ｏ' | 'o' | 'O' => Some(0),
        '一' | '壹' => Some(1),
        '二' | '貳' | '兩' | '两' => Some(2),
        '三' | '參' => Some(3),
        '四' | '肆' => Some(4),
        '五' | '伍' => Some(5),
        '六' | '陸' => Some(6),
        '七' | '柒' => Some(7),
        '八' | '捌' => Some(8),
        '九' | '玖' => Some(9),
        _ => None,
    }
}

fn is_numeral_char(c: char) -> bool {
    digit_val(c).is_some() || matches!(c, '十' | '拾' | '百' | '佰' | '千' | '仟' | '萬' | '万' | '廿' | '卅')
}

/// Parse a non-negative numeral string (Arabic half/full width or Chinese) to i64.
fn parse_nonneg(s: &str) -> R<i64> {
    if s.is_empty() {
        return err("empty numeral");
    }
    let cs: Vec<char> = s.chars().collect();
    // pure Arabic digits (half or full width)
    if cs.iter().all(|c| c.is_ascii_digit() || ('０'..='９').contains(c)) {
        let mut v: i64 = 0;
        for c in &cs {
            let d = digit_val(*c).unwrap() as i64;
            v = v.checked_mul(10).and_then(|x| x.checked_add(d)).ok_or(ParamError("numeral overflow".into()))?;
            if v > 1_000_000_000 {
                return err("numeral overflow");
            }
        }
        return Ok(v);
    }
    if !cs.iter().all(|c| is_numeral_char(*c)) {
        return err(format!("invalid numeral: {s}"));
    }
    if cs.iter().any(|c| c.is_ascii_digit() || ('０'..='９').contains(c)) {
        return err(format!("mixed Arabic and Chinese numerals are not supported: {s}"));
    }
    let mut total: i64 = 0; // completed 萬 groups
    let mut section: i64 = 0; // current group below 萬
    let mut num: Option<i64> = None; // pending digit
    let mut last_unit: i64 = i64::MAX; // last unit seen in section (for implicit units like 一百二)
    let mut zero_seen = false;
    for (i, c) in cs.iter().enumerate() {
        if let Some(d) = digit_val(*c) {
            if d == 0 {
                zero_seen = true;
                num = Some(0);
                continue;
            }
            if num.is_some() && num != Some(0) {
                return err(format!("invalid Chinese numeral: {s}"));
            }
            num = Some(d as i64);
            let _ = i;
        } else {
            match c {
                '廿' | '卅' => {
                    if num.is_some() {
                        return err(format!("invalid Chinese numeral: {s}"));
                    }
                    section += if *c == '廿' { 20 } else { 30 };
                    last_unit = 10;
                    num = None;
                }
                '十' | '拾' => {
                    section += num.unwrap_or(1) * 10;
                    num = None;
                    last_unit = 10;
                }
                '百' | '佰' => {
                    let n = num.ok_or(ParamError(format!("invalid Chinese numeral: {s}")))?;
                    if n == 0 {
                        return err(format!("invalid Chinese numeral: {s}"));
                    }
                    section += n * 100;
                    num = None;
                    last_unit = 100;
                }
                '千' | '仟' => {
                    let n = num.ok_or(ParamError(format!("invalid Chinese numeral: {s}")))?;
                    if n == 0 {
                        return err(format!("invalid Chinese numeral: {s}"));
                    }
                    section += n * 1000;
                    num = None;
                    last_unit = 1000;
                }
                '萬' | '万' => {
                    let g = section + num.unwrap_or(0);
                    if g == 0 {
                        return err(format!("invalid Chinese numeral: {s}"));
                    }
                    total += g * 10000;
                    section = 0;
                    num = None;
                    last_unit = i64::MAX;
                }
                _ => unreachable!(),
            }
        }
    }
    if let Some(n) = num {
        if n != 0 {
            // implicit unit: 一百二 = 120, 一千二 = 1200, 一千零二 = 1002
            if !zero_seen && last_unit >= 100 && last_unit != i64::MAX {
                section += n * (last_unit / 10);
            } else {
                section += n;
            }
        }
    }
    Ok(total + section)
}

/// shanyang_tw_cn_to_int
pub fn tw_cn_to_int(val: &str) -> R<i32> {
    let h = to_halfwidth(val);
    let mut s: String = h.chars().filter(|c| !c.is_whitespace()).collect();
    // strip trailing 樓/樓之/F marker if present (e.g. 地下一樓, B1F)
    for suf in ["樓", "楼", "F", "f"] {
        if let Some(t) = s.strip_suffix(suf) {
            s = t.to_string();
            break;
        }
    }
    let mut neg = false;
    if let Some(t) = s.strip_prefix("地下") {
        neg = true;
        s = t.to_string();
    } else if let Some(t) = s.strip_prefix('B').or_else(|| s.strip_prefix('b')) {
        neg = true;
        s = t.to_string();
    } else if let Some(t) = s.strip_prefix('-') {
        neg = true;
        s = t.to_string();
    }
    if s.is_empty() {
        return err(format!("invalid numeral: {val}"));
    }
    let v = parse_nonneg(&s).map_err(|e| ParamError(format!("{} (input: {val})", e.0)))?;
    if v > i32::MAX as i64 {
        return err("numeral overflow");
    }
    let v = v as i32;
    if neg {
        if v == 0 {
            return err(format!("invalid basement numeral: {val}"));
        }
        Ok(-v)
    } else {
        Ok(v)
    }
}

const CN: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];

fn below_10000(n: i64, suppress_leading_one_ten: bool) -> String {
    // n in 0..=9999
    let d = [(1000, "千"), (100, "百"), (10, "十")];
    let mut out = String::new();
    let mut rem = n;
    let mut pending_zero = false;
    let mut started = false;
    for (u, name) in d {
        let q = rem / u;
        rem %= u;
        if q > 0 {
            if pending_zero && started {
                out.push_str("零");
            }
            if !(u == 10 && q == 1 && !started && suppress_leading_one_ten) {
                out.push_str(CN[q as usize]);
            }
            out.push_str(name);
            started = true;
            pending_zero = false;
        } else if started {
            pending_zero = true;
        }
    }
    if rem > 0 {
        if pending_zero && started {
            out.push_str("零");
        }
        out.push_str(CN[rem as usize]);
    }
    out
}

fn nonneg_to_cn(n: i64) -> String {
    if n == 0 {
        return "零".into();
    }
    let wan = n / 10000;
    let rest = n % 10000;
    let mut out = String::new();
    if wan > 0 {
        out.push_str(&below_10000(wan, true));
        out.push_str("萬");
        if rest > 0 && rest < 1000 {
            out.push_str("零");
        }
    }
    if rest > 0 {
        out.push_str(&below_10000(rest, wan == 0));
    }
    out
}

/// shanyang_tw_int_to_cn: range -99..=99999 (0 allowed -> 零)
pub fn tw_int_to_cn(v: i32) -> R<String> {
    if !(-99..=99999).contains(&v) {
        return err(format!("value out of range -99..=99999: {v}"));
    }
    if v < 0 {
        Ok(format!("地下{}", nonneg_to_cn(-(v as i64))))
    } else {
        Ok(nonneg_to_cn(v as i64))
    }
}

// ---------------------------------------------------------------- city

/// (alias, canonical). Canonical follows MOI 門牌位置資料: 臺北市/臺中市/臺南市/臺東縣.
const CITY_ALIASES: &[(&str, &str)] = &[
    ("臺北市", "臺北市"), ("台北市", "臺北市"),
    ("新北市", "新北市"),
    ("臺北縣", "新北市"), ("台北縣", "新北市"),
    ("桃園市", "桃園市"), ("桃園縣", "桃園市"),
    ("臺中市", "臺中市"), ("台中市", "臺中市"),
    ("臺中縣", "臺中市"), ("台中縣", "臺中市"),
    ("臺南市", "臺南市"), ("台南市", "臺南市"),
    ("臺南縣", "臺南市"), ("台南縣", "臺南市"),
    ("高雄市", "高雄市"), ("高雄縣", "高雄市"),
    ("基隆市", "基隆市"),
    ("新竹市", "新竹市"), ("新竹縣", "新竹縣"),
    ("苗栗縣", "苗栗縣"), ("彰化縣", "彰化縣"), ("南投縣", "南投縣"),
    ("雲林縣", "雲林縣"), ("嘉義市", "嘉義市"), ("嘉義縣", "嘉義縣"),
    ("屏東縣", "屏東縣"), ("宜蘭縣", "宜蘭縣"), ("花蓮縣", "花蓮縣"),
    ("臺東縣", "臺東縣"), ("台東縣", "臺東縣"),
    ("澎湖縣", "澎湖縣"), ("金門縣", "金門縣"), ("連江縣", "連江縣"),
    // bare names without 市/縣 (unambiguous only; 新竹/嘉義 omitted because 市/縣 unknown)
    ("臺北", "臺北市"), ("台北", "臺北市"),
    ("新北", "新北市"), ("桃園", "桃園市"),
    ("臺中", "臺中市"), ("台中", "臺中市"),
    ("臺南", "臺南市"), ("台南", "臺南市"),
    ("高雄", "高雄市"), ("基隆", "基隆市"),
    ("苗栗", "苗栗縣"), ("彰化", "彰化縣"), ("南投", "南投縣"), ("雲林", "雲林縣"),
    ("屏東", "屏東縣"), ("宜蘭", "宜蘭縣"), ("花蓮", "花蓮縣"),
    ("臺東", "臺東縣"), ("台東", "臺東縣"),
    ("澎湖", "澎湖縣"), ("金門", "金門縣"), ("連江", "連江縣"),
];

/// Old 縣-administered 縣轄市 → current 區 (2010/2014 mergers)
const OLD_COUNTY_CITY: &[(&str, &str, &str)] = &[
    ("新北市", "板橋市", "板橋區"), ("新北市", "三重市", "三重區"), ("新北市", "中和市", "中和區"),
    ("新北市", "永和市", "永和區"), ("新北市", "新莊市", "新莊區"), ("新北市", "新店市", "新店區"),
    ("新北市", "樹林市", "樹林區"), ("新北市", "鶯歌鎮", "鶯歌區"), ("新北市", "三峽鎮", "三峽區"),
    ("新北市", "淡水鎮", "淡水區"), ("新北市", "汐止市", "汐止區"), ("新北市", "瑞芳鎮", "瑞芳區"),
    ("新北市", "土城市", "土城區"), ("新北市", "蘆洲市", "蘆洲區"), ("新北市", "五股鄉", "五股區"),
    ("新北市", "泰山鄉", "泰山區"), ("新北市", "林口鄉", "林口區"), ("新北市", "深坑鄉", "深坑區"),
    ("新北市", "石碇鄉", "石碇區"), ("新北市", "坪林鄉", "坪林區"), ("新北市", "三芝鄉", "三芝區"),
    ("新北市", "石門鄉", "石門區"), ("新北市", "八里鄉", "八里區"), ("新北市", "平溪鄉", "平溪區"),
    ("新北市", "雙溪鄉", "雙溪區"), ("新北市", "貢寮鄉", "貢寮區"), ("新北市", "金山鄉", "金山區"),
    ("新北市", "萬里鄉", "萬里區"), ("新北市", "烏來鄉", "烏來區"),
    ("桃園市", "桃園市", "桃園區"), ("桃園市", "中壢市", "中壢區"), ("桃園市", "平鎮市", "平鎮區"),
    ("桃園市", "八德市", "八德區"), ("桃園市", "楊梅市", "楊梅區"), ("桃園市", "大溪鎮", "大溪區"),
    ("桃園市", "蘆竹鄉", "蘆竹區"), ("桃園市", "大園鄉", "大園區"), ("桃園市", "龜山鄉", "龜山區"),
    ("桃園市", "龍潭鄉", "龍潭區"), ("桃園市", "新屋鄉", "新屋區"), ("桃園市", "觀音鄉", "觀音區"),
    ("桃園市", "復興鄉", "復興區"),
    ("臺中市", "豐原市", "豐原區"), ("臺中市", "大里市", "大里區"), ("臺中市", "太平市", "太平區"),
    ("臺中市", "東勢鎮", "東勢區"), ("臺中市", "大甲鎮", "大甲區"), ("臺中市", "清水鎮", "清水區"),
    ("臺中市", "沙鹿鎮", "沙鹿區"), ("臺中市", "梧棲鎮", "梧棲區"), ("臺中市", "后里鄉", "后里區"),
    ("臺中市", "神岡鄉", "神岡區"), ("臺中市", "潭子鄉", "潭子區"), ("臺中市", "大雅鄉", "大雅區"),
    ("臺中市", "新社鄉", "新社區"), ("臺中市", "石岡鄉", "石岡區"), ("臺中市", "外埔鄉", "外埔區"),
    ("臺中市", "大安鄉", "大安區"), ("臺中市", "烏日鄉", "烏日區"), ("臺中市", "大肚鄉", "大肚區"),
    ("臺中市", "龍井鄉", "龍井區"), ("臺中市", "霧峰鄉", "霧峰區"), ("臺中市", "和平鄉", "和平區"),
    ("臺南市", "新營市", "新營區"), ("臺南市", "永康市", "永康區"), ("臺南市", "鹽水鎮", "鹽水區"),
    ("臺南市", "白河鎮", "白河區"), ("臺南市", "麻豆鎮", "麻豆區"), ("臺南市", "佳里鎮", "佳里區"),
    ("臺南市", "新化鎮", "新化區"), ("臺南市", "善化鎮", "善化區"), ("臺南市", "學甲鎮", "學甲區"),
    ("臺南市", "柳營鄉", "柳營區"), ("臺南市", "後壁鄉", "後壁區"), ("臺南市", "東山鄉", "東山區"),
    ("臺南市", "下營鄉", "下營區"), ("臺南市", "六甲鄉", "六甲區"), ("臺南市", "官田鄉", "官田區"),
    ("臺南市", "大內鄉", "大內區"), ("臺南市", "西港鄉", "西港區"), ("臺南市", "七股鄉", "七股區"),
    ("臺南市", "將軍鄉", "將軍區"), ("臺南市", "北門鄉", "北門區"), ("臺南市", "新市鄉", "新市區"),
    ("臺南市", "安定鄉", "安定區"), ("臺南市", "山上鄉", "山上區"), ("臺南市", "玉井鄉", "玉井區"),
    ("臺南市", "楠西鄉", "楠西區"), ("臺南市", "南化鄉", "南化區"), ("臺南市", "左鎮鄉", "左鎮區"),
    ("臺南市", "仁德鄉", "仁德區"), ("臺南市", "歸仁鄉", "歸仁區"), ("臺南市", "關廟鄉", "關廟區"),
    ("臺南市", "龍崎鄉", "龍崎區"),
    ("高雄市", "鳳山市", "鳳山區"), ("高雄市", "岡山鎮", "岡山區"), ("高雄市", "旗山鎮", "旗山區"),
    ("高雄市", "美濃鎮", "美濃區"), ("高雄市", "林園鄉", "林園區"), ("高雄市", "大寮鄉", "大寮區"),
    ("高雄市", "大樹鄉", "大樹區"), ("高雄市", "大社鄉", "大社區"), ("高雄市", "仁武鄉", "仁武區"),
    ("高雄市", "鳥松鄉", "鳥松區"), ("高雄市", "橋頭鄉", "橋頭區"), ("高雄市", "燕巢鄉", "燕巢區"),
    ("高雄市", "田寮鄉", "田寮區"), ("高雄市", "阿蓮鄉", "阿蓮區"), ("高雄市", "路竹鄉", "路竹區"),
    ("高雄市", "湖內鄉", "湖內區"), ("高雄市", "茄萣鄉", "茄萣區"), ("高雄市", "永安鄉", "永安區"),
    ("高雄市", "彌陀鄉", "彌陀區"), ("高雄市", "梓官鄉", "梓官區"), ("高雄市", "六龜鄉", "六龜區"),
    ("高雄市", "甲仙鄉", "甲仙區"), ("高雄市", "杉林鄉", "杉林區"), ("高雄市", "內門鄉", "內門區"),
    ("高雄市", "茂林鄉", "茂林區"), ("高雄市", "桃源鄉", "桃源區"), ("高雄市", "那瑪夏鄉", "那瑪夏區"),
];

fn is_merged_city(c: &str) -> bool {
    matches!(c, "新北市" | "桃園市" | "臺中市" | "臺南市" | "高雄市")
}

fn match_city_prefix(cs: &[char]) -> Option<(usize, &'static str)> {
    let mut best: Option<(usize, &'static str)> = None;
    for (a, canon) in CITY_ALIASES {
        let ac: Vec<char> = a.chars().collect();
        if cs.len() >= ac.len() && cs[..ac.len()] == ac[..] {
            if best.map_or(true, |(l, _)| ac.len() > l) {
                best = Some((ac.len(), canon));
            }
        }
    }
    best
}

/// shanyang_tw_city_normalize
pub fn tw_city_normalize(val: &str) -> String {
    let h = to_halfwidth(val);
    let s: String = h.chars().filter(|c| !c.is_whitespace()).collect();
    let cs: Vec<char> = s.chars().collect();
    // exact alias match first
    for (a, canon) in CITY_ALIASES {
        if s == *a {
            return canon.to_string();
        }
    }
    if let Some((len, canon)) = match_city_prefix(&cs) {
        let rest: String = cs[len..].iter().collect();
        let rest = normalize_district_prefix(canon, &rest);
        return format!("{canon}{rest}");
    }
    s
}

/// If rest begins with an old county-administered township of a merged city, rewrite it.
fn normalize_district_prefix(city: &str, rest: &str) -> String {
    if !is_merged_city(city) {
        return rest.to_string();
    }
    for (c, old, new) in OLD_COUNTY_CITY {
        if *c == city && rest.starts_with(old) {
            return format!("{new}{}", &rest[old.len()..]);
        }
    }
    rest.to_string()
}

// ---------------------------------------------------------------- parse

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Address {
    pub zip: Option<String>,
    pub city: Option<String>,
    pub district: Option<String>,
    pub village: Option<String>,
    pub neighborhood: Option<i64>,
    pub road: Option<String>,
    pub section: Option<i64>,
    pub lane: Option<String>,
    pub alley: Option<String>,
    pub sub_alley: Option<String>,
    pub number: Option<String>,
    pub sub_number: Option<String>,
    pub floor: Option<i64>,
    pub sub_floor: Option<i64>,
    pub room: Option<String>,
    pub rest: Option<String>,
}

fn is_num_char(c: char) -> bool {
    c.is_ascii_digit() || is_numeral_char(c)
}

/// read a numeral run starting at i; returns (text, end)
fn read_num(cs: &[char], mut i: usize) -> (String, usize) {
    let s = i;
    while i < cs.len() && is_num_char(cs[i]) {
        i += 1;
    }
    (cs[s..i].iter().collect(), i)
}

fn num_of(t: &str) -> Option<i64> {
    parse_nonneg(t).ok()
}

/// Normalize a numeral token for lane/alley/number: Arabic if convertible, else as-is.
fn norm_num_token(t: &str) -> String {
    match num_of(t) {
        Some(v) => v.to_string(),
        None => t.to_string(),
    }
}

const SEP: [char; 4] = ['之', '-', '~', '～'];

/// Parse "N[之M|-M]" starting at i. Returns (main, sub, end) where end stops before the unit char.
fn read_num_pair(cs: &[char], i: usize) -> Option<(String, Option<String>, usize)> {
    let (a, mut j) = read_num(&cs, i);
    if a.is_empty() {
        return None;
    }
    let mut sub = None;
    if j < cs.len() && SEP.contains(&cs[j]) {
        let (b, k) = read_num(&cs, j + 1);
        if !b.is_empty() {
            sub = Some(b);
            j = k;
        }
    }
    Some((a, sub, j))
}

fn find_from(cs: &[char], start: usize, pred: impl Fn(char) -> bool) -> Option<usize> {
    (start..cs.len()).find(|&k| pred(cs[k]))
}

pub fn parse_address(addr: &str) -> Address {
    let mut a = Address::default();
    let h = to_halfwidth(addr);
    // unify dashes
    let h: String = h
        .chars()
        .map(|c| match c {
            '—' | '–' | '−' | '─' => '-',
            _ => c,
        })
        .collect();
    let h: String = h.trim_matches('|').to_string();
    let mut cs: Vec<char> = h.chars().map(|c| if c == ',' || c == '，' || c.is_whitespace() { '|' } else { c }).collect();
    // strip leading "台灣"/"臺灣"
    for pre in ["臺灣", "台灣"] {
        let p: Vec<char> = pre.chars().collect();
        if cs.len() >= 2 && cs[..2] == p[..] {
            cs.drain(..2);
        }
    }
    let mut i = 0usize;

    // zip: leading 3/5/6 digits (also 3-2 / 3-3)
    {
        let (d, j) = read_num(&cs, 0);
        if !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()) {
            let mut end = j;
            let mut zip = d.clone();
            if j < cs.len() && cs[j] == '-' {
                let (d2, k) = read_num(&cs, j + 1);
                if d.len() == 3 && (d2.len() == 2 || d2.len() == 3) && d2.chars().all(|c| c.is_ascii_digit()) {
                    zip.push_str(&d2);
                    end = k;
                }
            }
            let next_is_digit = end < cs.len() && cs[end].is_ascii_digit();
            if !next_is_digit && matches!(zip.len(), 3 | 5 | 6) && end < cs.len() {
                a.zip = Some(zip);
                i = end;
            } else if !next_is_digit && d.len() == 3 && end < cs.len() && !cs[end].is_ascii_digit() && j < cs.len() && cs[j] != '號' {
                // 3-digit zip
                if !matches!(cs[end], '巷' | '弄' | '樓' | '段' | '號' | 'F' | 'f' | '之') {
                    a.zip = Some(d);
                    i = end;
                }
            }
        }
    }

    // city
    if let Some((len, canon)) = match_city_prefix(&cs[i..]) {
        a.city = Some(canon.to_string());
        i += len;
    }

    // tail start: first numeral followed (after optional 之M) by 巷/弄/衖/號, or 地下/B floor, or numeral+樓/F
    let tail_start = find_tail_start(&cs, i);

    // head region [i, head_end): city(done) district village neighborhood road section
    let head_end = tail_start.unwrap_or(cs.len());
    let head: Vec<char> = cs[i..head_end].to_vec();
    let mut hpos = 0usize;

    // district: up to first 區/鄉/鎮/市 within head, but only if something precedes the suffix
    let k_qu = find_from(&head, 0, |c| c == '區');
    let k_other = find_from(&head, 0, |c| matches!(c, '鄉' | '鎮' | '市' | '巿'));
    // 區 wins over an earlier 鎮/鄉/市 inside the name (e.g. 前鎮區, 新市區)
    let k_d = match (k_qu, k_other) {
        (Some(q), Some(o)) => {
            if q > o && q - o <= 3 { Some(q) } else if q < o { Some(q) } else { Some(o) }
        }
        (Some(q), None) => Some(q),
        (None, o) => o,
    };
    if let Some(k) = k_d {
        if k >= 1 {
            let d: String = head[..=k].iter().collect();
            let d = d.replace('巿', "市");
            let d = match &a.city {
                Some(c) => normalize_district_prefix(c, &d),
                None => d,
            };
            a.district = Some(d);
            hpos = k + 1;
        }
    }
    // village: ...村 / ...里 before road
    if let Some(k) = find_from(&head, hpos, |c| matches!(c, '村' | '里')) {
        // ensure no road suffix earlier
        let road_before = find_from(&head, hpos, |c| matches!(c, '路' | '街' | '道')).map_or(false, |r| r < k);
        if k > hpos && !road_before {
            a.village = Some(head[hpos..=k].iter().collect());
            hpos = k + 1;
        }
    }
    // neighborhood: numeral + 鄰
    if let Some(k) = find_from(&head, hpos, |c| c == '鄰') {
        let t: String = head[hpos..k].iter().collect();
        if !t.is_empty() && t.chars().all(is_num_char) {
            a.neighborhood = num_of(&t);
            hpos = k + 1;
        }
    }
    // road + section
    if hpos < head.len() {
        let rem: Vec<char> = head[hpos..].to_vec();
        // section: trailing numeral + 段
        let mut road_part: Vec<char> = rem.clone();
        if rem.last() == Some(&'段') {
            let mut k = rem.len() - 1;
            while k > 0 && is_num_char(rem[k - 1]) {
                k -= 1;
            }
            if k < rem.len() - 1 {
                let t: String = rem[k..rem.len() - 1].iter().collect();
                a.section = num_of(&t);
                road_part = rem[..k].to_vec();
            }
        }
        if !road_part.is_empty() {
            let r: String = road_part.iter().collect();
            // road if it contains a road suffix or any other content; names without suffix also kept as road
            a.road = Some(r);
        }
    }

    // tail
    let mut rest_chars: Vec<char> = Vec::new();
    if let Some(ts) = tail_start {
        i = ts;
    } else {
        i = cs.len();
    }
    while i < cs.len() {
        let c = cs[i];
        // basement floor: 地下N[樓] / BN[F]
        if c == '地' && i + 1 < cs.len() && cs[i + 1] == '下' {
            let (t, j) = read_num(&cs, i + 2);
            if !t.is_empty() {
                let mut j2 = j;
                if j2 < cs.len() && (cs[j2] == '樓' || cs[j2] == '楼') {
                    j2 += 1;
                }
                a.floor = num_of(&t).map(|v| -v);
                i = j2;
                i = read_sub_floor(&cs, i, &mut a);
                continue;
            }
        }
        if (c == 'B' || c == 'b') && a.number.is_some() {
            let (t, j) = read_num(&cs, i + 1);
            if !t.is_empty() && t.chars().all(|x| x.is_ascii_digit()) {
                let mut j2 = j;
                if j2 < cs.len() && (cs[j2] == 'F' || cs[j2] == 'f' || cs[j2] == '樓') {
                    j2 += 1;
                }
                a.floor = num_of(&t).map(|v| -v);
                i = j2;
                i = read_sub_floor(&cs, i, &mut a);
                continue;
            }
        }
        if is_num_char(c) {
            if let Some((m, sub, j)) = read_num_pair(&cs, i) {
                if j < cs.len() {
                    let u = cs[j];
                    match u {
                        '巷' if a.lane.is_none() && a.number.is_none() => {
                            a.lane = Some(norm_num_token(&m));
                            i = j + 1;
                            continue;
                        }
                        '弄' if a.alley.is_none() && a.number.is_none() => {
                            a.alley = Some(norm_num_token(&m));
                            i = j + 1;
                            continue;
                        }
                        '衖' if a.sub_alley.is_none() && a.number.is_none() => {
                            a.sub_alley = Some(norm_num_token(&m));
                            i = j + 1;
                            continue;
                        }
                        '號' if a.number.is_none() => {
                            a.number = Some(norm_num_token(&m));
                            a.sub_number = sub.as_deref().map(norm_num_token);
                            i = j + 1;
                            if a.sub_number.is_none() && i < cs.len() && matches!(cs[i], '之' | '-') {
                                let (b, k) = read_num(&cs, i + 1);
                                if !b.is_empty() && !(k < cs.len() && matches!(cs[k], '樓' | '楼' | 'F' | 'f')) {
                                    a.sub_number = Some(norm_num_token(&b));
                                    i = k;
                                }
                            }
                            continue;
                        }
                        '樓' | '楼' if a.floor.is_none() => {
                            a.floor = num_of(&m);
                            a.sub_floor = sub.as_deref().and_then(num_of);
                            i = j + 1;
                            if a.sub_floor.is_none() {
                                i = read_sub_floor(&cs, i, &mut a);
                            }
                            continue;
                        }
                        'F' | 'f' if a.floor.is_none() => {
                            a.floor = num_of(&m);
                            a.sub_floor = sub.as_deref().and_then(num_of);
                            i = j + 1;
                            if a.sub_floor.is_none() {
                                i = read_sub_floor(&cs, i, &mut a);
                            }
                            continue;
                        }
                        '室' | '戶' if a.room.is_none() => {
                            a.room = Some(norm_num_token(&m));
                            i = j + 1;
                            continue;
                        }
                        '段' if a.section.is_none() && a.road.is_none() => {
                            a.section = num_of(&m);
                            i = j + 1;
                            continue;
                        }
                        _ => {}
                    }
                } else if a.number.is_some() && a.floor.is_none() && sub.is_none() {
                    // trailing bare floor number like "...1號3"
                    // not treated as floor (ambiguous) -> rest
                }
            }
        }
        if c != '|' {
            rest_chars.push(c);
        }
        i += 1;
    }
    if !rest_chars.is_empty() {
        a.rest = Some(rest_chars.iter().collect());
    }
    a
}

fn read_sub_floor(cs: &[char], i: usize, a: &mut Address) -> usize {
    if a.sub_floor.is_none() && i < cs.len() && SEP.contains(&cs[i]) {
        let (b, k) = read_num(&cs, i + 1);
        if !b.is_empty() {
            a.sub_floor = num_of(&b);
            return k;
        }
    }
    i
}

/// Find where the lane/alley/number/floor tail begins.
fn find_tail_start(cs: &[char], from: usize) -> Option<usize> {
    let mut k = from;
    while k < cs.len() {
        let c = cs[k];
        if c == '地' && k + 1 < cs.len() && cs[k + 1] == '下' {
            let (t, _) = read_num(&cs, k + 2);
            if !t.is_empty() {
                return Some(k);
            }
        }
        if (c == 'B' || c == 'b') && k > from {
            let (t, j) = read_num(&cs, k + 1);
            if !t.is_empty() && t.chars().all(|x| x.is_ascii_digit()) && (j >= cs.len() || matches!(cs[j], 'F' | 'f' | '樓' | '-' | '之')) {
                return Some(k);
            }
        }
        if is_num_char(c) && !(k > from && is_num_char(cs[k - 1])) {
            // numeral run not preceded by numeral; but may be preceded by road chars
            if let Some((_, _, j)) = read_num_pair(&cs, k) {
                if j < cs.len() && matches!(cs[j], '巷' | '弄' | '衖' | '號' | '樓' | '楼' | 'F' | 'f') {
                    return Some(k);
                }
                if j >= cs.len() && k > from {
                    // trailing bare number after road, e.g. 中山路12
                    let prev = cs[k - 1];
                    if matches!(prev, '路' | '街' | '道' | '段' | '里' | '村') {
                        return Some(k);
                    }
                }
            }
        }
        k += 1;
    }
    None
}

fn cn_sec(n: i64) -> String {
    tw_int_to_cn(n as i32).unwrap_or_else(|_| n.to_string())
}

impl Address {
    pub fn to_json(&self) -> serde_json::Value {
        fn os(v: &Option<String>) -> serde_json::Value {
            match v {
                Some(s) => serde_json::Value::String(s.clone()),
                None => serde_json::Value::Null,
            }
        }
        fn oi(v: Option<i64>) -> serde_json::Value {
            match v {
                Some(s) => serde_json::Value::from(s),
                None => serde_json::Value::Null,
            }
        }
        serde_json::json!({
            "zip": os(&self.zip),
            "city": os(&self.city),
            "district": os(&self.district),
            "village": os(&self.village),
            "neighborhood": oi(self.neighborhood),
            "road": os(&self.road),
            "section": oi(self.section),
            "lane": os(&self.lane),
            "alley": os(&self.alley),
            "sub_alley": os(&self.sub_alley),
            "number": os(&self.number),
            "sub_number": os(&self.sub_number),
            "floor": oi(self.floor),
            "sub_floor": oi(self.sub_floor),
            "room": os(&self.room),
            "rest": os(&self.rest),
        })
    }

    fn floor_text(f: i64) -> String {
        if f < 0 {
            format!("地下{}樓", -f)
        } else {
            format!("{f}樓")
        }
    }

    /// Canonical address string. zip / village / neighborhood / rest are not included.
    pub fn normalized(&self) -> String {
        let mut s = String::new();
        if let Some(c) = &self.city {
            s.push_str(c);
        }
        if let Some(d) = &self.district {
            s.push_str(d);
        }
        if let Some(r) = &self.road {
            s.push_str(r);
        }
        if let Some(x) = self.section {
            s.push_str(&cn_sec(x));
            s.push('段');
        }
        if let Some(x) = &self.lane {
            s.push_str(x);
            s.push('巷');
        }
        if let Some(x) = &self.alley {
            s.push_str(x);
            s.push('弄');
        }
        if let Some(x) = &self.sub_alley {
            s.push_str(x);
            s.push('衖');
        }
        if let Some(x) = &self.number {
            s.push_str(x);
            s.push('號');
            if let Some(y) = &self.sub_number {
                s.push('之');
                s.push_str(y);
                // keep 號之2 and 5樓 visually distinct
                if self.floor.is_some() || self.room.is_some() {
                    s.push(',');
                }
            }
        }
        if let Some(f) = self.floor {
            s.push_str(&Self::floor_text(f));
            if let Some(y) = self.sub_floor {
                s.push('之');
                s.push_str(&y.to_string());
            }
        }
        if let Some(r) = &self.room {
            if self.sub_floor.is_some() {
                s.push(',');
            }
            s.push_str(r);
            s.push_str("室");
        }
        if let Some(r) = &self.rest {
            s.push_str(r);
        }
        s
    }

    /// Dedup / JOIN key: city|district|road|section|lane|alley|sub_alley|number|sub_number|floor|sub_floor|room
    pub fn key(&self) -> String {
        let o = |v: &Option<String>| v.clone().unwrap_or_default();
        let n = |v: Option<i64>| v.map(|x| x.to_string()).unwrap_or_default();
        [
            o(&self.city),
            o(&self.district),
            o(&self.road),
            n(self.section),
            o(&self.lane),
            o(&self.alley),
            o(&self.sub_alley),
            o(&self.number),
            o(&self.sub_number),
            n(self.floor),
            n(self.sub_floor),
            o(&self.room),
        ]
        .join("|")
    }
}
