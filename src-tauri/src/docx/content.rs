//! Kiểm NỘI DUNG hợp đồng (không cần AI, chạy trên máy, kết quả cố định) — bổ sung cho soát định dạng / chính tả.
//!
//! Mỗi kết quả có mức `red` (sai rõ ràng: tiền bằng chữ lệch bằng số, cộng sai, ngày không có thật…), `yellow` (nên xem lại:
//! phạt vượt mức luật cho phép, dẫn chiếu tới điều không có, thiếu điều khoản quan trọng…) hoặc `note` (để ý). Chữ hiển thị
//! nằm ở locale `review.ck.<kind>` phía giao diện (song ngữ) — Rust chỉ trả mã + tham số.

use super::appendix::vnd;
use super::text::{PText, ParaRef};
use super::xlsx::{col_of, parse_num, percent_in, Col};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use unicode_normalization::UnicodeNormalization;

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub id: String,
    /// `red` | `yellow` | `note`.
    pub level: &'static str,
    /// Mã loại → khoá locale `review.ck.<kind>`.
    pub kind: &'static str,
    pub args: BTreeMap<String, String>,
    /// Đoạn liên quan (None = cả văn bản, vd. thiếu điều khoản).
    pub para: Option<usize>,
    /// Vị trí ký tự (char) trong đoạn; đổi sang UTF-16 ở `report`.
    pub start: usize,
    pub end: usize,
}

struct Out(Vec<Check>);

impl Out {
    fn add(&mut self, level: &'static str, kind: &'static str, para: Option<usize>, range: (usize, usize), args: &[(&str, String)]) {
        let id = format!("ck-{kind}-{}-{}-{}", para.map(|p| p as i64).unwrap_or(-1), range.0, self.0.len());
        let args = args.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        self.0.push(Check { id, level, kind, args, para, start: range.0, end: range.1 });
    }
}

/// Chạy mọi phép kiểm. `texts[i]` là chữ của đoạn `paras[i]`.
pub fn check(paras: &[ParaRef], texts: &[PText]) -> Vec<Check> {
    let lines: Vec<String> = texts.iter().map(|t| t.chars.iter().collect::<String>().nfc().collect()).collect();
    // NFC có thể đổi số ký tự → chỉ dùng chữ đã chuẩn hoá khi số ký tự không đổi, không thì dùng nguyên bản.
    let lines: Vec<String> = lines
        .into_iter()
        .zip(texts)
        .map(|(n, t)| if n.chars().count() == t.chars.len() { n } else { t.chars.iter().collect() })
        .collect();
    let mut out = Out(vec![]);
    money_words(&lines, &mut out);
    dates(&lines, &mut out);
    penalties(&lines, &mut out);
    references(paras, &lines, &mut out);
    contract_numbers(&lines, &mut out);
    tables(paras, &lines, &mut out);
    missing_clauses(&lines, &mut out);
    let rank = |l: &str| match l {
        "red" => 0,
        "yellow" => 1,
        _ => 2,
    };
    out.0.sort_by(|a, b| rank(a.level).cmp(&rank(b.level)).then(a.para.unwrap_or(usize::MAX).cmp(&b.para.unwrap_or(usize::MAX))));
    out.0
}

/* ───────────────────────── tiện ích chữ ───────────────────────── */

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// Tìm `pat` (chữ thường) trong `hay` (mảng ký tự đã hạ chữ thường) từ vị trí `from` → chỉ số ký tự.
fn find_from(hay: &[char], pat: &str, from: usize) -> Option<usize> {
    let p: Vec<char> = pat.chars().collect();
    if p.is_empty() || hay.len() < p.len() {
        return None;
    }
    (from..=hay.len() - p.len()).find(|&i| hay[i..i + p.len()] == p[..])
}

/// Các con số trong dòng: (bắt đầu, kết thúc, chuỗi gốc). Số bắt đầu bằng chữ số, gồm chữ số và dấu . , (nhóm nghìn / thập phân).
fn numbers(cs: &[char]) -> Vec<(usize, usize, String)> {
    let mut v = vec![];
    let mut i = 0;
    while i < cs.len() {
        if cs[i].is_ascii_digit() && (i == 0 || !(cs[i - 1].is_alphanumeric())) {
            let s = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || ((cs[i] == '.' || cs[i] == ',') && i + 1 < cs.len() && cs[i + 1].is_ascii_digit())) {
                i += 1;
            }
            v.push((s, i, cs[s..i].iter().collect()));
        } else {
            i += 1;
        }
    }
    v
}

/* ───────────────────────── tiền bằng chữ ───────────────────────── */

/// Đọc số tiền viết bằng chữ tiếng Việt → (giá trị, số ký tự đã đọc tính từ đầu `cs`). Dừng ở từ không phải số.
pub(crate) fn parse_words(cs: &[char]) -> Option<(u64, usize)> {
    let (mut result, mut acc, mut cur, mut last): (u64, u64, u64, u64) = (0, 0, 0, 0);
    let mut seen = 0;
    let mut end = 0;
    let mut i = 0;
    while i < cs.len() {
        // bỏ khoảng trắng / dấu phẩy / gạch nối giữa các từ
        if cs[i].is_whitespace() || matches!(cs[i], ',' | '-' | '–') {
            i += 1;
            continue;
        }
        let s = i;
        while i < cs.len() && cs[i].is_alphabetic() {
            i += 1;
        }
        if s == i {
            break;
        }
        let w = lower(&cs[s..i].iter().collect::<String>());
        let digit = match w.as_str() {
            "không" => Some(0),
            "một" | "mốt" => Some(1),
            "hai" => Some(2),
            "ba" => Some(3),
            "bốn" | "tư" => Some(4),
            "năm" | "lăm" | "nhăm" => Some(5),
            "sáu" => Some(6),
            "bảy" | "bẩy" => Some(7),
            "tám" => Some(8),
            "chín" => Some(9),
            _ => None,
        };
        if let Some(d) = digit {
            cur += d;
            last = d;
        } else {
            match w.as_str() {
                "mười" => {
                    cur += 10;
                    last = 0;
                }
                "mươi" => {
                    cur += last * 9;
                    last = 0;
                }
                "trăm" => {
                    cur *= 100;
                    last = 0;
                }
                "linh" | "lẻ" => {}
                "nghìn" | "ngàn" => {
                    acc += cur.max(if seen == 0 { 1 } else { 0 }) * 1_000;
                    cur = 0;
                    last = 0;
                }
                "triệu" => {
                    acc = (acc + cur) * 1_000_000;
                    cur = 0;
                    last = 0;
                }
                "tỷ" | "tỉ" => {
                    result = (result + acc + cur) * 1_000_000_000;
                    acc = 0;
                    cur = 0;
                    last = 0;
                }
                _ => break,
            }
        }
        seen += 1;
        end = i;
    }
    if seen < 2 {
        return None;
    }
    Some((result + acc + cur, end))
}

/// "… 1.234.000 đồng (Bằng chữ: Một triệu hai trăm ba mươi tư nghìn đồng)" → số và chữ phải khớp.
fn money_words(lines: &[String], out: &mut Out) {
    for (pi, line) in lines.iter().enumerate() {
        let cs = chars(line);
        let lo: Vec<char> = lower(line).chars().collect();
        if lo.len() != cs.len() {
            continue;
        }
        let mut from = 0;
        while let Some(at) = find_from(&lo, "bằng chữ", from) {
            from = at + 8;
            let mut w = from;
            while w < cs.len() && (cs[w].is_whitespace() || matches!(cs[w], ':' | '"' | '“' | '(')) {
                w += 1;
            }
            let Some((val, used)) = parse_words(&cs[w..]) else { continue };
            // số tiền: số cuối cùng (≥ 1.000) đứng trước "bằng chữ" trong đoạn này, không có thì ở đoạn có chữ gần nhất phía trên
            let pick = |cs: &[char], upto: usize| {
                numbers(&cs[..upto]).into_iter().rev().find_map(|(_, _, t)| parse_num(&t).filter(|v| *v >= 1000.0 && v.fract() == 0.0))
            };
            let num = pick(&cs, at).or_else(|| {
                (0..pi).rev().map(|j| &lines[j]).find(|l| !l.trim().is_empty()).and_then(|l| {
                    let c = chars(l);
                    pick(&c, c.len())
                })
            });
            let Some(num) = num else { continue };
            if num as u64 != val {
                let written: String = cs[w..w + used].iter().collect();
                out.add("red", "words", Some(pi), (w, w + used), &[
                    ("num", vnd(num as i64)),
                    ("written", written.trim().to_string()),
                    ("parsed", vnd(val as i64)),
                ]);
            }
        }
    }
}

/* ───────────────────────── ngày tháng ───────────────────────── */

fn days_in(m: u32, y: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn bad_date(d: u32, m: u32, y: u32) -> bool {
    (1900..=2100).contains(&y) && (m == 0 || m > 12 || d == 0 || d > days_in(m, y))
}

/// Ngày không có thật: "ngày 31 tháng 02 năm 2026", "30/02/2026", "15/13/2026".
fn dates(lines: &[String], out: &mut Out) {
    for (pi, line) in lines.iter().enumerate() {
        let cs = chars(line);
        let lo: Vec<char> = lower(line).chars().collect();
        if lo.len() != cs.len() {
            continue;
        }
        // dạng "ngày D tháng M năm Y"
        let mut from = 0;
        while let Some(at) = find_from(&lo, "ngày", from) {
            from = at + 4;
            let rest: String = lo[from..].iter().take(40).collect();
            let toks: Vec<&str> = rest.split_whitespace().take(5).collect();
            if toks.len() == 5 && toks[1] == "tháng" && toks[3] == "năm" {
                let num = |s: &str| s.trim_matches(|c: char| !c.is_ascii_digit()).parse::<u32>().ok();
                if let (Some(d), Some(m), Some(y)) = (num(toks[0]), num(toks[2]), num(toks[4])) {
                    if bad_date(d, m, y) {
                        let len = 4 + rest.find(toks[4]).map(|p| rest[..p].chars().count() + toks[4].chars().count()).unwrap_or(0);
                        let text: String = cs[at..(at + len).min(cs.len())].iter().collect();
                        out.add("red", "date", Some(pi), (at, (at + len).min(cs.len())), &[("date", text.trim().to_string())]);
                    }
                }
            }
        }
        // dạng D/M/YYYY hoặc D-M-YYYY
        let mut i = 0;
        while i < cs.len() {
            if !cs[i].is_ascii_digit() || (i > 0 && (cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], '/' | '-' | '.'))) {
                i += 1;
                continue;
            }
            let s = i;
            let mut parts = vec![];
            let mut sep = None;
            let mut j = i;
            loop {
                let ps = j;
                while j < cs.len() && cs[j].is_ascii_digit() {
                    j += 1;
                }
                parts.push(cs[ps..j].iter().collect::<String>());
                if parts.len() == 3 || j >= cs.len() || !matches!(cs[j], '/' | '-') || sep.is_some_and(|x| x != cs[j]) {
                    break;
                }
                sep = Some(cs[j]);
                j += 1;
                if j >= cs.len() || !cs[j].is_ascii_digit() {
                    break;
                }
            }
            let tail_ok = j >= cs.len() || !(cs[j].is_alphanumeric() || matches!(cs[j], '/' | '-'));
            if parts.len() == 3 && tail_ok && parts[0].len() <= 2 && parts[1].len() <= 2 && parts[2].len() == 4 {
                let (d, m, y) = (parts[0].parse().unwrap_or(0), parts[1].parse().unwrap_or(0), parts[2].parse().unwrap_or(0));
                if bad_date(d, m, y) {
                    out.add("red", "date", Some(pi), (s, j), &[("date", cs[s..j].iter().collect())]);
                }
            }
            i = j.max(i + 1);
        }
    }
}

/* ───────────────────────── mức phạt ───────────────────────── */

/// Phạt vi phạm theo % — Luật Thương mại 2005 Điều 301: tối đa 8% giá trị phần nghĩa vụ vi phạm; hợp đồng xây dựng
/// (Luật Xây dựng 2014 Điều 146) tối đa 12% với công trình vốn nhà nước. > 12% → đỏ, (8, 12] → vàng.
fn penalties(lines: &[String], out: &mut Out) {
    const SKIP: &[&str] = &["lãi", "tạm ứng", "vat", "gtgt", "thuế", "bảo lãnh", "bảo hành", "giảm giá", "chiết khấu", "đặt cọc"];
    for (pi, line) in lines.iter().enumerate() {
        let cs = chars(line);
        let lo = lower(line);
        let lc: Vec<char> = lo.chars().collect();
        if lc.len() != cs.len() || !lo.contains("phạt") {
            continue;
        }
        for (k, c) in cs.iter().enumerate() {
            if *c != '%' {
                continue;
            }
            // câu chứa dấu %: từ dấu ; hoặc ". " gần nhất phía trước tới phía sau
            let s = (0..k).rev().find(|&j| cs[j] == ';' || (cs[j] == '.' && cs.get(j + 1).is_some_and(|c| c.is_whitespace()))).map(|j| j + 1).unwrap_or(0);
            let e = (k..cs.len()).find(|&j| cs[j] == ';' || (cs[j] == '.' && cs.get(j + 1).is_none_or(|c| c.is_whitespace()))).unwrap_or(cs.len());
            let sent: String = lc[s..e].iter().collect();
            if !sent.contains("phạt") || SKIP.iter().any(|w| sent.contains(w)) {
                continue;
            }
            let head: String = cs[s..k].iter().collect();
            let Some(pct) = percent_in(&format!("{head}%")) else { continue };
            // "0,1%/ngày" — mức theo ngày không so với trần tổng
            let after: String = lc[k + 1..(k + 8).min(lc.len())].iter().collect();
            if after.trim_start().starts_with('/') || after.contains("mỗi") {
                continue;
            }
            if pct > 8.0 {
                let ns = (s..k).rev().take_while(|&j| cs[j].is_ascii_digit() || matches!(cs[j], '.' | ',' | ' ')).last().unwrap_or(k);
                let level = if pct > 12.0 { "red" } else { "yellow" };
                out.add(level, "penalty", Some(pi), (ns, k + 1), &[("pct", fmt_pct(pct))]);
            }
        }
    }
}

fn fmt_pct(v: f64) -> String {
    let s = format!("{}", (v * 100.0).round() / 100.0);
    s.replace('.', ",")
}

/* ───────────────────────── dẫn chiếu điều ───────────────────────── */

/// "Điều N" ở đầu đoạn (ngoài bảng) = tiêu đề điều.
fn article_no(line: &str) -> Option<u32> {
    let t = line.trim_start();
    let rest = t.strip_prefix("Điều ").or_else(|| t.strip_prefix("ĐIỀU "))?;
    let n: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let after = rest[n.len()..].chars().next();
    if n.is_empty() || !after.is_none_or(|c| matches!(c, '.' | ':' | ' ' | '\t' | '-' | '–')) {
        return None;
    }
    n.parse().ok()
}

/// "theo Điều 9" mà hợp đồng không có Điều 9 (bỏ qua dẫn chiếu tới luật, nghị định, hợp đồng khác).
fn references(paras: &[ParaRef], lines: &[String], out: &mut Out) {
    let heads: HashSet<u32> = paras.iter().zip(lines).filter(|(p, _)| !p.in_tbl).filter_map(|(_, l)| article_no(l)).collect();
    if heads.len() < 3 {
        return;
    }
    let max = *heads.iter().max().unwrap_or(&0);
    const LAW: &[&str] = &["luật", "nghị định", "thông tư", "quyết định", "hiến pháp", "pháp lệnh", "nghị quyết", "công văn", "hợp đồng số", "hợp đồng gốc", "/nđ", "/tt", "/qđ", "/qh", "nđ-cp", "tt-"];
    for (pi, line) in lines.iter().enumerate() {
        let cs = chars(line);
        let lc: Vec<char> = lower(line).chars().collect();
        if lc.len() != cs.len() {
            continue;
        }
        let head_at = if article_no(line).is_some() { line.len() - line.trim_start().len() } else { usize::MAX };
        let mut from = 0;
        while let Some(at) = find_from(&lc, "điều ", from) {
            from = at + 5;
            if at == head_at || (at > 0 && lc[at - 1].is_alphabetic()) {
                continue;
            }
            let n: String = cs[from..].iter().take_while(|c| c.is_ascii_digit()).collect();
            let Ok(no) = n.parse::<u32>() else { continue };
            let ctx_end = (from + n.len() + 70).min(lc.len());
            let after: String = lc[from + n.len()..ctx_end].iter().collect();
            // chỉ xét phần trước dấu chấm câu đầu tiên — phần sau là câu khác
            let after = after.split(['.', ';', '(']).next().unwrap_or("");
            let before: String = lc[at.saturating_sub(25)..at].iter().collect();
            if LAW.iter().any(|w| after.contains(w)) || before.contains("luật") || before.contains("nghị định") {
                continue;
            }
            if !heads.contains(&no) {
                out.add("yellow", "ref", Some(pi), (at, from + n.len()), &[("n", no.to_string()), ("max", max.to_string())]);
            }
        }
    }
}

/* ───────────────────────── số hợp đồng ───────────────────────── */

fn token_after(cs: &[char], from: usize) -> Option<(usize, usize, String)> {
    let mut s = from;
    while s < cs.len() && (cs[s].is_whitespace() || cs[s] == ':') {
        s += 1;
    }
    let mut e = s;
    while e < cs.len() && !cs[e].is_whitespace() && !matches!(cs[e], ',' | ';' | ')' | '(' | '"' | '”') {
        e += 1;
    }
    let mut t: String = cs[s..e].iter().collect();
    while t.ends_with(['.', ':']) {
        t.pop();
        e -= 1;
    }
    (t.contains('/') && t.chars().any(|c| c.is_ascii_digit())).then_some((s, e, t))
}

/// Số hợp đồng ở đầu văn bản ("Số: 12/2026/HĐMB") khác số ghi trong thân ("Hợp đồng số 21/2026/HĐMB").
fn contract_numbers(lines: &[String], out: &mut Out) {
    let head = lines.iter().take(20).find_map(|l| {
        let cs = chars(l.trim_start());
        let lc: Vec<char> = lower(&cs.iter().collect::<String>()).chars().collect();
        (lc.starts_with(&['s', 'ố']) && lc.len() == cs.len()).then(|| token_after(&cs, 2)).flatten()
    });
    let Some((_, _, head)) = head else { return };
    let norm = |s: &str| lower(s).replace(' ', "");
    let mut seen = HashSet::new();
    for (pi, line) in lines.iter().enumerate() {
        let cs = chars(line);
        let lc: Vec<char> = lower(line).chars().collect();
        if lc.len() != cs.len() || lower(line).trim_start().starts_with("căn cứ") {
            continue;
        }
        let mut from = 0;
        while let Some(at) = find_from(&lc, "hợp đồng số", from) {
            from = at + 11;
            let before: String = lc[at.saturating_sub(12)..at].iter().collect();
            if before.contains("căn cứ") || before.contains("theo") || before.contains("phụ lục") {
                continue;
            }
            if let Some((s, e, t)) = token_after(&cs, from) {
                if norm(&t) != norm(&head) && seen.insert(norm(&t)) {
                    out.add("yellow", "number", Some(pi), (s, e), &[("head", head.clone()), ("other", t)]);
                }
            }
        }
    }
}

/* ───────────────────────── bảng tiền ───────────────────────── */

struct CellT {
    text: String,
    para: usize,
}

/// Bảng hàng hoá / khối lượng: KL × đơn giá = thành tiền; dòng cộng = tổng các dòng; VAT = tổng × %; tổng sau thuế.
fn tables(paras: &[ParaRef], lines: &[String], out: &mut Out) {
    // gom chữ từng ô theo bảng ngoài cùng
    let mut grids: Vec<(Vec<usize>, BTreeMap<(usize, usize), CellT>)> = vec![];
    for (pi, p) in paras.iter().enumerate() {
        let Some(t) = &p.tbl else { continue };
        let g = match grids.iter_mut().position(|(k, _)| *k == t.tbl) {
            Some(i) => &mut grids[i].1,
            None => {
                grids.push((t.tbl.clone(), BTreeMap::new()));
                &mut grids.last_mut().unwrap().1
            }
        };
        let c = g.entry((t.row, t.cell)).or_insert(CellT { text: String::new(), para: pi });
        if !c.text.is_empty() {
            c.text.push(' ');
        }
        c.text.push_str(lines[pi].trim());
    }
    for (_, g) in &grids {
        let nrows = g.keys().map(|k| k.0).max().map(|x| x + 1).unwrap_or(0);
        let row = |r: usize| g.range((r, 0)..(r + 1, 0)).map(|(k, v)| (k.1, v)).collect::<Vec<_>>();
        // dòng tiêu đề trong 6 dòng đầu: có KL, đơn giá, thành tiền
        let mut head = None;
        for r in 0..nrows.min(6) {
            let cols: Vec<(Col, usize)> = row(r).iter().filter_map(|(c, v)| col_of(&v.text).map(|k| (k, *c))).collect();
            let at = |k: Col| cols.iter().find(|(x, _)| *x == k).map(|(_, c)| *c);
            if let (Some(q), Some(p), Some(a)) = (at(Col::Qty), at(Col::Price), at(Col::Amount)) {
                head = Some((r, q, p, a, at(Col::Name).unwrap_or(q.min(p).min(a).saturating_sub(1))));
                break;
            }
        }
        let Some((hr, qc, pc, ac, nc)) = head else { continue };
        let (mut all, mut group, mut subtotals) = (0i64, 0i64, 0i64);
        let mut items = 0;
        let mut base: Option<i64> = None;
        let mut vat: Option<i64> = None;
        for r in hr + 1..nrows {
            let cells = row(r);
            let get = |c: usize| cells.iter().find(|(k, _)| *k == c).map(|(_, v)| *v);
            let num = |c: usize| get(c).and_then(|v| parse_num(&v.text));
            let lead = lower(&cells.iter().filter(|(k, _)| *k <= nc.max(1)).map(|(_, v)| v.text.as_str()).collect::<Vec<_>>().join(" "));
            let lead = lead.trim();
            let whole = lower(&cells.iter().map(|(_, v)| v.text.as_str()).collect::<Vec<_>>().join(" "));
            let is_sum = lead.starts_with("tổng") || lead.starts_with("cộng") || whole.trim_start().starts_with("tổng") || whole.trim_start().starts_with("cộng");
            // dòng thuế: có % và không phải dòng "Tổng cộng (đã gồm thuế VAT)"
            let is_vat = !is_sum && (whole.contains("vat") || whole.contains("gtgt") || lead.starts_with("thuế")) && whole.contains('%');
            // dòng tổng / thuế thường gộp ô (chỉ số ô ≠ cột) → lấy ô có số cuối cùng của dòng; dòng hàng thì theo cột
            let (amount_cell, amount) = if is_vat || is_sum {
                cells
                    .iter()
                    .rev()
                    .find_map(|(_, v)| parse_num(&v.text).filter(|_| !v.text.contains('%')).map(|n| (Some(*v), Some(n.round() as i64))))
                    .unwrap_or((None, None))
            } else {
                (get(ac), num(ac).map(|v| v.round() as i64))
            };
            if is_vat {
                let (Some(a), Some(cell)) = (amount, amount_cell) else { continue };
                let Some(pct) = percent_in(&whole) else { continue };
                let b = base.unwrap_or(all);
                let calc = (b as f64 * pct / 100.0).round() as i64;
                if (calc - a).abs() > 1 {
                    let len = lines[cell.para].chars().count();
                    out.add("red", "vat", Some(cell.para), (0, len), &[("pct", fmt_pct(pct)), ("base", vnd(b)), ("calc", vnd(calc)), ("written", vnd(a))]);
                }
                vat = Some(a);
                continue;
            }
            if is_sum {
                let (Some(a), Some(cell)) = (amount, amount_cell) else { continue };
                let len = lines[cell.para].chars().count();
                if let Some(v) = vat {
                    let calc = base.unwrap_or(all) + v;
                    if (calc - a).abs() > 1 {
                        out.add("red", "grand", Some(cell.para), (0, len), &[("calc", vnd(calc)), ("written", vnd(a))]);
                    }
                    continue;
                }
                // dòng cộng nhóm hoặc dòng tổng: khớp tổng nhóm / tổng mọi dòng / tổng các dòng cộng nhóm đều được
                let ok = [group, all, subtotals].iter().any(|c| (c - a).abs() <= 1);
                if !ok && items >= 2 {
                    out.add("red", "sum", Some(cell.para), (0, len), &[("calc", vnd(all)), ("written", vnd(a))]);
                }
                if (group - a).abs() <= 1 && (all - a).abs() > 1 {
                    subtotals += a;
                    group = 0;
                } else {
                    base = Some(a);
                }
                continue;
            }
            let (Some(q), Some(p), Some(a), Some(cell)) = (num(qc), num(pc), amount, amount_cell) else { continue };
            let calc = (q * p).round() as i64;
            if (calc - a).abs() > 1 {
                let len = lines[cell.para].chars().count();
                let tt = get(0).map(|v| v.text.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| (r - hr).to_string());
                out.add("red", "row", Some(cell.para), (0, len), &[
                    ("row", tt),
                    ("qty", get(qc).map(|v| v.text.trim().to_string()).unwrap_or_default()),
                    ("price", get(pc).map(|v| v.text.trim().to_string()).unwrap_or_default()),
                    ("calc", vnd(calc)),
                    ("written", vnd(a)),
                ]);
            }
            all += a;
            group += a;
            items += 1;
        }
    }
}

/* ───────────────────────── điều khoản thiếu ───────────────────────── */

/// Hợp đồng (không phải phụ lục) thiếu các điều khoản hay có. Chỉ xét khi văn bản trông như hợp đồng.
fn missing_clauses(lines: &[String], out: &mut Out) {
    let top = lower(&lines.iter().take(25).cloned().collect::<Vec<_>>().join("\n"));
    let all = lower(&lines.join("\n"));
    let parties = ["bên a", "bên mua", "bên bán", "bên giao", "bên nhận", "bên thuê", "bên cho thuê"];
    if !top.contains("hợp đồng") || top.contains("phụ lục") || !parties.iter().any(|p| all.contains(p)) {
        return;
    }
    let rules: [(&str, &[&str], &'static str); 6] = [
        ("payment", &["thanh toán"], "yellow"),
        ("dispute", &["tranh chấp"], "yellow"),
        ("penalty", &["phạt", "bồi thường"], "yellow"),
        ("force", &["bất khả kháng"], "note"),
        ("effect", &["hiệu lực"], "note"),
        ("accept", &["nghiệm thu", "bàn giao", "giao nhận"], "note"),
    ];
    for (code, words, level) in rules {
        if !words.iter().any(|w| all.contains(w)) {
            out.add(level, "missing", None, (0, 0), &[("clause", code.to_string())]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(lines: &[&str]) -> Vec<Check> {
        let paras: Vec<ParaRef> = lines.iter().map(|_| ParaRef { path: vec![], in_tbl: false, tbl: None }).collect();
        let texts: Vec<PText> = lines.iter().map(|l| PText { chars: l.chars().collect(), locs: vec![] }).collect();
        check(&paras, &texts)
    }

    fn kinds(v: &[Check]) -> Vec<&'static str> {
        v.iter().map(|c| c.kind).collect()
    }

    #[test]
    fn words_parse() {
        let p = |s: &str| parse_words(&s.chars().collect::<Vec<_>>()).map(|x| x.0);
        assert_eq!(p("Một triệu hai trăm ba mươi tư nghìn đồng"), Some(1_234_000));
        assert_eq!(p("Hai tỷ, ba trăm linh năm triệu, không trăm mười lăm nghìn đồng chẵn"), Some(2_305_015_000));
        assert_eq!(p("Mười tám triệu hai trăm bảy mươi bảy nghìn đồng"), Some(18_277_000));
        assert_eq!(p("Năm mươi mốt nghìn, sáu trăm lẻ tư đồng"), Some(51_604));
        assert_eq!(p("Một nghìn tỷ đồng"), Some(1_000_000_000_000));
        // khớp với money_words của phần Tạo phụ lục
        for n in [0i64, 15, 105, 1_000_001, 2_069_999, 987_654_321, 12_000_500_000] {
            let w = super::super::appendix::money_words(n);
            if n >= 100 {
                assert_eq!(p(&w), Some(n as u64), "{w}");
            }
        }
    }

    #[test]
    fn money_mismatch() {
        let v = run(&["Giá trị hợp đồng: 1.234.000 đồng (Bằng chữ: Một triệu hai trăm ba mươi tư nghìn đồng)."]);
        assert!(v.is_empty(), "{v:?}");
        let v = run(&["Giá trị hợp đồng: 1.243.000 đồng (Bằng chữ: Một triệu hai trăm ba mươi tư nghìn đồng)."]);
        assert_eq!(kinds(&v), ["words"]);
        assert_eq!(v[0].args["parsed"], "1.234.000");
        // số ở dòng trên
        let v = run(&["Tổng cộng: 5.000.000 đồng", "Bằng chữ: Năm triệu đồng chẵn."]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn bad_dates() {
        let v = run(&["Hôm nay, ngày 30 tháng 02 năm 2026, tại Hà Nội", "Hạn chót 31/04/2026, bàn giao 29/02/2028."]);
        assert_eq!(kinds(&v), ["date", "date"]);
        assert_eq!(v[1].args["date"], "31/04/2026");
    }

    #[test]
    fn penalty_cap() {
        let v = run(&["Bên vi phạm phải chịu phạt 10% giá trị phần nghĩa vụ vi phạm."]);
        assert_eq!(kinds(&v), ["penalty"]);
        assert_eq!(v[0].level, "yellow");
        let v = run(&["Mức phạt vi phạm là 15% giá trị hợp đồng; lãi suất chậm trả 20%/năm."]);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].level, "red");
        assert!(run(&["Phạt 0,1%/ngày chậm, tối đa 8% giá trị hợp đồng."]).is_empty());
        assert!(run(&["Thuế VAT 10%. Bên B chịu phạt theo quy định."]).is_empty());
    }

    #[test]
    fn dangling_reference() {
        let v = run(&[
            "Điều 1. Nội dung",
            "Thực hiện theo Điều 2 và Điều 7 của hợp đồng này; Điều 301 Luật Thương mại 2005.",
            "Điều 2. Giá trị",
            "Điều 3. Thanh toán",
        ]);
        assert_eq!(kinds(&v), ["ref"]);
        assert_eq!(v[0].args["n"], "7");
    }

    #[test]
    fn number_mismatch() {
        let v = run(&["Số: 12/2026/HĐMB", "Căn cứ Hợp đồng số 01/2025/HĐKT", "Hai bên thống nhất ký Hợp đồng số 21/2026/HĐMB như sau."]);
        assert_eq!(kinds(&v), ["number"]);
        assert_eq!(v[0].args["other"], "21/2026/HĐMB");
    }

    #[test]
    fn missing() {
        let v = run(&["HỢP ĐỒNG MUA BÁN", "BÊN A: Công ty X", "BÊN B: Công ty Y", "Điều 1. Hàng hoá", "Điều 2. Thanh toán"]);
        let mut cl: Vec<String> = v.iter().filter(|c| c.kind == "missing").map(|c| c.args["clause"].clone()).collect();
        cl.sort();
        assert_eq!(cl, ["accept", "dispute", "effect", "force", "penalty"]);
        assert!(run(&["PHỤ LỤC 01", "HỢP ĐỒNG SỐ 1/2026", "BÊN A: X"]).iter().all(|c| c.kind != "missing"));
    }

    fn table(rows: &[&[&str]]) -> Vec<Check> {
        use super::super::text::TblPos;
        let mut paras = vec![];
        let mut texts = vec![];
        for (r, row) in rows.iter().enumerate() {
            for (c, t) in row.iter().enumerate() {
                paras.push(ParaRef { path: vec![], in_tbl: true, tbl: Some(TblPos { tbl: vec![1], row: r, cell: c }) });
                texts.push(PText { chars: t.chars().collect(), locs: vec![] });
            }
        }
        check(&paras, &texts)
    }

    #[test]
    fn table_math() {
        let ok = table(&[
            &["TT", "Nội dung", "ĐVT", "Số lượng", "Đơn giá", "Thành tiền"],
            &["1", "Máy in", "cái", "2", "1.500.000", "3.000.000"],
            &["2", "Mực", "hộp", "3", "250.000", "750.000"],
            &["", "Tổng cộng", "", "", "", "3.750.000"],
            &["", "Thuế VAT 8%", "", "", "", "300.000"],
            &["", "Tổng cộng sau thuế", "", "", "", "4.050.000"],
        ]);
        assert!(ok.is_empty(), "{ok:?}");
        let bad = table(&[
            &["TT", "Nội dung", "ĐVT", "Số lượng", "Đơn giá", "Thành tiền"],
            &["1", "Máy in", "cái", "2", "1.500.000", "3.500.000"],
            &["2", "Mực", "hộp", "3", "250.000", "750.000"],
            &["", "Tổng cộng", "", "", "", "4.000.000"],
            &["", "Thuế VAT 10%", "", "", "", "300.000"],
            &["", "Tổng cộng sau thuế", "", "", "", "4.400.000"],
        ]);
        assert_eq!(kinds(&bad), ["row", "sum", "vat", "grand"], "{bad:?}");
    }
}
