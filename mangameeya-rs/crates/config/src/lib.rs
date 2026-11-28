//! 配置与专有格式解析：`MangaMeeya.ini` 与四类 `*.lst`。
//!
//! 规格来源：`research/05-生态与格式.md`（实证）。
//! - ini：标准 INI，`;` 注释，`[Section]` + `Key=Value`。约 480 键/34 段，做通用解析 + 键别名映射。
//! - lst：纯文本 CSV，6 行头 + 数据行；字段 7/8 原样透传（越界值不解释，语义等价）。
//!
//! 纯 std 实现，零外部依赖，离线可编译。

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ini {
    pub sections: HashMap<String, HashMap<String, String>>,
}

impl Ini {
    /// 解析 INI 字节。原版 ini 为 latin1/ASCII，按键值逐行解析。
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut ini = Ini::default();
        let mut current = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                current = line[1..line.len() - 1].trim().to_string();
                ini.sections.entry(current.clone()).or_default();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_string();
                let value = v.trim().to_string();
                if current.is_empty() {
                    ini.sections.entry(String::new()).or_default().insert(key, value);
                } else {
                    ini.sections.entry(current.clone()).or_default().insert(key, value);
                }
            }
        }
        ini
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections.get(section)?.get(key).map(|s| s.as_str())
    }

    pub fn get_i64(&self, section: &str, key: &str) -> Option<i64> {
        self.get(section, key)?.parse().ok()
    }

    /// 从文件解析。
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> {
        Ok(Self::parse(&std::fs::read(path)?))
    }

    /// 常用键的结构化视图（P0 常用子集，research/05 §4.2）。
    pub fn common(&self) -> CommonConfig {
        let s = "Config";
        CommonConfig {
            full_screen: self.get_i64(s, "FullScreen").unwrap_or(0) != 0,
            page_mode: self.get_i64(s, "PageMode").unwrap_or(0) as u32,
            scale_mode: self.get_i64(s, "ScaleMode").unwrap_or(0) as u32,
            scale_filter: self.get_i64(s, "ScaleFilter").unwrap_or(0) as u32,
            auto_read: self.get_i64(s, "AutoRead").unwrap_or(0) != 0,
            top_most: self.get_i64(s, "TopMost").unwrap_or(0) != 0,
            save_window_pos: self.get_i64(s, "SaveWindowPosSize").unwrap_or(0) != 0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommonConfig {
    pub full_screen: bool,
    pub page_mode: u32,
    pub scale_mode: u32,
    pub scale_filter: u32,
    pub auto_read: bool,
    pub top_most: bool,
    pub save_window_pos: bool,
}

/// 列表头（6 行）。对应 `ListHeader`（research/05 §1.2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListHeader {
    pub max_entries: u32,
    pub column_order: Vec<i32>,
    pub column_widths: Vec<u32>,
    pub selected: i32,
    pub colors: [u32; 5],
}

/// 列表数据行。字段 7(sort)/8(subfolder) 原样透传，不解释越界值（research/05 §1.3）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEntry {
    pub path: String,
    pub bookmark: u32,
    pub total_pages: u32,
    pub marker: String,
    pub size: i64,
    pub last_access: String,
    pub registered: String,
    pub sort: i32,
    pub subfolder: i32,
    /// 书架(BRack)扩展字段，原样保留。
    pub extra: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFile {
    pub header: ListHeader,
    pub entries: Vec<ListEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListError {
    MalformedHeader(String),
    NotFound,
}

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListError::MalformedHeader(s) => write!(f, "lst 头部格式错误：{s}"),
            ListError::NotFound => write!(f, "lst 文件未找到"),
        }
    }
}
impl std::error::Error for ListError {}

fn parse_color(s: &str) -> u32 {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).unwrap_or(0)
    } else {
        t.parse().unwrap_or(0)
    }
}

/// 切分 CSV 行，正确处理双引号包裹的字段（内含逗号/空格），如 Python csv 模块。
fn split_csv(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            if in_quotes && i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                cur.push('"');
                i += 2;
                continue;
            }
            in_quotes = !in_quotes;
            i += 1;
        } else if b == b',' && !in_quotes {
            fields.push(std::mem::take(&mut cur));
            i += 1;
        } else {
            if b >= 0x80 {
                // latin1 字节转 Unicode，避免 UTF-8 损失
                cur.push(char::from(b));
                i += 1;
            } else {
                cur.push(b as char);
                i += 1;
            }
        }
    }
    fields.push(cur);
    fields
}

impl ListFile {
    pub fn parse(bytes: &[u8]) -> Result<Self, ListError> {
        let text = String::from_utf8_lossy(bytes);
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() < 6 {
            return Err(ListError::MalformedHeader("少于 6 行头".into()));
        }
        let max_entries = lines[0]
            .trim()
            .parse()
            .map_err(|_| ListError::MalformedHeader("max_entries".into()))?;
        let column_order = split_csv(lines[1])
            .iter()
            .map(|s| s.trim().parse().unwrap_or(-1))
            .collect();
        let column_widths = split_csv(lines[2])
            .iter()
            .map(|s| s.trim().parse().unwrap_or(0))
            .collect();
        let selected = lines[3].trim().parse().unwrap_or(0);
        let color_fields = split_csv(lines[4]);
        if color_fields.len() != 5 {
            return Err(ListError::MalformedHeader("颜色字段不为 5".into()));
        }
        let colors = [
            parse_color(&color_fields[0]),
            parse_color(&color_fields[1]),
            parse_color(&color_fields[2]),
            parse_color(&color_fields[3]),
            parse_color(&color_fields[4]),
        ];
        let header = ListHeader {
            max_entries,
            column_order,
            column_widths,
            selected,
            colors,
        };
        let mut entries = Vec::new();
        for line in &lines[5..] {
            if line.trim().is_empty() {
                continue;
            }
            let f = split_csv(line);
            if f.len() < 9 {
                continue;
            }
            entries.push(ListEntry {
                path: f[0].clone(),
                bookmark: f[1].trim().parse().unwrap_or(0),
                total_pages: f[2].trim().parse().unwrap_or(0),
                marker: f[3].clone(),
                size: f[4].trim().parse().unwrap_or(0),
                last_access: f[5].clone(),
                registered: f[6].clone(),
                sort: f[7].trim().parse().unwrap_or(0),
                subfolder: f[8].trim().parse().unwrap_or(0),
                extra: if f.len() > 9 {
                    f[9..].to_vec()
                } else {
                    Vec::new()
                },
            });
        }
        Ok(Self { header, entries })
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ListError> {
        let bytes = std::fs::read(path).map_err(|_| ListError::NotFound)?;
        Self::parse(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_real_ini() {
        let ini = Ini::from_file(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../original/MangaMeeya.ini")).expect("ini 应存在");
        assert_eq!(ini.get("Config", "FullScreen"), Some("1"));
        assert_eq!(ini.get("Config", "PageMode"), Some("1"));
        assert_eq!(ini.get_i64("Config", "StartUpWidth"), Some(640));
        let c = ini.common();
        assert!(c.full_screen);
        assert_eq!(c.page_mode, 1);
        assert_eq!(c.scale_filter, 6);
    }

    #[test]
    fn parse_real_hist_lst() {
        let list = ListFile::from_file(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../original/Hist.lst")).expect("lst 应存在");
        assert_eq!(list.header.max_entries, 100);
        assert_eq!(list.header.column_order.len(), 8);
        assert_eq!(list.header.column_widths.len(), 8);
        assert_eq!(list.header.colors[0], 0xffffff);
        assert_eq!(list.header.colors[1], 0x505050);
        assert!(!list.entries.is_empty());
        // 全部 Hist 条目为 9 字段（extra 为空）
        assert!(list.entries.iter().all(|e| e.extra.is_empty()));
        // 路径被双引号包裹 → 解析后应剥离引号、保留完整路径
        assert!(list.entries[0].path.contains("Deadpool"));
        assert!(!list.entries[0].path.starts_with('"'));
        assert!(list.entries[0].path.ends_with(".zip"));
    }

    #[test]
    fn parse_brack_extra_fields() {
        let list = ListFile::from_file(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../original/BRack.lst")).expect("lst 应存在");
        assert_eq!(list.header.max_entries, 200);
        assert!(list.entries.iter().any(|e| e.extra.len() >= 9));
        // 书架标题在扩展字段末位
        let e = list.entries.iter().find(|e| e.extra.len() >= 9).unwrap();
        assert!(!e.extra.last().unwrap().is_empty());
    }

    #[test]
    fn csv_quote_handling() {
        let f = split_csv("\"a,b\",c,\"say \"\"hi\"\"\"");
        assert_eq!(f, vec!["a,b", "c", "say \"hi\""]);
    }
}
