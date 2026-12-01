//! The app's icon: reads the SVGs of `config/app.toml` (adaptive icon grid 108 × 108) and makes
//!
//! * the round desktop icon (window, Linux start menu): the visible circle of the grid (radius 36 around
//!   54,54) with the background as a real circle – no clipPath, Plasma ignores it in the start menu;
//! * Android vector drawables (adaptive icon foreground and monochrome layer, start screen).
//!
//! Only simple SVGs are understood: `path`, `rect` and `circle` with fill and stroke, no transforms, groups
//! or gradients – anything else is reported as a mistake.

use std::fmt::Write;

/// One shape of an icon, already as an SVG path.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub d: String,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<String>,
    pub stroke_linecap: Option<String>,
    pub stroke_linejoin: Option<String>,
}

/// A read icon: its viewBox and its shapes in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Icon {
    pub view_box: [f64; 4],
    pub shapes: Vec<Shape>,
}

/// Reads an SVG of the supported kind.
pub fn parse(svg: &str) -> Result<Icon, String> {
    let mut view_box = None;
    let mut shapes = Vec::new();
    let mut rest = svg;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        if let Some(after) = rest.strip_prefix("!--") {
            rest = after.find("-->").map_or("", |end| &after[end + 3..]);
            continue;
        }
        let end = rest.find('>').ok_or("unterminated tag")?;
        let tag = rest[..end].trim_end_matches('/').trim();
        rest = &rest[end + 1..];
        if tag.starts_with('/') || tag.starts_with('?') {
            continue;
        }
        let (name, attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let attrs = attributes(attrs)?;
        let get = |key: &str| attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
        let number = |key: &str| -> Result<f64, String> {
            get(key).unwrap_or_else(|| "0".into()).trim().parse().map_err(|_| format!("<{name}>: '{key}' is not a number"))
        };
        match name {
            "svg" => {
                if let Some(vb) = get("viewBox") {
                    let v: Vec<f64> = vb.split([' ', ',']).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
                    if v.len() != 4 {
                        return Err("viewBox needs four numbers".into());
                    }
                    view_box = Some([v[0], v[1], v[2], v[3]]);
                } else {
                    view_box = Some([0.0, 0.0, number("width")?, number("height")?]);
                }
                continue;
            }
            "path" | "rect" | "circle" => {}
            other => return Err(format!("<{other}> is not supported (only path, rect, circle)")),
        }
        const ALLOWED: [&str; 14] =
            ["d", "x", "y", "width", "height", "cx", "cy", "r", "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "id"];
        if let Some((k, _)) = attrs.iter().find(|(k, _)| !ALLOWED.contains(&k.as_str())) {
            return Err(format!("<{name}>: attribute '{k}' is not supported"));
        }
        let d = match name {
            "path" => get("d").ok_or("<path> without d")?,
            "rect" => {
                let (x, y, w, h) = (number("x")?, number("y")?, number("width")?, number("height")?);
                format!("M{x},{y} H{} V{} H{x} Z", x + w, y + h)
            }
            _ => {
                let (cx, cy, r) = (number("cx")?, number("cy")?, number("r")?);
                format!("M{},{cy} A{r},{r} 0 1 0 {},{cy} A{r},{r} 0 1 0 {},{cy} Z", cx - r, cx + r, cx - r)
            }
        };
        let fill = match get("fill").as_deref() {
            Some("none") => None,
            Some(color) => Some(color.to_string()),
            None => Some("#000000".into()),
        };
        shapes.push(Shape {
            d,
            fill,
            stroke: get("stroke").filter(|s| s != "none"),
            stroke_width: get("stroke-width"),
            stroke_linecap: get("stroke-linecap"),
            stroke_linejoin: get("stroke-linejoin"),
        });
    }
    Ok(Icon { view_box: view_box.ok_or("no <svg> element")?, shapes })
}

fn attributes(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let eq = rest.find('=').ok_or_else(|| format!("broken attribute near '{rest}'"))?;
        let key = rest[..eq].trim().to_string();
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'').ok_or("attribute values need quotes")?;
        let close = after[1..].find(quote).ok_or("unterminated attribute value")?;
        out.push((key, after[1..1 + close].to_string()));
        rest = after[close + 2..].trim_start();
    }
    Ok(out)
}

/// The visible circle of the adaptive icon grid: center 54,54, radius 36.
const CIRCLE: (f64, f64, f64) = (54.0, 54.0, 36.0);

/// The round desktop icon: a circle in `background` with the foreground's shapes, cut to the visible circle
/// of the grid (viewBox 18 18 72 72), 256 × 256.
pub fn round(foreground: &Icon, background: &str) -> String {
    let (cx, cy, r) = CIRCLE;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"{} {} {} {}\">\n  \
         <!-- Generated by m3e-config from the app's icon: the visible circle of the adaptive icon grid. -->\n  \
         <circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{background}\"/>\n",
        cx - r,
        cy - r,
        2.0 * r,
        2.0 * r
    );
    for s in &foreground.shapes {
        let _ = write!(out, "  <path d=\"{}\"", s.d);
        let _ = write!(out, " fill=\"{}\"", s.fill.as_deref().unwrap_or("none"));
        for (key, value) in [("stroke", &s.stroke), ("stroke-width", &s.stroke_width), ("stroke-linecap", &s.stroke_linecap), ("stroke-linejoin", &s.stroke_linejoin)] {
            if let Some(v) = value {
                let _ = write!(out, " {key}=\"{v}\"");
            }
        }
        out += "/>\n";
    }
    out + "</svg>\n"
}

/// The same icon as an Android vector drawable, `size` dp large (adaptive icon layers: 108).
pub fn vector_drawable(icon: &Icon, size: u32) -> String {
    let [_, _, w, h] = icon.view_box;
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by m3e-config from the app's icon – do not edit. -->\n\
         <vector xmlns:android=\"http://schemas.android.com/apk/res/android\"\n    \
         android:width=\"{size}dp\" android:height=\"{size}dp\"\n    android:viewportWidth=\"{w}\" android:viewportHeight=\"{h}\">\n"
    );
    let [x, y, _, _] = icon.view_box;
    let shifted = x != 0.0 || y != 0.0;
    if shifted {
        let _ = writeln!(out, "  <group android:translateX=\"{}\" android:translateY=\"{}\">", -x, -y);
    }
    for s in &icon.shapes {
        let _ = write!(out, "  <path android:pathData=\"{}\"", s.d);
        if let Some(f) = &s.fill {
            let _ = write!(out, " android:fillColor=\"{f}\"");
        }
        if let Some(c) = &s.stroke {
            let _ = write!(out, " android:strokeColor=\"{c}\"");
        }
        if let Some(w) = &s.stroke_width {
            let _ = write!(out, " android:strokeWidth=\"{w}\"");
        }
        if let Some(c) = &s.stroke_linecap {
            let _ = write!(out, " android:strokeLineCap=\"{c}\"");
        }
        if let Some(j) = &s.stroke_linejoin {
            let _ = write!(out, " android:strokeLineJoin=\"{j}\"");
        }
        out += "/>\n";
    }
    if shifted {
        out += "  </group>\n";
    }
    out + "</vector>\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOREGROUND: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="108" height="108" viewBox="0 0 108 108">
  <!-- comment -->
  <path d="M1 2 H3 Z" fill="#9BD0CF"/>
  <path d="M4,5 L6,7" fill="none" stroke="#333F61" stroke-width="2.9" stroke-linecap="round"/>
</svg>"##;

    #[test]
    fn reads_simple_svgs() {
        let icon = parse(FOREGROUND).unwrap();
        assert_eq!(icon.view_box, [0.0, 0.0, 108.0, 108.0]);
        assert_eq!(icon.shapes.len(), 2);
        assert_eq!(icon.shapes[1].fill, None);
        assert_eq!(icon.shapes[1].stroke.as_deref(), Some("#333F61"));
        let rect = parse(r##"<svg viewBox="0 0 108 108"><rect width="108" height="108" fill="#255A5A"/></svg>"##).unwrap();
        assert_eq!(rect.shapes[0].d, "M0,0 H108 V108 H0 Z");
    }

    #[test]
    fn rejects_what_it_cannot_draw() {
        assert!(parse(r#"<svg viewBox="0 0 1 1"><g transform="scale(2)"></g></svg>"#).unwrap_err().contains("<g>"));
        assert!(parse(r#"<svg viewBox="0 0 1 1"><path d="M0 0" transform="x"/></svg>"#).unwrap_err().contains("transform"));
    }

    #[test]
    fn round_and_android() {
        let icon = parse(FOREGROUND).unwrap();
        let round = round(&icon, "#255A5A");
        assert!(round.contains("viewBox=\"18 18 72 72\""));
        assert!(round.contains("<circle cx=\"54\" cy=\"54\" r=\"36\" fill=\"#255A5A\"/>"));
        assert!(!round.contains("clipPath"));
        assert_eq!(parse(&round).unwrap().shapes.len(), 3);
        let vector = vector_drawable(&icon, 108);
        assert!(vector.contains("android:viewportWidth=\"108\""));
        assert!(vector.contains("android:pathData=\"M4,5 L6,7\" android:strokeColor=\"#333F61\" android:strokeWidth=\"2.9\" android:strokeLineCap=\"round\""));
    }
}
