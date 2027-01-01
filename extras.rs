use std::path::Path;

const TOOLS: &[(&str, &str)] = &[
    ("Windows Settings", "ms-settings:"),
    ("Display settings", "ms-settings:display"),
    ("Bluetooth devices", "ms-settings:bluetooth"),
    ("Wi-Fi network", "ms-settings:network-wifi"),
    ("Sound settings", "ms-settings:sound"),
    ("Personalization themes", "ms-settings:themes"),
    ("Installed apps", "ms-settings:appsfeatures"),
    ("Startup apps", "ms-settings:startupapps"),
    ("Windows Update", "ms-settings:windowsupdate"),
    ("Storage settings", "ms-settings:storagesense"),
    ("Language settings", "ms-settings:regionlanguage"),
    ("Clipboard settings", "ms-settings:clipboard"),
    ("Printers and scanners", "ms-settings:printers"),
    ("Mouse settings", "ms-settings:mousetouchpad"),
    ("Power and battery", "ms-settings:powersleep"),
    ("About this PC", "ms-settings:about"),
    ("Task Manager", "Taskmgr.exe"),
    ("Control Panel", "control.exe"),
    ("File Explorer", "explorer.exe"),
    ("Command Prompt", "cmd.exe"),
    ("Calculator", "calc.exe"),
    ("Notepad", "notepad.exe"),
    ("Paint", "mspaint.exe"),
    ("Snipping Tool", "SnippingTool.exe"),
];

fn encode(q: &str) -> String {
    use std::fmt::Write;
    let mut result = String::new();
    for b in q.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            result.push(b as char);
        } else {
            write!(result, "%{b:02X}").unwrap();
        }
    }
    result
}

pub fn search(q: &str) -> Vec<(String, String)> {
    let q = q.trim();
    if q.is_empty() { return Vec::new(); }
    let lower = q.to_lowercase();
    if (lower.starts_with("https://") || lower.starts_with("http://"))
        && !q.chars().any(char::is_whitespace)
    {
        return vec![("Open in browser".into(), q.into())];
    }
    let path = Path::new(q.trim_matches('"'));
    if path.is_absolute() && !path.as_os_str().to_string_lossy().starts_with(r"\\") && path.exists() {
        return vec![(path.file_name().unwrap_or_default().to_string_lossy().into_owned(),path.display().to_string())];
    }
    let mut rows = Vec::new();
    if let Some(value) = calculate(q) {
        rows.push((format!("= {value}"), String::new()));
    }
    let system = std::env::var_os("SystemRoot").map(|p| Path::new(&p).join("System32"));
    for &(title, target) in TOOLS {
        if title.to_lowercase().contains(&lower) || target.trim_end_matches(".exe") == lower {
            if target.starts_with("ms-settings:") {
                rows.push((title.into(), target.into()));
            } else if let Some(dir) = &system {
                rows.push((title.into(), dir.join(target).display().to_string()));
            }
            if rows.len() == 5 { break; }
        }
    }
    let engine = std::env::var("PRILO_ENGINE").unwrap_or_default();
    let (_name, base) = match engine.to_ascii_lowercase().as_str() {
        "bing" => ("Bing", "https://www.bing.com/search?q="),
        "duckduckgo" | "ddg" => ("DuckDuckGo", "https://duckduckgo.com/?q="),
        _ => ("Google", "https://www.google.com/search?q="),
    };
    rows.push((format!("Search the web for \"{q}\""), format!("{base}{}", encode(q))));
    rows
}

fn calculate(q: &str) -> Option<f64> {
    let input = q.strip_prefix('=').unwrap_or(q).trim();
    if input.len() > 256 || (q == input && !input.contains(['+', '-', '*', '/'])) {
        return None;
    }
    let mut rest = input;
    let value = expression(&mut rest, 0)?;
    (rest.trim().is_empty() && value.is_finite()).then_some(value)
}

fn expression(rest: &mut &str, priority: u8) -> Option<f64> {
    *rest = rest.trim_start();
    let mut value = match rest.as_bytes().first()? {
        b'(' => {
            *rest = &rest[1..];
            let result = expression(rest, 0)?;
            *rest = rest.trim_start().strip_prefix(')')?;
            result
        }
        b'-' => {
            *rest = &rest[1..];
            -expression(rest, 3)?
        }
        _ => {
            let end = rest.bytes().take_while(|c| c.is_ascii_digit() || *c == b'.').count();
            let number = rest[..end].parse::<f64>().ok()?;
            *rest = &rest[end..];
            number
        }
    };
    loop {
        *rest = rest.trim_start();
        let op = rest.as_bytes().first().copied();
        let level = match op {
            Some(b'+' | b'-') => 1,
            Some(b'*' | b'/') => 2,
            _ => break,
        };
        if level < priority { break; }
        *rest = &rest[1..];
        let rhs = expression(rest, level + 1)?;
        value = match op {
            Some(b'+') => value + rhs,
            Some(b'-') => value - rhs,
            Some(b'*') => value * rhs,
            _ => value / rhs,
        };
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic() {
        assert_eq!(calculate("-(3 + 2)*4/2"), Some(-10.0));
        assert_eq!(calculate("1/0"), None);
        assert_eq!(calculate("2+3*4"), Some(14.0));
        assert_eq!(calculate("2+3x"), None);
    }
    #[test]
    fn web() {
        assert_eq!(encode("c++ &"), "c%2B%2B%20%26");
        assert_eq!(search("https://example.org").len(), 1);
    }
}
