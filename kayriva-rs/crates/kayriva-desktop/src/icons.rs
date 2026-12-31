//! Application-owned SVG line icons ported directly from `src/ai_studio/ui/icons.py`.
use iced::widget::svg;
use iced::Length;

fn icon_paths(name: &str) -> &'static str {
    match name {
        "kayriva" => r#"<path d="M4 19V9l8-6 8 6v10M8 17V11l4-3 4 3v6M4 19l8-6 8 6M12 13v8"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "search" => r#"<circle cx="10" cy="10" r="7"/><path d="m15 15 6 6"/>"#,
        "folder" => r#"<path d="M3 7V5h6l2 2h10v12H3Z"/><path d="M3 10h18"/>"#,
        "chat" => r#"<path d="M5 4h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-6 4V6a2 2 0 0 1 2-2Z"/>"#,
        "settings" => r#"<path d="m9 3-.6 2.2-1.7 1-2.2-.6-2 3.5 1.6 1.6v2L2.5 14l2 3.5 2.2-.6 1.7 1L9 20h4l.6-2.1 1.7-1 2.2.6 2-3.5-1.6-1.3v-2l1.6-1.6-2-3.5-2.2.6-1.7-1L13 3Z"/><circle cx="11" cy="11.5" r="3"/>"#,
        "models" => r#"<path d="m12 3 9 5-9 5-9-5Z M3 12l9 5 9-5M3 16l9 5 9-5"/>"#,
        "overview" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9h10M7 13h6M7 17h4"/>"#,
        "panel-right" => r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M15 3v18"/>"#,
        "plan" => r#"<path d="M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1"/>"#,
        "thinking" => r#"<path d="M9 18h6M9 21h6M8 15c-6-5-2-13 4-13s10 8 4 13l-1 3H9Z"/>"#,
        "tools" => r#"<path d="m14 6 4-4a6 6 0 0 0-7 8L3 18a2 2 0 0 0 3 3l8-8a6 6 0 0 0 8-7l-4 4Z"/>"#,
        "send" => r#"<path d="M12 19V5M5 12l7-7 7 7"/>"#,
        "stop" => r#"<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" stroke="none"/>"#,
        "code" => r#"<path d="m8 7-5 5 5 5m8-10 5 5-5 5m-3-13-2 20"/>"#,
        "globe" => r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c5 5 5 13 0 18-5-5-5-13 0-18Z"/>"#,
        "book" => r#"<path d="M4 4h6l2 2 2-2h6v16h-6l-2 2-2-2H4ZM12 6v16"/>"#,
        "diff" => r#"<path d="M12 5v6m-3-3h6M9 17h6"/><rect x="4" y="3" width="16" height="18" rx="2"/>"#,
        "terminal" => r#"<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>"#,
        "file" => r#"<path d="M5 3h9l5 5v13H5Z M14 3v6h5 M8 13h8M8 17h5"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "trash" => r#"<path d="M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7"/>"#,
        "close" => r#"<path d="m6 6 12 12M6 18 18 6"/>"#,
        "window-minimize" => r#"<rect x="4" y="11.5" width="16" height="1" rx="0.5"/>"#,
        "window-maximize" => r#"<rect x="5" y="5" width="14" height="14" rx="1.5"/>"#,
        "team" => r#"<path d="M4 8h16m-4-4 4 4-4 4M20 16H4m4-4-4 4 4 4"/>"#,
        "chart" => r#"<path d="M4 3v17h17M8 16v-5m5 5V6m5 10V9"/>"#,
        "info" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7h.01"/>"#,
        "chevron-down" => r#"<path d="m6 9 6 6 6-6"/>"#,
        "chevron-right" => r#"<path d="m9 6 6 6-6 6"/>"#,
        "chevron-left" => r#"<path d="m15 18-6-6 6-6"/>"#,
        "x-circle" => r#"<circle cx="12" cy="12" r="9"/><path d="m15 9-6 6m0-6 6 6"/>"#,
        "layers" => r#"<path d="m12 2 9 5-9 5-9-5Z M3 12l9 5 9-5 M3 17l9 5 9-5"/>"#,
        "arrow-down" => r#"<path d="M12 5v14M5 12l7 7 7-7"/>"#,
        "copy" => r#"<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M15 8V3H3v13h5"/>"#,
        "fork" => r#"<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="12" cy="18" r="2.5"/><path d="M6 8.5v2a4 4 0 0 0 6 3.5m6-5.5v2a4 4 0 0 1-6 3.5V15.5"/>"#,
        "refresh" => r#"<path d="M20 8a9 9 0 0 0-16 0M4 8V3m0 5h5M4 16a9 9 0 0 0 16 0m0 0v5m0-5h-5"/>"#,
        "home" => r#"<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1Z"/>"#,
        "back" => r#"<path d="m10 5-7 7 7 7M3 12h18"/>"#,
        "check-circle" => r#"<circle cx="12" cy="12" r="9"/><path d="m8.5 12.5 2.5 2.5 4.5-5"/>"#,
        "shield" => r#"<path d="M12 3 4 6.5v5.5c0 4.8 3.4 8.2 8 9 4.6-.8 8-4.2 8-9V6.5L12 3Z"/><path d="m9 12 2 2 4-4"/>"#,
        "review" => r#"<path d="M12 5v6m-3-3h6M9 17h6"/><rect x="4" y="3" width="16" height="18" rx="2"/>"#,
        "file-rust" => r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2"/>"#,
        "file-python" => r#"<path d="M12 3c-4 0-4 2-4 4v2h8V7c0-2-1-4-4-4Z"/><path d="M12 21c4 0 4-2 4-4v-2H8v2c0 2 1 4 4 4Z"/><path d="M6 9h2v6H6a3 3 0 0 1 0-6Zm12 0h-2v6h2a3 3 0 0 0 0-6Z"/>"#,
        "file-json" => r#"<path d="M8 4C6 4 6 6 6 8v2c0 1.5-1 2-2 2 1 0 2 .5 2 2v2c0 2 0 4 2 4"/><path d="M16 4c2 0 2 2 2 4v2c0 1.5 1 2 2 2-1 0-2 .5-2 2v2c0 2 0 4-2 4"/>"#,
        "file-markdown" => r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M6 15V9l3 3 3-3v6m4-6v6m-2-2 2 2 2-2"/>"#,
        "file-config" => r#"<path d="M4 6h16M4 12h16M4 18h16"/><circle cx="8" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="10" cy="18" r="2"/>"#,
        "file-script" => r#"<path d="m8 8-4 4 4 4m8-8 4 4-4 4m-3-10-2 12"/>"#,
        "database" => r#"<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>"#,
        "palette" => r#"<circle cx="12" cy="12" r="9"/><circle cx="9" cy="10" r="1"/><circle cx="15" cy="10" r="1"/><circle cx="12" cy="15" r="1"/>"#,
        "git" => r#"<circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="9" r="2.5"/><path d="M6 8.5v7M18 11.5c0 3-4 4-12 4"/>"#,
        "cube" => r#"<path d="m12 3 8 4.5v9L12 21l-8-4.5v-9L12 3Z"/><path d="M12 12 4 7.5M12 12l8-4.5M12 12v9"/>"#,
        "sparkles" => r#"<path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z"/><path d="m19 15 .8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8L19 15Z"/>"#,
        _ => r#"<path d="m12 2 3 7 7 3-7 3-3 7-3-7-7-3Z"/>"#,
    }
}

/// Generates a crisp 64×64 RGBA window/taskbar icon matching the Kayriva geometric emblem.
pub fn app_window_icon() -> Option<iced::window::Icon> {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];

    let blend = |buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: f32| {
        if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 || a <= 0.0 {
            return;
        }
        let idx = (y as usize * size + x as usize) * 4;
        let inv = 1.0 - a;
        buf[idx] = (r as f32 * a + buf[idx] as f32 * inv).round() as u8;
        buf[idx + 1] = (g as f32 * a + buf[idx + 1] as f32 * inv).round() as u8;
        buf[idx + 2] = (b as f32 * a + buf[idx + 2] as f32 * inv).round() as u8;
        buf[idx + 3] = ((a + (buf[idx + 3] as f32 / 255.0) * inv).min(1.0) * 255.0).round() as u8;
    };

    let draw_segment = |buf: &mut [u8], x0: f32, y0: f32, x1: f32, y1: f32, half_w: f32| {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len2 = dx * dx + dy * dy;
        for y in 0..size as i32 {
            for x in 0..size as i32 {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let t = if len2 > 0.0 {
                    (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let cx = x0 + t * dx;
                let cy = y0 + t * dy;
                let dist = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
                let alpha = (half_w + 0.8 - dist).clamp(0.0, 1.0);
                if alpha > 0.0 {
                    blend(buf, x, y, 0xcb, 0xb8, 0xf4, alpha);
                }
            }
        }
    };

    // Rounded obsidian badge (#0f1117) with subtle lavender-slate border (#36304f)
    let r = 14.0f32;
    let pad = 2.0f32;
    let half = size as f32 * 0.5;
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let qx = (x as f32 + 0.5 - half).abs() - (half - pad - r);
            let qy = (y as f32 + 0.5 - half).abs() - (half - pad - r);
            let sdf = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            let fill_a = (0.7 - sdf).clamp(0.0, 1.0);
            if fill_a > 0.0 {
                blend(&mut rgba, x, y, 0x11, 0x13, 0x1c, fill_a);
            }
            let border_a = (1.6 - (sdf + 0.8).abs()).clamp(0.0, 1.0);
            if border_a > 0.0 {
                blend(&mut rgba, x, y, 0x3b, 0x35, 0x58, border_a * 0.9);
            }
        }
    }

    // Geometric Kayriva house/chevron strokes matching icon_paths("kayriva")
    let map = |v: f32| 12.0 + (v / 24.0) * 40.0;
    let w = 1.9f32;
    draw_segment(&mut rgba, map(4.0), map(19.0), map(4.0), map(9.0), w);
    draw_segment(&mut rgba, map(4.0), map(9.0), map(12.0), map(3.0), w);
    draw_segment(&mut rgba, map(12.0), map(3.0), map(20.0), map(9.0), w);
    draw_segment(&mut rgba, map(20.0), map(9.0), map(20.0), map(19.0), w);
    draw_segment(&mut rgba, map(8.0), map(17.0), map(8.0), map(11.0), w);
    draw_segment(&mut rgba, map(8.0), map(11.0), map(12.0), map(8.0), w);
    draw_segment(&mut rgba, map(12.0), map(8.0), map(16.0), map(11.0), w);
    draw_segment(&mut rgba, map(16.0), map(11.0), map(16.0), map(17.0), w);
    draw_segment(&mut rgba, map(4.0), map(19.0), map(12.0), map(13.0), w);
    draw_segment(&mut rgba, map(12.0), map(13.0), map(20.0), map(19.0), w);
    draw_segment(&mut rgba, map(12.0), map(13.0), map(12.0), map(21.0), w);

    iced::window::icon::from_rgba(rgba, size as u32, size as u32).ok()
}

pub fn extension_logo_meta(category: &str, name: &str) -> (&'static str, &'static str) {
    let hay = format!("{} {}", category.to_lowercase(), name.to_lowercase());
    if hay.contains("veritab") || hay.contains("sql") || hay.contains("postgres") || hay.contains("database") || hay.contains("redis") || hay.contains("mongo") {
        ("database", "#4ade80")
    } else if hay.contains("taray") || hay.contains("playwright") || hay.contains("chrome") || hay.contains("web") || hay.contains("browser") {
        ("globe", "#22d3ee")
    } else if hay.contains("dosya") || hay.contains("file") || hay.contains("drive") {
        ("folder", "#f59e0b")
    } else if hay.contains("git") || hay.contains("kod") || hay.contains("code") || hay.contains("test") {
        ("git", "#a78bfa")
    } else if hay.contains("tasar") || hay.contains("design") || hay.contains("figma") || hay.contains("canva") || hay.contains("ui") || hay.contains("theme") {
        ("palette", "#f472b6")
    } else if hay.contains("blender") || hay.contains("3d") || hay.contains("unreal") || hay.contains("godot") {
        ("cube", "#fb923c")
    } else if hay.contains("belge") || hay.contains("doc") || hay.contains("pdf") || hay.contains("notion") || hay.contains("markitdown") {
        ("book", "#60a5fa")
    } else if hay.contains("araşt") || hay.contains("search") || hay.contains("fetch") {
        ("search", "#38bdf8")
    } else {
        ("sparkles", "#b8a6f2")
    }
}

pub fn extension_logo_icon<'a>(category: &str, name: &str, size: f32) -> svg::Svg<'a> {
    let (icon_name, color) = extension_logo_meta(category, name);
    svg_icon(icon_name, color, size)
}

pub fn file_type_meta(path: &str) -> (&'static str, &'static str) {
    let lower = path.to_lowercase();
    if lower.ends_with(".rs") {
        ("file-rust", "#f97316")
    } else if lower.ends_with(".py") || lower.ends_with(".ipynb") {
        ("file-python", "#2dd4bf")
    } else if lower.ends_with(".json") {
        ("file-json", "#f59e0b")
    } else if lower.ends_with(".md") || lower.ends_with(".mdx") {
        ("file-markdown", "#60a5fa")
    } else if lower.ends_with(".toml") || lower.ends_with(".yaml") || lower.ends_with(".yml") {
        ("file-config", "#a78bfa")
    } else if lower.ends_with(".ts")
        || lower.ends_with(".tsx")
        || lower.ends_with(".js")
        || lower.ends_with(".jsx")
    {
        ("file-script", "#facc15")
    } else if lower.ends_with(".sh") || lower.ends_with(".bash") {
        ("terminal", "#94a3b8")
    } else {
        ("file", "#8f98ad")
    }
}

pub fn file_type_icon<'a>(path: &str, size: f32) -> svg::Svg<'a> {
    let (icon_name, color) = file_type_meta(path);
    svg_icon(icon_name, color, size)
}

pub fn icon_svg_markup(name: &str, color: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        icon_paths(name)
    )
}

pub fn svg_icon<'a>(name: &str, color: &str, size: f32) -> svg::Svg<'a> {
    let markup = icon_svg_markup(name, color);
    svg(svg::Handle::from_memory(markup.into_bytes()))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
}
