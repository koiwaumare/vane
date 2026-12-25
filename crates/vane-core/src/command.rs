//! Pure-Rust instant command evaluator for Universal Search (Vane Command).
//! Supports arithmetic expressions, percentage phrases, unit conversions, and
//! currency conversions with live rates plus built-in offline fallbacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    Math,
    Unit,
    Currency,
}

impl CommandKind {
    pub fn label(self) -> &'static str {
        match self {
            CommandKind::Math => "Calculator",
            CommandKind::Unit => "Unit Converter",
            CommandKind::Currency => "Currency",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandAnswer {
    pub result: String,
    pub subtitle: String,
    pub kind: CommandKind,
    pub copy_value: String,
}

/// Baseline offline fallback rates (units per 1.0 USD) used before live rates load.
pub const FALLBACK_FX_RATES_USD: &[(&str, f64)] = &[
    ("USD", 1.0),
    ("IDR", 16200.0),
    ("EUR", 0.92),
    ("GBP", 0.79),
    ("SGD", 1.34),
    ("JPY", 154.0),
    ("MYR", 4.45),
    ("AUD", 1.54),
    ("CAD", 1.40),
    ("CHF", 0.88),
    ("CNY", 7.24),
    ("HKD", 7.78),
    ("KRW", 1390.0),
    ("THB", 34.5),
    ("VND", 25400.0),
    ("PHP", 58.2),
    ("INR", 84.5),
    ("TWD", 32.4),
];

pub fn evaluate_command(query: &str, fx_rates_usd: &[(String, f64)]) -> Option<CommandAnswer> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return None;
    }
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("vane://")
    {
        return None;
    }
    let cleaned = strip_natural_wrappers(trimmed);
    if cleaned.is_empty() {
        return None;
    }

    if let Some(ans) = eval_currency(&cleaned, fx_rates_usd) {
        return Some(ans);
    }
    if let Some(ans) = eval_unit(&cleaned) {
        return Some(ans);
    }
    if let Some(ans) = eval_percent_phrase(&cleaned) {
        return Some(ans);
    }
    eval_math_expression(&cleaned)
}

fn strip_natural_wrappers(input: &str) -> String {
    let mut s = input.trim().trim_end_matches(['?', '!', '.']).trim().to_string();
    let prefixes = [
        "how much is ",
        "how much are ",
        "how many is ",
        "how many ",
        "what is the value of ",
        "what is ",
        "what's ",
        "whats ",
        "calculate ",
        "calc ",
        "convert ",
        "berapa harga ",
        "berapa nilai ",
        "berapa ",
        "hitung ",
        "konversi ",
        "tukar ",
        "ubah ",
        "please ",
    ];
    let lower = s.to_ascii_lowercase();
    for p in prefixes {
        if lower.starts_with(p) {
            s = s[p.len()..].trim().to_string();
            break;
        }
    }
    let suffixes = [
        " how much",
        " how",
        " please",
        " berapa",
        " dong",
        " ya",
        " now",
        " today",
        " right now",
        " =",
    ];
    loop {
        let low = s.to_ascii_lowercase();
        let mut stripped = false;
        for sf in suffixes {
            if low.ends_with(sf) {
                s = s[..s.len() - sf.len()].trim().to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    s.trim_end_matches(['?', '!', '=', ',']).trim().to_string()
}

fn magnitude_multiplier(word: &str) -> Option<f64> {
    match word.trim().to_ascii_lowercase().as_str() {
        "ratus" | "hundred" | "hundreds" => Some(100.0),
        "ribu" | "rb" | "ribuan" | "thousand" | "thousands" | "k" | "grand" => Some(1_000.0),
        "lakh" | "lakhs" => Some(100_000.0),
        "juta" | "jt" | "jutaan" | "million" | "millions" | "m" | "mil" => Some(1_000_000.0),
        "crore" | "crores" => Some(10_000_000.0),
        "miliar" | "milyar" | "billion" | "billions" | "b" | "bn" => Some(1_000_000_000.0),
        "triliun" | "trillion" | "trillions" | "t" | "tn" => Some(1_000_000_000_000.0),
        _ => None,
    }
}

fn parse_human_number(raw: &str) -> Option<f64> {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let first = tokens[0].replace(',', "").replace('_', "");
    let (base, mut mult) = if let Ok(v) = first.parse::<f64>() {
        (v, 1.0)
    } else {
        // Check attached magnitude suffix like "100k", "2.5jt", "10ribu"
        let mut split = 0usize;
        for (i, ch) in first.char_indices() {
            if ch.is_ascii_digit() || ch == '.' || (i == 0 && ch == '-') {
                split = i + ch.len_utf8();
            } else {
                break;
            }
        }
        if split == 0 || split >= first.len() {
            return None;
        }
        let v = first[..split].parse::<f64>().ok()?;
        let suf = &first[split..];
        let m = magnitude_multiplier(suf)?;
        (v, m)
    };
    if tokens.len() >= 2 {
        if let Some(m) = magnitude_multiplier(tokens[1]) {
            mult *= m;
        } else {
            return None;
        }
    }
    if tokens.len() > 2 {
        return None;
    }
    Some(base * mult)
}

fn format_number(val: f64, max_decimals: usize) -> String {
    if !val.is_finite() {
        return String::new();
    }
    let abs = val.abs();
    let decimals = if max_decimals == 0 {
        0
    } else if abs >= 1000.0 && (val.fract().abs() < 1e-9) {
        0
    } else {
        max_decimals
    };
    let s = format!("{:.*}", decimals, val);
    let (neg, unsigned) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else {
        (false, s.as_str())
    };
    let (int_part, frac_part) = match unsigned.split_once('.') {
        Some((i, f)) => (i, f.trim_end_matches('0')),
        None => (unsigned, ""),
    };
    let mut with_commas = String::with_capacity(int_part.len() + 8);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let int_fmt: String = with_commas.chars().rev().collect();
    let mut out = String::new();
    if neg && !(int_fmt == "0" && frac_part.is_empty()) {
        out.push('-');
    }
    out.push_str(&int_fmt);
    if !frac_part.is_empty() {
        out.push('.');
        out.push_str(frac_part);
    }
    out
}

fn format_plain(val: f64, max_decimals: usize) -> String {
    let s = format!("{:.*}", max_decimals, val);
    if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    } else {
        s
    }
}

fn currency_symbol(code: &str) -> &'static str {
    match code {
        "USD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        "CNY" => "¥",
        "IDR" => "Rp ",
        "SGD" => "S$",
        "MYR" => "RM ",
        "AUD" => "A$",
        "CAD" => "C$",
        "HKD" => "HK$",
        "KRW" => "₩",
        "THB" => "฿",
        "VND" => "₫",
        "PHP" => "₱",
        "INR" => "₹",
        "TWD" => "NT$",
        _ => "",
    }
}

fn normalize_currency_code(raw: &str) -> Option<&'static str> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "usd" | "$" | "dollar" | "dollars" => Some("USD"),
        "idr" | "rp" | "rupiah" => Some("IDR"),
        "eur" | "€" | "euro" | "euros" => Some("EUR"),
        "gbp" | "£" | "pound" | "pounds" => Some("GBP"),
        "sgd" | "s$" => Some("SGD"),
        "jpy" | "¥" | "yen" => Some("JPY"),
        "myr" | "rm" | "ringgit" => Some("MYR"),
        "aud" | "a$" => Some("AUD"),
        "cad" | "c$" => Some("CAD"),
        "chf" | "franc" => Some("CHF"),
        "cny" | "rmb" | "yuan" => Some("CNY"),
        "hkd" | "hk$" => Some("HKD"),
        "krw" | "₩" | "won" => Some("KRW"),
        "thb" | "฿" | "baht" => Some("THB"),
        "vnd" | "₫" => Some("VND"),
        "php" | "₱" | "peso" => Some("PHP"),
        "inr" | "₹" | "rupee" => Some("INR"),
        "twd" | "nt$" => Some("TWD"),
        _ => None,
    }
}

fn lookup_fx_rate(code: &str, live: &[(String, f64)]) -> Option<(f64, bool)> {
    if let Some((_, rate)) = live.iter().find(|(c, r)| c.eq_ignore_ascii_case(code) && *r > 0.0) {
        return Some((*rate, true));
    }
    FALLBACK_FX_RATES_USD
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(code))
        .map(|(_, r)| (*r, false))
}

fn split_conversion_phrase(input: &str) -> Option<(&str, &str)> {
    let lower = input.to_ascii_lowercase();
    for sep in [
        " to ", " in ", " into ", " ke ", " jadi ", " dalam ", " menjadi ", " -> ", " = ",
    ] {
        if let Some(idx) = lower.find(sep) {
            let lhs = input[..idx].trim();
            let rhs = input[idx + sep.len()..].trim();
            if !lhs.is_empty() && !rhs.is_empty() {
                return Some((lhs, rhs));
            }
        }
    }
    None
}

fn split_value_and_unit(lhs: &str) -> Option<(f64, String)> {
    let trimmed = lhs.trim();
    // Handle currency symbol prefixes like "$100k", "Rp 100 ribu", "€2.5 million"
    let prefixes = [
        ("hk$", "HKD"),
        ("nt$", "TWD"),
        ("s$", "SGD"),
        ("a$", "AUD"),
        ("c$", "CAD"),
        ("rp", "IDR"),
        ("rm", "MYR"),
        ("$", "USD"),
        ("€", "EUR"),
        ("£", "GBP"),
        ("¥", "JPY"),
        ("₩", "KRW"),
        ("฿", "THB"),
        ("₫", "VND"),
        ("₱", "PHP"),
        ("₹", "INR"),
    ];
    let lower = trimmed.to_ascii_lowercase();
    for (p, code) in prefixes {
        if lower.starts_with(p) {
            let rest = trimmed[p.len()..].trim();
            if let Some(val) = parse_human_number(rest) {
                return Some((val, code.to_string()));
            }
        }
    }
    // Find split between numeric prefix (with optional sign/decimal/commas) and suffix words
    let mut split_at = 0usize;
    for (i, ch) in trimmed.char_indices() {
        if ch.is_ascii_digit() || ch == '.' || ch == ',' || ch == '_' || (i == 0 && ch == '-') {
            split_at = i + ch.len_utf8();
        } else {
            break;
        }
    }
    if split_at == 0 {
        return None;
    }
    let num_part = trimmed[..split_at].replace(',', "").replace('_', "");
    let rest = trimmed[split_at..].trim();
    if rest.is_empty() {
        return None;
    }
    let mut val = num_part.parse::<f64>().ok()?;
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() >= 2 {
        if let Some(mult) = magnitude_multiplier(parts[0]) {
            val *= mult;
            let unit_part = parts[1..].join(" ");
            return Some((val, unit_part));
        }
    }
    // Attached magnitude like "100k usd" or "2.5jt idr"
    if parts.len() == 2 {
        if let Some(mult) = magnitude_multiplier(parts[0]) {
            return Some((val * mult, parts[1].to_string()));
        }
    }
    if parts.len() == 1 {
        let single = parts[0];
        let low_single = single.to_ascii_lowercase();
        for (suf, mult) in [
            ("ribu", 1_000.0),
            ("rb", 1_000.0),
            ("juta", 1_000_000.0),
            ("jt", 1_000_000.0),
            ("k", 1_000.0),
        ] {
            if let Some(unit) = low_single.strip_prefix(suf) {
                if normalize_currency_code(unit).is_some() {
                    return Some((val * mult, unit.to_string()));
                }
            }
        }
    }
    Some((val, rest.to_string()))
}

fn eval_currency(input: &str, live_rates: &[(String, f64)]) -> Option<CommandAnswer> {
    let (lhs, rhs) = split_conversion_phrase(input)?;
    let (amount, from_raw) = split_value_and_unit(lhs)?;
    let from = normalize_currency_code(&from_raw)?;
    let to = normalize_currency_code(rhs)?;
    if from == to && !input.contains('=') {
        return None;
    }
    let (from_rate, from_live) = lookup_fx_rate(from, live_rates)?;
    let (to_rate, to_live) = lookup_fx_rate(to, live_rates)?;
    let usd = amount / from_rate;
    let converted = usd * to_rate;
    let unit_rate = to_rate / from_rate;

    let out_decimals = if converted.abs() >= 100.0 && matches!(to, "IDR" | "JPY" | "KRW" | "VND") {
        0
    } else if converted.abs() < 0.01 && converted != 0.0 {
        6
    } else {
        2
    };
    let sym = currency_symbol(to);
    let result = if sym.is_empty() {
        format!("{} {to}", format_number(converted, out_decimals))
    } else {
        format!("{sym}{} {to}", format_number(converted, out_decimals))
    };
    let copy_value = format_plain(converted, out_decimals);
    let source_tag = if from_live && to_live {
        "Live FX"
    } else {
        "Est. rate"
    };
    let rate_decimals = if unit_rate < 0.01 { 6 } else if unit_rate >= 100.0 { 2 } else { 4 };
    let subtitle = format!(
        "{} {from} = {result} · 1 {from} ≈ {} {to} · {source_tag}",
        format_number(amount, 2),
        format_number(unit_rate, rate_decimals)
    );
    Some(CommandAnswer {
        result,
        subtitle,
        kind: CommandKind::Currency,
        copy_value,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitCat {
    Length,
    Mass,
    Temp,
    Data,
    Speed,
    Time,
}

fn parse_unit(raw: &str) -> Option<(UnitCat, &'static str, f64)> {
    let lower = raw.trim().to_ascii_lowercase().replace("°", "");
    let s = lower.as_str();
    match s {
        // Length (base: meter)
        "m" | "meter" | "meters" | "metre" | "metres" => Some((UnitCat::Length, "m", 1.0)),
        "km" | "kilometer" | "kilometers" | "kilometre" => Some((UnitCat::Length, "km", 1000.0)),
        "cm" | "centimeter" | "centimeters" => Some((UnitCat::Length, "cm", 0.01)),
        "mm" | "millimeter" | "millimeters" => Some((UnitCat::Length, "mm", 0.001)),
        "mi" | "mile" | "miles" => Some((UnitCat::Length, "mi", 1609.344)),
        "ft" | "foot" | "feet" => Some((UnitCat::Length, "ft", 0.3048)),
        "in" | "inch" | "inches" => Some((UnitCat::Length, "in", 0.0254)),
        "yd" | "yard" | "yards" => Some((UnitCat::Length, "yd", 0.9144)),
        // Mass (base: kilogram)
        "kg" | "kilo" | "kilos" | "kilogram" | "kilograms" => Some((UnitCat::Mass, "kg", 1.0)),
        "g" | "gram" | "grams" => Some((UnitCat::Mass, "g", 0.001)),
        "mg" | "milligram" | "milligrams" => Some((UnitCat::Mass, "mg", 0.000_001)),
        "lb" | "lbs" | "pound" | "pounds" => Some((UnitCat::Mass, "lb", 0.453_592_37)),
        "oz" | "ounce" | "ounces" => Some((UnitCat::Mass, "oz", 0.028_349_523)),
        // Temperature
        "c" | "celsius" | "degc" => Some((UnitCat::Temp, "°C", 0.0)),
        "f" | "fahrenheit" | "degf" => Some((UnitCat::Temp, "°F", 0.0)),
        "k" | "kelvin" => Some((UnitCat::Temp, "K", 0.0)),
        // Data (base: byte, decimal SI for consistency with OS disk labels)
        "b" | "byte" | "bytes" => Some((UnitCat::Data, "B", 1.0)),
        "kb" | "kilobyte" | "kilobytes" => Some((UnitCat::Data, "KB", 1024.0)),
        "mb" | "megabyte" | "megabytes" => Some((UnitCat::Data, "MB", 1024.0 * 1024.0)),
        "gb" | "gigabyte" | "gigabytes" => Some((UnitCat::Data, "GB", 1024.0 * 1024.0 * 1024.0)),
        "tb" | "terabyte" | "terabytes" => {
            Some((UnitCat::Data, "TB", 1024.0 * 1024.0 * 1024.0 * 1024.0))
        }
        // Speed (base: m/s)
        "mps" | "m/s" => Some((UnitCat::Speed, "m/s", 1.0)),
        "kmh" | "km/h" | "kph" => Some((UnitCat::Speed, "km/h", 1.0 / 3.6)),
        "mph" | "mi/h" => Some((UnitCat::Speed, "mph", 0.447_04)),
        // Time (base: seconds)
        "s" | "sec" | "secs" | "second" | "seconds" => Some((UnitCat::Time, "s", 1.0)),
        "min" | "mins" | "minute" | "minutes" => Some((UnitCat::Time, "min", 60.0)),
        "h" | "hr" | "hrs" | "hour" | "hours" => Some((UnitCat::Time, "h", 3600.0)),
        "d" | "day" | "days" => Some((UnitCat::Time, "d", 86400.0)),
        _ => None,
    }
}

fn eval_unit(input: &str) -> Option<CommandAnswer> {
    let (lhs, rhs) = split_conversion_phrase(input)?;
    let (amount, from_raw) = split_value_and_unit(lhs)?;
    let (from_cat, from_label, from_factor) = parse_unit(&from_raw)?;
    let (to_cat, to_label, to_factor) = parse_unit(rhs)?;
    if from_cat != to_cat {
        return None;
    }

    let converted = if from_cat == UnitCat::Temp {
        let celsius = match from_label {
            "°C" => amount,
            "°F" => (amount - 32.0) * 5.0 / 9.0,
            "K" => amount - 273.15,
            _ => return None,
        };
        match to_label {
            "°C" => celsius,
            "°F" => celsius * 9.0 / 5.0 + 32.0,
            "K" => celsius + 273.15,
            _ => return None,
        }
    } else {
        (amount * from_factor) / to_factor
    };

    let dec = if converted.abs() < 0.01 && converted != 0.0 {
        6
    } else {
        4
    };
    let result = format!("{} {to_label}", format_number(converted, dec));
    let copy_value = format_plain(converted, dec);
    let subtitle = format!("{} {from_label} = {result}", format_number(amount, 4));
    Some(CommandAnswer {
        result,
        subtitle,
        kind: CommandKind::Unit,
        copy_value,
    })
}

fn eval_percent_phrase(input: &str) -> Option<CommandAnswer> {
    let lower = input.to_ascii_lowercase();
    // "20% of 450", "25% of 1.5 juta", or "20% dari 100 ribu"
    for kw in [" of ", " dari "] {
        if let Some((left, right)) = lower.split_once(kw) {
            let pct_str = left
                .trim()
                .trim_end_matches("percent")
                .trim_end_matches("persen")
                .trim_end_matches('%')
                .trim()
                .replace(',', "");
            if left.contains('%') || left.contains("percent") || left.contains("persen") {
                let pct = pct_str.parse::<f64>().ok()?;
                let base = parse_human_number(right.trim())?;
                let val = (pct / 100.0) * base;
                let result = format_number(val, 4);
                let copy_value = format_plain(val, 4);
                return Some(CommandAnswer {
                    subtitle: format!(
                        "{}% of {} = {result}",
                        format_plain(pct, 2),
                        format_number(base, 4)
                    ),
                    result,
                    kind: CommandKind::Math,
                    copy_value,
                });
            }
        }
    }
    // "1200 + 15%" or "1200 - 15%"
    let compact = input.replace(',', "").replace(' ', "");
    if compact.ends_with('%') {
        let body = &compact[..compact.len() - 1];
        if let Some(op_idx) = body.rfind(['+', '-']) {
            if op_idx > 0 {
                let op = body.as_bytes()[op_idx] as char;
                let base = body[..op_idx].parse::<f64>().ok()?;
                let pct = body[op_idx + 1..].parse::<f64>().ok()?;
                let delta = base * (pct / 100.0);
                let val = if op == '+' { base + delta } else { base - delta };
                let result = format_number(val, 4);
                let copy_value = format_plain(val, 4);
                return Some(CommandAnswer {
                    subtitle: format!(
                        "{} {op} {}% ({})",
                        format_number(base, 4),
                        format_plain(pct, 2),
                        format_number(delta, 4)
                    ),
                    result,
                    kind: CommandKind::Math,
                    copy_value,
                });
            }
        }
    }
    None
}

// ── Recursive-descent math expression parser ────────────────────────────────

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    Pow,
    LParen,
    RParen,
    Ident(String),
}

fn tokenize(input: &str) -> Option<(Vec<Tok>, bool)> {
    let mut out = Vec::new();
    let mut interesting = false;
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() || ch == ',' {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            let mut dots = 0;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    dots += 1;
                    if dots > 1 {
                        return None;
                    }
                }
                i += 1;
            }
            let num: f64 = chars[start..i].iter().collect::<String>().parse().ok()?;
            out.push(Tok::Num(num));
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect::<String>().to_ascii_lowercase();
            interesting = true;
            out.push(Tok::Ident(ident));
            continue;
        }
        match ch {
            '+' => {
                interesting = true;
                out.push(Tok::Plus);
            }
            '-' | '−' => {
                interesting = true;
                out.push(Tok::Minus);
            }
            '*' | '×' => {
                interesting = true;
                out.push(Tok::Mul);
            }
            '/' | '÷' => {
                interesting = true;
                out.push(Tok::Div);
            }
            '%' => {
                interesting = true;
                out.push(Tok::Mod);
            }
            '^' => {
                interesting = true;
                out.push(Tok::Pow);
            }
            '(' => {
                interesting = true;
                out.push(Tok::LParen);
            }
            ')' => {
                out.push(Tok::RParen);
            }
            '=' => {
                // Allow trailing '='
                if i + 1 != chars.len() {
                    return None;
                }
            }
            _ => return None,
        }
        i += 1;
    }
    Some((out, interesting))
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<&'a Tok> {
        let t = self.toks.get(self.pos)?;
        self.pos += 1;
        Some(t)
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Plus => {
                    self.next();
                    left += self.parse_term()?;
                }
                Tok::Minus => {
                    self.next();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_pow()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Mul => {
                    self.next();
                    left *= self.parse_pow()?;
                }
                Tok::Div => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    left /= rhs;
                }
                Tok::Mod => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    left %= rhs;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_pow(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Pow)) {
            self.next();
            let exp = self.parse_pow()?;
            Some(base.powf(exp))
        } else {
            Some(base)
        }
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.next();
                Some(-self.parse_unary()?)
            }
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.next()? {
            Tok::Num(n) => Some(*n),
            Tok::LParen => {
                let v = self.parse_expr()?;
                if matches!(self.next(), Some(Tok::RParen)) {
                    Some(v)
                } else {
                    None
                }
            }
            Tok::Ident(name) => match name.as_str() {
                "pi" => Some(std::f64::consts::PI),
                "e" => Some(std::f64::consts::E),
                "sqrt" | "abs" | "sin" | "cos" | "tan" | "log" | "ln" | "round" | "floor"
                | "ceil" => {
                    if !matches!(self.next(), Some(Tok::LParen)) {
                        return None;
                    }
                    let arg = self.parse_expr()?;
                    if !matches!(self.next(), Some(Tok::RParen)) {
                        return None;
                    }
                    Some(match name.as_str() {
                        "sqrt" => arg.sqrt(),
                        "abs" => arg.abs(),
                        "sin" => arg.to_radians().sin(),
                        "cos" => arg.to_radians().cos(),
                        "tan" => arg.to_radians().tan(),
                        "log" => arg.log10(),
                        "ln" => arg.ln(),
                        "round" => arg.round(),
                        "floor" => arg.floor(),
                        "ceil" => arg.ceil(),
                        _ => return None,
                    })
                }
                _ => None,
            },
            _ => None,
        }
    }
}

fn eval_math_expression(input: &str) -> Option<CommandAnswer> {
    let (toks, interesting) = tokenize(input)?;
    if !interesting || toks.is_empty() {
        return None;
    }
    let mut parser = Parser { toks: &toks, pos: 0 };
    let val = parser.parse_expr()?;
    if parser.pos != toks.len() || !val.is_finite() {
        return None;
    }
    let result = format_number(val, 6);
    let copy_value = format_plain(val, 6);
    Some(CommandAnswer {
        subtitle: format!("{} = {result}", input.trim().trim_end_matches('=')),
        result,
        kind: CommandKind::Math,
        copy_value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_math_and_percentages() {
        let a = evaluate_command("2 + 3 * (4 + 1)", &[]).unwrap();
        assert_eq!(a.kind, CommandKind::Math);
        assert_eq!(a.copy_value, "17");

        let p = evaluate_command("20% of 450", &[]).unwrap();
        assert_eq!(p.copy_value, "90");

        let p2 = evaluate_command("1200 + 15%", &[]).unwrap();
        assert_eq!(p2.copy_value, "1380");

        let s = evaluate_command("sqrt(144) + 2^3", &[]).unwrap();
        assert_eq!(s.copy_value, "20");

        // Plain search queries or single numbers should not trigger calculator
        assert!(evaluate_command("2026", &[]).is_none());
        assert!(evaluate_command("rust programming", &[]).is_none());
        assert!(evaluate_command("https://example.com/1+2", &[]).is_none());
    }

    #[test]
    fn converts_units_and_currencies() {
        let u = evaluate_command("10 km to mi", &[]).unwrap();
        assert_eq!(u.kind, CommandKind::Unit);
        assert!(u.result.starts_with("6.2137"));

        let t = evaluate_command("100 c to f", &[]).unwrap();
        assert_eq!(t.copy_value, "212");

        let d = evaluate_command("2 gb to mb", &[]).unwrap();
        assert_eq!(d.copy_value, "2048");

        let live = vec![
            ("USD".to_string(), 1.0),
            ("IDR".to_string(), 16000.0),
            ("EUR".to_string(), 0.9),
        ];
        let fx = evaluate_command("100 usd to idr", &live).unwrap();
        assert_eq!(fx.kind, CommandKind::Currency);
        assert_eq!(fx.copy_value, "1600000");
        assert!(fx.subtitle.contains("Live FX"));

        let fx_sym = evaluate_command("$50 in idr", &live).unwrap();
        assert_eq!(fx_sym.copy_value, "800000");

        // Natural language English & Indonesian phrases
        let nl1 = evaluate_command("100 ribu idr to usd how?", &live).unwrap();
        assert_eq!(nl1.kind, CommandKind::Currency);
        assert_eq!(nl1.copy_value, "6.25");

        let nl2 = evaluate_command("100 thousand usd to idr how?", &live).unwrap();
        assert_eq!(nl2.copy_value, "1600000000");

        let nl3 = evaluate_command("2.5 juta rupiah ke usd", &live).unwrap();
        assert_eq!(nl3.copy_value, "156.25");

        let nl4 = evaluate_command("how much is 50k usd in eur?", &live).unwrap();
        assert_eq!(nl4.copy_value, "45000");

        let nl5 = evaluate_command("what is 25% of 1.5 juta", &live).unwrap();
        assert_eq!(nl5.copy_value, "375000");
    }
}
