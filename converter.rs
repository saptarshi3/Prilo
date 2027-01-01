//! Offline, same-dimension unit conversions for launcher queries.
fn unit(name: &str) -> Option<(&'static str, f64, f64)> {
    Some(match name {
        "mm" => ("length", 0.001, 0.0),
        "cm" => ("length", 0.01, 0.0),
        "m" | "meter" | "meters" => ("length", 1.0, 0.0),
        "km" => ("length", 1000.0, 0.0),
        "in" | "inch" | "inches" => ("length", 0.0254, 0.0),
        "ft" | "foot" | "feet" => ("length", 0.3048, 0.0),
        "yd" | "yards" => ("length", 0.9144, 0.0),
        "mi" | "mile" | "miles" => ("length", 1609.344, 0.0),
        "g" => ("mass", 0.001, 0.0),
        "kg" => ("mass", 1.0, 0.0),
        "lb" | "lbs" | "pounds" => ("mass", 0.45359237, 0.0),
        "oz" => ("mass", 0.028349523125, 0.0),
        "c" | "°c" | "celsius" => ("temperature", 1.0, 0.0),
        "f" | "°f" | "fahrenheit" => ("temperature", 5.0 / 9.0, 32.0),
        "k" | "kelvin" => ("temperature", 1.0, 273.15),
        "s" | "sec" | "seconds" => ("time", 1.0, 0.0),
        "min" | "minutes" => ("time", 60.0, 0.0),
        "h" | "hr" | "hours" => ("time", 3600.0, 0.0),
        "days" | "day" => ("time", 86400.0, 0.0),
        "mph" => ("speed", 1.609344, 0.0),
        "km/h" | "kph" | "kmh" => ("speed", 1.0, 0.0),
        _ => return None,
    })
}

pub fn convert(q: &str) -> Option<String> {
    let text = q.trim().to_lowercase();
    let end = text.find(|ch: char| !ch.is_ascii_digit() && !matches!(ch, '+' | '-' | '.' | ','))?;
    let value = text[..end].replace(',', ".").parse::<f64>().ok()?;
    let mut tokens = text[end..].split_whitespace();
    let (kind, scale, offset) = unit(tokens.next()?)?;
    if !matches!(tokens.next()?, "in" | "to" | "->" | "=") {
        return None;
    }
    let target = tokens.next()?;
    let (other, divisor, shift) = unit(target)?;
    if kind != other || tokens.next().is_some() {
        return None;
    }
    let result = (value - offset) * scale / divisor + shift;
    if !result.is_finite() {
        return None;
    }
    let number = if result.abs() >= 1e12 || (result != 0.0 && result.abs() < 1e-8) {
        format!("{result:.6e}")
    } else {
        format!("{result:.8}").trim_end_matches('0').trim_end_matches('.').to_owned()
    };
    Some(format!("{number} {target}"))
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn quantities() {
        assert_eq!(convert("2.5km in m").as_deref(), Some("2500 m"));
        assert_eq!(convert("32 F to C").as_deref(), Some("0 c"));
        assert_eq!(convert("1 in to cm").as_deref(), Some("2.54 cm"));
        assert_eq!(convert("1,5 h to min").as_deref(), Some("90 min"));
        assert_eq!(convert("1 kg to m"), None);
        assert_eq!(convert("1 km to m file"), None);
    }
}
