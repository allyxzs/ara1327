//! ARA 1327 core: preservation audit + minimal JSON (stdlib only, no crates).
pub mod web;
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> {
        if let Value::Obj(p) = self { p.iter().find(|(n, _)| n == k).map(|(_, v)| v) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_num(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_bool(&self) -> bool { matches!(self, Value::Bool(true)) }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(v) = self { Some(v) } else { None } }
}
pub fn obj(pairs: Vec<(&str, Value)>) -> Value { Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
pub fn s(v: &str) -> Value { Value::Str(v.to_string()) }
pub fn n(v: f64) -> Value { Value::Num((v * 10.0).round() / 10.0) }

pub struct Parser<'a> { chars: Vec<char>, pos: usize, _m: std::marker::PhantomData<&'a ()> }
pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = Parser { chars: text.chars().collect(), pos: 0, _m: std::marker::PhantomData };
    let v = p.value()?; p.ws();
    if p.pos != p.chars.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() { self.pos += 1; } }
    fn peek(&mut self) -> Result<char, String> { self.ws(); self.chars.get(self.pos).copied().ok_or("unexpected end of JSON".to_string()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            '{' => { self.pos += 1; let mut pairs = Vec::new();
                if self.peek()? == '}' { self.pos += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match self.value()? { Value::Str(x) => x, _ => return Err("object key must be string".into()) };
                    if self.peek()? != ':' { return Err("expected :".into()); } self.pos += 1;
                    let v = self.value()?; pairs.push((k, v));
                    match self.peek()? { ',' => self.pos += 1, '}' => { self.pos += 1; break; } c => return Err(format!("expected , or }} got {c}")) } }
                Ok(Value::Obj(pairs)) }
            '[' => { self.pos += 1; let mut items = Vec::new();
                if self.peek()? == ']' { self.pos += 1; return Ok(Value::Arr(items)); }
                loop { items.push(self.value()?);
                    match self.peek()? { ',' => self.pos += 1, ']' => { self.pos += 1; break; } c => return Err(format!("expected , or ] got {c}")) } }
                Ok(Value::Arr(items)) }
            '"' => Ok(Value::Str(self.string()?)),
            't' => self.lit("true", Value::Bool(true)),
            'f' => self.lit("false", Value::Bool(false)),
            'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, word: &str, v: Value) -> Result<Value, String> {
        for c in word.chars() { if self.chars.get(self.pos) != Some(&c) { return Err(format!("invalid literal, expected {word}")); } self.pos += 1; }
        Ok(v)
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while self.pos < self.chars.len() && "-+0123456789.eE".contains(self.chars[self.pos]) { self.pos += 1; }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Value::Num).map_err(|_| format!("invalid number {text}"))
    }
    fn string(&mut self) -> Result<String, String> {
        self.pos += 1; let mut out = String::new();
        loop {
            let c = *self.chars.get(self.pos).ok_or("unterminated string")?; self.pos += 1;
            match c {
                '"' => break,
                '\\' => { let e = *self.chars.get(self.pos).ok_or("bad escape")?; self.pos += 1;
                    match e { '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                        'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                        'b' => out.push('\u{8}'), 'f' => out.push('\u{c}'),
                        'u' => { let hex: String = self.chars[self.pos..self.pos+4].iter().collect(); self.pos += 4;
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                        _ => return Err("bad escape".into()) } }
                _ => out.push(c),
            }
        }
        Ok(out)
    }
}
fn escape(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() { match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"), '\t' => out.push_str("\\t"), '\r' => out.push_str("\\r"),
        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)), c => out.push(c) } }
    out.push('"'); out
}
pub fn stringify(v: &Value) -> String { pretty(v, 0) }
fn pretty(v: &Value, indent: usize) -> String {
    let pad = "  ".repeat(indent); let pad2 = "  ".repeat(indent + 1);
    match v {
        Value::Null => "null".into(), Value::Bool(b) => b.to_string(),
        Value::Num(x) => if x.fract() == 0.0 { format!("{}", *x as i64) } else { format!("{x:.1}") },
        Value::Str(t) => escape(t),
        Value::Arr(items) => if items.is_empty() { "[]".into() } else {
            format!("[\n{}\n{pad}]", items.iter().map(|i| format!("{pad2}{}", pretty(i, indent + 1))).collect::<Vec<_>>().join(",\n")) },
        Value::Obj(pairs) => if pairs.is_empty() { "{}".into() } else {
            format!("{{\n{}\n{pad}}}", pairs.iter().map(|(k, val)| format!("{pad2}{}: {}", escape(k), pretty(val, indent + 1))).collect::<Vec<_>>().join(",\n")) },
    }
}

pub const PORTA: u16 = 13270;
pub const DEMO_JSON: &str = "{\"records\": [{\"id\": \"R01\", \"title\": \"Congada do Rosário — fita de rolo\", \"format\": \"reel\", \"year\": 1968, \"checksum\": false, \"metadataFields\": 5, \"copies\": 1}, {\"id\": \"R02\", \"title\": \"Maracatu da Aurora — cassete\", \"format\": \"cassette\", \"year\": 1982, \"checksum\": false, \"metadataFields\": 6, \"copies\": 2}, {\"id\": \"R03\", \"title\": \"Moda de Viola — vinil\", \"format\": \"vinyl\", \"year\": 1975, \"checksum\": true, \"metadataFields\": 8, \"copies\": 3}, {\"id\": \"R04\", \"title\": \"Carimbó do Rio — digital\", \"format\": \"digital\", \"year\": 2015, \"checksum\": true, \"metadataFields\": 8, \"copies\": 4}, {\"id\": \"R05\", \"title\": \"Fandango Caiçara — cassete\", \"format\": \"cassette\", \"year\": 1990, \"checksum\": false, \"metadataFields\": 4, \"copies\": 1}, {\"id\": \"R06\", \"title\": \"Coco de Roda — rolo\", \"format\": \"reel\", \"year\": 1959, \"checksum\": false, \"metadataFields\": 3, \"copies\": 1}, {\"id\": \"R07\", \"title\": \"Xote da Feira — digital\", \"format\": \"digital\", \"year\": 2020, \"checksum\": true, \"metadataFields\": 7, \"copies\": 2}, {\"id\": \"R08\", \"title\": \"Modinha da Varanda — vinil\", \"format\": \"vinyl\", \"year\": 1948, \"checksum\": false, \"metadataFields\": 6, \"copies\": 2}]}";
fn format_risk(f: &str) -> f64 { match f { "reel" => 30.0, "cassette" => 24.0, "vinyl" => 14.0, "digital" => 4.0, _ => 18.0 } }
pub fn risk_score(format: &str, year: f64, checksum: bool, metadata_fields: f64, copies: f64) -> f64 {
    let age = ((2026.0 - year) / 4.0).clamp(0.0, 22.0);
    let meta = (8.0 - metadata_fields.clamp(0.0, 8.0)) * 3.0;
    let copies_risk = if copies <= 1.0 { 18.0 } else if copies == 2.0 { 8.0 } else { 0.0 };
    let checksum_risk = if checksum { 0.0 } else { 12.0 };
    (format_risk(format) + age + meta + copies_risk + checksum_risk).clamp(0.0, 100.0)
}
pub fn grade(risk: f64) -> &'static str { if risk >= 70.0 { "urgent" } else if risk >= 45.0 { "watch" } else { "stable" } }
pub fn audit(input: &Value) -> Result<Value, String> {
    let raw = if let Some(a) = input.as_arr() { a.clone() }
        else if let Some(a) = input.get("records").and_then(|v| v.as_arr()) { a.clone() }
        else { return Err("provide a non-empty records array".into()) };
    if raw.is_empty() { return Err("provide a non-empty records array".into()); }
    let mut audited = Vec::new(); let mut formats = BTreeSet::new();
    let (mut urgent, mut no_checksum, mut single, mut comp_sum, mut risk_sum) = (0, 0, 0, 0.0, 0.0);
    for (i, r) in raw.iter().enumerate() {
        let title = r.get("title").and_then(|v| v.as_str()).filter(|t| !t.trim().is_empty())
            .ok_or(format!("record {i} needs title"))?.to_string();
        let format = r.get("format").and_then(|v| v.as_str()).unwrap_or("digital").to_string();
        let year = r.get("year").and_then(|v| v.as_num()).ok_or(format!("record {i} needs year"))?;
        if !(1800.0..=2100.0).contains(&year) { return Err(format!("record {i} year out of range")); }
        let checksum = r.get("checksum").map(|v| v.as_bool()).unwrap_or(false);
        let fields = r.get("metadataFields").and_then(|v| v.as_num()).unwrap_or(0.0).clamp(0.0, 8.0);
        let copies = r.get("copies").and_then(|v| v.as_num()).unwrap_or(1.0).max(0.0);
        let risk = (risk_score(&format, year, checksum, fields, copies) * 10.0).round() / 10.0;
        let completeness = (fields / 8.0 * 1000.0).round() / 10.0;
        let mut actions = Vec::new();
        if copies <= 1.0 { actions.push(s("make a second copy")); single += 1; }
        if !checksum { actions.push(s("record a checksum")); no_checksum += 1; }
        if fields < 8.0 { actions.push(s("complete the metadata")); }
        if format == "reel" || format == "cassette" { actions.push(s("plan digitization")); }
        if grade(risk) == "urgent" { urgent += 1; }
        comp_sum += completeness; risk_sum += risk; formats.insert(format.clone());
        audited.push(obj(vec![
            ("id", s(r.get("id").and_then(|v| v.as_str()).unwrap_or(""))),
            ("title", s(&title)), ("format", s(&format)), ("year", n(year)),
            ("checksum", Value::Bool(checksum)), ("metadataFields", n(fields)), ("copies", n(copies)),
            ("completenessPct", n(completeness)), ("risk", n(risk)), ("grade", s(grade(risk))),
            ("actions", Value::Arr(actions)),
        ]));
    }
    audited.sort_by(|x, y| y.get("risk").and_then(|v| v.as_num()).unwrap_or(0.0)
        .partial_cmp(&x.get("risk").and_then(|v| v.as_num()).unwrap_or(0.0)).unwrap());
    let total = audited.len() as f64;
    let items: Vec<Value> = audited.iter().map(|r| obj(vec![
        ("name", s(r.get("title").and_then(|v| v.as_str()).unwrap_or(""))),
        ("detail", s(&format!("{} · {} · {}", r.get("format").and_then(|v| v.as_str()).unwrap_or(""),
            r.get("year").and_then(|v| v.as_num()).unwrap_or(0.0) as i64,
            r.get("grade").and_then(|v| v.as_str()).unwrap_or("")))),
        ("score", n(r.get("risk").and_then(|v| v.as_num()).unwrap_or(0.0))),
    ])).collect();
    Ok(obj(vec![
        ("agente", s("ara1327")), ("referenceDate", s("2026-12-17")),
        ("summary", obj(vec![("records", n(total)), ("urgent", n(urgent as f64)),
            ("avgCompletenessPct", n(comp_sum / total)), ("avgRisk", n(risk_sum / total)),
            ("withoutChecksum", n(no_checksum as f64)), ("singleCopy", n(single as f64))])),
        ("items", Value::Arr(items)), ("records", Value::Arr(audited)),
        ("formats", Value::Arr(formats.iter().map(|f| s(f)).collect())),
        ("input", input.clone()),
    ]))
}
pub fn demo() -> Value { audit(&parse(DEMO_JSON).expect("demo json")).expect("demo audit") }
pub fn chart_svg() -> String {
    let d = demo(); let items = d.get("items").and_then(|v| v.as_arr()).cloned().unwrap_or_default();
    let height = 80 + items.len() * 44; let mut rows = String::new();
    for (i, it) in items.iter().enumerate() {
        let y = 56 + i * 44; let score = it.get("score").and_then(|v| v.as_num()).unwrap_or(0.0);
        rows.push_str(&format!("<text x=\"24\" y=\"{}\" fill=\"#f5f0e8\" font-family=\"sans-serif\" font-size=\"14\">{}</text><rect x=\"24\" y=\"{}\" width=\"540\" height=\"12\" rx=\"6\" fill=\"#ffffff22\"/><rect x=\"24\" y=\"{}\" width=\"{}\" height=\"12\" rx=\"6\" fill=\"#3ddc97\"/><text x=\"580\" y=\"{}\" fill=\"#3ddc97\" font-family=\"sans-serif\" font-size=\"14\">{}</text>\n",
            y + 16, it.get("name").and_then(|v| v.as_str()).unwrap_or(""), y + 22, y + 22, (score * 5.4).round() as i64, y + 34, score));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 {height}\"><rect width=\"640\" height=\"{height}\" fill=\"#04140d\"/><text x=\"24\" y=\"36\" fill=\"#3ddc97\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\">ARA 1327 · preservation risk</text>\n{rows}</svg>\n")
}
