use iced::font::{Family, Weight};
use iced::widget::{
    button, container, overlay::menu, pick_list, scrollable, slider, text_editor, text_input,
    toggler,
};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector};

pub const FONT_UI_REGULAR_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSans-Regular.ttf");
pub const FONT_UI_MEDIUM_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSans-Medium.ttf");
pub const FONT_UI_SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSans-SemiBold.ttf");
pub const FONT_UI_BOLD_BYTES: &[u8] =
    include_bytes!("../assets/fonts/NotoSans-Bold.ttf");
pub const FONT_MONO_BYTES: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

pub const FONT_UI: Font = Font {
    family: Family::Name("Noto Sans"),
    weight: Weight::Medium,
    ..Font::DEFAULT
};
#[allow(dead_code)]
pub const FONT_UI_REGULAR: Font = Font {
    family: Family::Name("Noto Sans"),
    weight: Weight::Normal,
    ..Font::DEFAULT
};
pub const FONT_UI_MEDIUM: Font = Font {
    family: Family::Name("Noto Sans"),
    weight: Weight::Medium,
    ..Font::DEFAULT
};
pub const FONT_UI_SEMIBOLD: Font = Font {
    family: Family::Name("Noto Sans"),
    weight: Weight::Semibold,
    ..Font::DEFAULT
};
#[allow(dead_code)]
pub const FONT_UI_BOLD: Font = Font {
    family: Family::Name("Noto Sans"),
    weight: Weight::Bold,
    ..Font::DEFAULT
};
pub const FONT_MONO: Font = Font {
    family: Family::Name("JetBrains Mono"),
    weight: Weight::Normal,
    ..Font::DEFAULT
};

pub const BG_CANVAS: Color = Color::from_rgb8(0x0f, 0x11, 0x17);
pub const BG_SIDEBAR: Color = Color::from_rgb8(0x0b, 0x0d, 0x12);
pub const BG_SURFACE: Color = Color::from_rgb8(0x15, 0x18, 0x21);
pub const BG_SURFACE_ALT: Color = Color::from_rgb8(0x1c, 0x21, 0x2e);
#[allow(dead_code)]
pub const BG_CONTROL: Color = Color::from_rgb8(0x17, 0x1b, 0x26);
pub const BG_HOVER: Color = Color::from_rgb8(0x14, 0x18, 0x22);
pub const BORDER: Color = Color::from_rgb8(0x22, 0x28, 0x38);
pub const BORDER_STRONG: Color = Color::from_rgb8(0x2f, 0x37, 0x4c);
pub const BORDER_CONTROL: Color = Color::from_rgb8(0x2b, 0x32, 0x45);
pub const BORDER_CONTROL_HOVER: Color = Color::from_rgb8(0x3c, 0x46, 0x60);
pub const ACCENT: Color = Color::from_rgb8(0xb8, 0xa6, 0xf2);
pub const ACCENT_SOFT: Color = Color::from_rgba(0.72, 0.65, 0.95, 0.16);
pub const TEXT_PRIMARY: Color = Color::from_rgb8(0xf1, 0xf3, 0xf9);
pub const TEXT_SECONDARY: Color = Color::from_rgb8(0xd5, 0xdb, 0xe8);
pub const TEXT_MUTED: Color = Color::from_rgb8(0xa4, 0xae, 0xc4);
pub const TEXT_DIM: Color = Color::from_rgb8(0x82, 0x8d, 0xa6);
pub const DIFF_ADD: Color = Color::from_rgb8(0x4a, 0xde, 0x80);
pub const DIFF_DEL: Color = Color::from_rgb8(0xf8, 0x71, 0x71);
pub const WARN: Color = Color::from_rgb8(0xef, 0xb3, 0x66);

pub fn soft_shadow() -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.50),
        offset: Vector::new(0.0, 10.0),
        blur_radius: 26.0,
    }
}

pub fn styled_pick_list<'a, T, L, V, Message>(
    options: L,
    selected: Option<V>,
    on_selected: impl Fn(T) -> Message + 'a,
) -> iced::widget::PickList<'a, T, L, V, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    Message: Clone + 'a,
{
    pick_list(options, selected, on_selected)
        .font(FONT_UI_MEDIUM)
        .text_size(12.5)
        .padding([7, 12])
        .handle(pick_list::Handle::Arrow {
            size: Some(iced::Pixels(13.0)),
        })
        .style(pick_list_style)
        .menu_style(pick_list_menu_style)
}

pub fn kayriva_theme() -> Theme {
    Theme::custom(
        "Kayriva Obsidian".to_string(),
        iced::theme::Palette {
            background: BG_CANVAS,
            text: TEXT_PRIMARY,
            primary: ACCENT,
            success: DIFF_ADD,
            warning: WARN,
            danger: DIFF_DEL,
        },
    )
}

pub fn sidebar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        ..Default::default()
    }
}

#[allow(dead_code)]
pub fn canvas_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        ..Default::default()
    }
}

pub fn workspace_card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

#[allow(dead_code)]
pub fn topbar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn window_frame_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

#[allow(dead_code)]
pub fn titlebar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn window_control_button_style(is_close: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = match status {
            button::Status::Hovered if is_close => Color::from_rgb8(0xd9, 0x3f, 0x47),
            button::Status::Pressed if is_close => Color::from_rgb8(0xb9, 0x2f, 0x36),
            button::Status::Hovered => Color::from_rgb8(0x1f, 0x24, 0x33),
            button::Status::Pressed => Color::from_rgb8(0x28, 0x2f, 0x42),
            _ => Color::TRANSPARENT,
        };
        let text_color = match status {
            button::Status::Hovered | button::Status::Pressed if is_close => Color::WHITE,
            _ => TEXT_SECONDARY,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border::default(),
            ..Default::default()
        }
    }
}

pub fn side_pane_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn overview_card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: soft_shadow(),
        ..Default::default()
    }
}

pub fn settings_overlay_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: soft_shadow(),
        ..Default::default()
    }
}

pub fn segmented_bar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 9.0.into(),
        },
        ..Default::default()
    }
}

pub fn segmented_tab_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            Color::from_rgb8(0x1e, 0x24, 0x33)
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(0x15, 0x19, 0x24),
                _ => Color::TRANSPARENT,
            }
        };
        let border_color = if active { BORDER_STRONG } else { Color::TRANSPARENT };
        let text_color = if active {
            TEXT_PRIMARY
        } else {
            match status {
                button::Status::Hovered => TEXT_SECONDARY,
                _ => TEXT_MUTED,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius: 6.5.into(),
            },
            ..Default::default()
        }
    }
}

pub fn mono_pill_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x19, 0x1f, 0x2d))),
        border: Border {
            color: BORDER_CONTROL,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn editor_box_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        border: Border {
            color: BORDER_CONTROL,
            width: 1.0,
            radius: 9.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(0x24, 0x2b, 0x3d),
        button::Status::Pressed => BG_SURFACE,
        _ => BG_SURFACE_ALT,
    };
    let border_color = match status {
        button::Status::Hovered => BORDER_CONTROL_HOVER,
        _ => Color::from_rgb8(0x2c, 0x34, 0x48),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 7.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE_ALT)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn accent_badge_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(ACCENT_SOFT)),
        border: Border {
            color: Color::from_rgba(0.72, 0.65, 0.95, 0.35),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn composer_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn user_bubble_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE_ALT)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn reasoning_box_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SIDEBAR)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

/// Subtle dark-bordered `+ Yeni sohbet` row matching Python Kayriva's sidebar.
pub fn new_chat_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => BG_SURFACE_ALT,
        button::Status::Pressed => Color::from_rgb8(0x21, 0x26, 0x35),
        _ => BG_SURFACE,
    };
    let border = match status {
        button::Status::Hovered => BORDER_STRONG,
        _ => Color::from_rgb8(0x23, 0x29, 0x38),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

#[allow(dead_code)]
pub fn model_picker_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => BG_SURFACE_ALT,
        _ => BG_SURFACE,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_SECONDARY,
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn send_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(0xc7, 0xb8, 0xf8),
        button::Status::Pressed => Color::from_rgb8(0x9e, 0x89, 0xe8),
        button::Status::Disabled => Color::from_rgb8(0x2d, 0x29, 0x3f),
        _ => ACCENT,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: BG_SIDEBAR,
        border: Border {
            radius: 7.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn primary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    send_button_style(_theme, status)
}

pub fn danger_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgba(0.97, 0.44, 0.44, 0.22),
        _ => Color::from_rgba(0.97, 0.44, 0.44, 0.12),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: DIFF_DEL,
        border: Border {
            color: Color::from_rgba(0.97, 0.44, 0.44, 0.35),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn pill_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            ACCENT_SOFT
        } else {
            match status {
                button::Status::Hovered => BG_SURFACE_ALT,
                _ => Color::TRANSPARENT,
            }
        };
        let border_color = if active { ACCENT } else { BORDER };
        let text_color = if active { ACCENT } else { TEXT_MUTED };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

#[allow(dead_code)]
pub fn toggle_button_style(enabled: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if enabled {
            ACCENT
        } else {
            match status {
                button::Status::Hovered => BG_SURFACE_ALT,
                _ => BG_SURFACE,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if enabled { BG_SIDEBAR } else { TEXT_MUTED },
            border: Border {
                color: if enabled { ACCENT } else { BORDER_STRONG },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn sidebar_item_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            BG_SURFACE_ALT
        } else {
            match status {
                button::Status::Hovered => BG_HOVER,
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
            border: Border {
                color: if active { Color::from_rgba(0.72, 0.65, 0.95, 0.35) } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn settings_nav_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    sidebar_item_style(active)
}

pub fn ghost_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            BG_SURFACE_ALT
        } else {
            match status {
                button::Status::Hovered => BG_SURFACE,
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { TEXT_PRIMARY } else { TEXT_MUTED },
            border: Border {
                color: if active { BORDER_STRONG } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn starter_card_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => BG_SURFACE_ALT,
        _ => BG_SURFACE,
    };
    let border = match status {
        button::Status::Hovered => BORDER_STRONG,
        _ => BORDER,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => ACCENT,
        _ => BORDER,
    };
    text_input::Style {
        background: Background::Color(BG_SIDEBAR),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.0.into(),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: ACCENT_SOFT,
    }
}

/// Seamless borderless input for use inside unified composer or search containers.
pub fn borderless_input_style(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: ACCENT_SOFT,
    }
}

/// Seamless borderless multi-line editor for the composer (zero inner box).
pub fn borderless_editor_style(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: ACCENT_SOFT,
    }
}

/// Slim bottom-left model trigger sitting next to `+` (Antigravity-style).
pub fn compact_model_trigger_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            BG_SURFACE_ALT
        } else {
            match status {
                button::Status::Hovered => Color::from_rgb8(0x1e, 0x23, 0x31),
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
            border: Border {
                color: if active { BORDER_STRONG } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn search_box_container_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x12, 0x15, 0x1c))),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn circle_send_button_style(ready: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if ready {
            match status {
                button::Status::Hovered => Color::from_rgb8(0xc9, 0xba, 0xf8),
                button::Status::Pressed => Color::from_rgb8(0x9e, 0x89, 0xe8),
                _ => ACCENT,
            }
        } else {
            match status {
                button::Status::Hovered => BG_SURFACE_ALT,
                _ => Color::from_rgb8(0x21, 0x26, 0x35),
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if ready { BG_SIDEBAR } else { TEXT_DIM },
            border: Border {
                color: if ready { Color::TRANSPARENT } else { BORDER_STRONG },
                width: if ready { 0.0 } else { 1.0 },
                radius: 16.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn scroll_bottom_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(0x24, 0x2a, 0x3a),
        _ => Color::from_rgb8(0x19, 0x1d, 0x28),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: 17.0.into(),
        },
        ..Default::default()
    }
}

pub fn backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.03, 0.04, 0.06, 0.72))),
        ..Default::default()
    }
}

pub fn activity_card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x13, 0x16, 0x1f))),
        border: Border {
            color: Color::from_rgb8(0x22, 0x28, 0x38),
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn terminal_surface_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x0b, 0x0d, 0x12))),
        border: Border {
            color: Color::from_rgb8(0x1c, 0x21, 0x30),
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn slider_style(_theme: &Theme, status: slider::Status) -> slider::Style {
    let handle_bg = match status {
        slider::Status::Hovered | slider::Status::Dragged => Color::from_rgb8(0xd4, 0xc7, 0xfa),
        _ => ACCENT,
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(ACCENT),
                Background::Color(Color::from_rgb8(0x24, 0x2a, 0x3a)),
            ),
            width: 3.0,
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 6.0 },
            background: Background::Color(handle_bg),
            border_width: 1.5,
            border_color: BG_SIDEBAR,
        },
    }
}

pub fn toggler_style(_theme: &Theme, status: toggler::Status) -> toggler::Style {
    let is_toggled = matches!(
        status,
        toggler::Status::Active { is_toggled: true }
            | toggler::Status::Hovered { is_toggled: true }
    );
    let bg = if is_toggled {
        ACCENT
    } else {
        Color::from_rgb8(0x25, 0x2b, 0x3b)
    };
    toggler::Style {
        background: Background::Color(bg),
        background_border_width: 1.0,
        background_border_color: if is_toggled { ACCENT } else { BORDER_STRONG },
        foreground: Background::Color(if is_toggled { BG_SIDEBAR } else { TEXT_PRIMARY }),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        border_radius: Some(12.0.into()),
        padding_ratio: 0.14,
        text_color: Some(TEXT_PRIMARY),
    }
}

pub fn pick_list_style(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let (bg, border_color) = match status {
        pick_list::Status::Opened { .. } => (BG_SURFACE_ALT, ACCENT),
        pick_list::Status::Hovered => (Color::from_rgb8(0x1e, 0x24, 0x34), Color::from_rgb8(0x44, 0x50, 0x70)),
        _ => (Color::from_rgb8(0x18, 0x1d, 0x29), Color::from_rgb8(0x2e, 0x36, 0x4c)),
    };
    pick_list::Style {
        text_color: TEXT_PRIMARY,
        placeholder_color: TEXT_DIM,
        handle_color: TEXT_MUTED,
        background: Background::Color(bg),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 9.0.into(),
        },
    }
}

pub fn pick_list_menu_style(_theme: &Theme) -> menu::Style {
    menu::Style {
        background: Background::Color(Color::from_rgb8(0x19, 0x1f, 0x2d)),
        border: Border {
            color: Color::from_rgb8(0x34, 0x3f, 0x58),
            width: 1.0,
            radius: 10.0.into(),
        },
        text_color: TEXT_SECONDARY,
        selected_text_color: TEXT_PRIMARY,
        selected_background: Background::Color(Color::from_rgba(0.69, 0.59, 0.98, 0.22)),
        shadow: soft_shadow(),
    }
}

pub fn scrollbar_style(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let thumb_color = match status {
        scrollable::Status::Hovered { .. } => Color::from_rgb8(0x3f, 0x49, 0x64),
        scrollable::Status::Dragged { .. } => Color::from_rgb8(0x52, 0x5f, 0x80),
        _ => Color::from_rgb8(0x2a, 0x31, 0x44),
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(thumb_color),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(BG_SURFACE),
            border: Border {
                color: BORDER_STRONG,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Default::default(),
            icon: TEXT_PRIMARY,
        },
    }
}

pub fn quiz_option_style(
    selected: bool,
    reveal_state: Option<bool>,
    pulse: f32,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = pulse.clamp(0.0, 1.0);
    move |_theme: &Theme, status: button::Status| {
        let (bg, border_color, text_color) = match reveal_state {
            Some(true) => (
                Color {
                    r: 0x16 as f32 / 255.0,
                    g: 0x2e as f32 / 255.0,
                    b: 0x22 as f32 / 255.0,
                    a: 0.45 + 0.45 * p,
                },
                Color {
                    r: 0x4a as f32 / 255.0,
                    g: 0xde as f32 / 255.0,
                    b: 0x80 as f32 / 255.0,
                    a: 0.45 + 0.45 * p,
                },
                TEXT_PRIMARY,
            ),
            Some(false) => (
                Color {
                    r: 0x35 as f32 / 255.0,
                    g: 0x18 as f32 / 255.0,
                    b: 0x1d as f32 / 255.0,
                    a: 0.45 + 0.45 * p,
                },
                Color {
                    r: 0xf8 as f32 / 255.0,
                    g: 0x71 as f32 / 255.0,
                    b: 0x71 as f32 / 255.0,
                    a: 0.45 + 0.45 * p,
                },
                TEXT_PRIMARY,
            ),
            None if selected => (
                Color::from_rgba8(0xb8, 0xa6, 0xf2, 0.14),
                ACCENT,
                TEXT_PRIMARY,
            ),
            None => match status {
                button::Status::Hovered => (BG_SURFACE_ALT, BORDER_CONTROL_HOVER, TEXT_PRIMARY),
                _ => (BG_SIDEBAR, BORDER_CONTROL, TEXT_SECONDARY),
            },
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border_color,
                width: if reveal_state.is_some() || selected { 1.4 } else { 1.0 },
                radius: 9.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn feedback_banner_style(correct: bool, pulse: f32) -> impl Fn(&Theme) -> container::Style {
    let p = pulse.clamp(0.0, 1.0);
    move |_theme: &Theme| {
        let (bg, border_color) = if correct {
            (
                Color {
                    r: 0x12 as f32 / 255.0,
                    g: 0x2a as f32 / 255.0,
                    b: 0x1f as f32 / 255.0,
                    a: 0.25 + 0.65 * p,
                },
                Color {
                    r: 0x4a as f32 / 255.0,
                    g: 0xde as f32 / 255.0,
                    b: 0x80 as f32 / 255.0,
                    a: 0.2 + 0.5 * p,
                },
            )
        } else {
            (
                Color {
                    r: 0x30 as f32 / 255.0,
                    g: 0x17 as f32 / 255.0,
                    b: 0x1c as f32 / 255.0,
                    a: 0.25 + 0.65 * p,
                },
                Color {
                    r: 0xf8 as f32 / 255.0,
                    g: 0x71 as f32 / 255.0,
                    b: 0x71 as f32 / 255.0,
                    a: 0.2 + 0.5 * p,
                },
            )
        };
        container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid_font_magic(bytes: &[u8]) -> bool {
        bytes.len() > 1024
            && (bytes.starts_with(&[0x00, 0x01, 0x00, 0x00])
                || bytes.starts_with(b"OTTO")
                || bytes.starts_with(b"ttcf"))
    }

    #[test]
    fn bundled_fonts_are_valid_ttf_and_non_empty() {
        assert!(is_valid_font_magic(FONT_UI_REGULAR_BYTES));
        assert!(is_valid_font_magic(FONT_UI_MEDIUM_BYTES));
        assert!(is_valid_font_magic(FONT_UI_SEMIBOLD_BYTES));
        assert!(is_valid_font_magic(FONT_UI_BOLD_BYTES));
        assert!(is_valid_font_magic(FONT_MONO_BYTES));
        assert_eq!(FONT_UI.weight, Weight::Medium);
    }

    #[test]
    fn dropdown_menu_uses_elevated_tint_not_solid_accent_and_has_shadow() {
        let style = pick_list_menu_style(&kayriva_theme());
        assert!(
            style.shadow.blur_radius >= 12.0,
            "dropdown menu must have a soft shadow, got {}",
            style.shadow.blur_radius
        );
        assert_eq!(
            style.selected_text_color, TEXT_PRIMARY,
            "selected dropdown row must keep light text on subtle tint"
        );
    }
}
