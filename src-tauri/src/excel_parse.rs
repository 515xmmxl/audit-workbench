//! Excel 单元格与字段解析辅助（被 excel_import 使用）
use calamine::Data;
use std::collections::HashMap;

pub(crate) fn cell_to_string(c: &Data) -> String {
    match c {
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract().abs() < 1e-9 && f.abs() < 9.0e15 {
                format!("{}", *f as i64)
            } else {
                format!("{}", f)
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => {
            if *b {
                "是".to_string()
            } else {
                "否".to_string()
            }
        }
        Data::DateTime(dt) => dt
            .as_datetime()
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub(crate) fn find_header(grid: &[Vec<String>]) -> Option<(usize, HashMap<String, usize>)> {
    for (i, row) in grid.iter().enumerate() {
        let mut map: HashMap<String, usize> = HashMap::new();
        for (j, cell) in row.iter().enumerate() {
            let h: String = cell.chars().filter(|c| !c.is_whitespace()).collect();
            if !h.is_empty() {
                map.entry(h).or_insert(j);
            }
        }
        if map.len() >= 2 {
            return Some((i, map));
        }
    }
    None
}

pub(crate) fn cell_of(map: &HashMap<String, usize>, row: &[String], col: &str) -> String {
    map.get(col)
        .and_then(|&j| row.get(j))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub(crate) fn check_enum(
    raw: &str,
    allowed: &[String],
    label: &str,
    msgs: &mut Vec<String>,
) -> String {
    let v = raw.trim();
    if v.is_empty() {
        return String::new();
    }
    if allowed.iter().any(|a| a.as_str() == v) {
        v.to_string()
    } else {
        msgs.push(format!("{}「{}」不在可选值内", label, v));
        String::new()
    }
}

/// 工作表名恰为某个选项值（如「财务收支审计」）时返回该值，用于分组列为空时回填
pub(crate) fn group_of_sheet<'a>(name: &str, values: &'a [String]) -> Option<&'a str> {
    let n = name.trim();
    values
        .iter()
        .find(|v| v.as_str() == n)
        .map(|v| v.as_str())
}

fn parse_date(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    let date_part = s
        .split(|c| c == ' ' || c == 'T')
        .next()
        .unwrap_or(s)
        .trim();
    let parts: Vec<&str> = date_part
        .split(|c| c == '-' || c == '/' || c == '.')
        .collect();
    let parsed = if parts.len() == 3 {
        (
            parts[0].parse::<i32>(),
            parts[1].parse::<i32>(),
            parts[2].parse::<i32>(),
        )
    } else if date_part.len() == 8 && date_part.chars().all(|c| c.is_ascii_digit()) {
        (
            date_part[0..4].parse::<i32>(),
            date_part[4..6].parse::<i32>(),
            date_part[6..8].parse::<i32>(),
        )
    } else {
        return Err(format!("无法识别（{s}），请使用 YYYY-MM-DD 格式"));
    };
    match parsed {
        (Ok(y), Ok(m), Ok(d))
            if (1900..=2200).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) =>
        {
            Ok(format!("{:04}-{:02}-{:02}", y, m, d))
        }
        _ => Err(format!("无法识别（{s}），请使用 YYYY-MM-DD 格式")),
    }
}

pub(crate) fn parse_date_field(raw: &str, label: &str, msgs: &mut Vec<String>) -> String {
    match parse_date(raw) {
        Ok(v) => v,
        Err(e) => {
            msgs.push(format!("{label}：{e}"));
            String::new()
        }
    }
}

fn parse_money(raw: &str) -> Result<Option<i64>, String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, '¥' | '￥' | ',' | '，' | ' ' | '元'))
        .collect();
    if cleaned.is_empty() {
        return Ok(None);
    }
    match cleaned.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(Some((v * 100.0).round() as i64)),
        _ => Err(format!("金额格式无法识别（{raw}）")),
    }
}

pub(crate) fn parse_money_field(raw: &str, label: &str, msgs: &mut Vec<String>) -> Option<i64> {
    match parse_money(raw) {
        Ok(v) => v,
        Err(e) => {
            msgs.push(format!("{label}：{e}"));
            None
        }
    }
}
