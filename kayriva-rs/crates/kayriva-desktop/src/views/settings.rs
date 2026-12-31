use crate::app::KayrivaApp;
use crate::i18n::t;
use crate::icons::{extension_logo_icon, svg_icon};
use crate::state::{
    ConnectionsSubTab, GeneralSubTab, GuideSubTab, Message, SettingsSection, UsagePeriod,
    DEFAULT_SKILLS,
};
use crate::theme;
use crate::views::models::view_models_page;
use iced::widget::{
    button, checkbox, column, container, mouse_area, row, rule, scrollable, slider, space, stack,
    text, text_editor, text_input, toggler, Column,
};
use iced::{Alignment, Element, Length, Padding};
use kayriva_core::{
    assess_extension_trust, assess_mcp_spec_trust, assess_skill_trust, TrustAssessment,
    TrustTier,
};
use std::collections::BTreeSet;

fn trust_pill<'a>(assessment: &TrustAssessment) -> Element<'a, Message> {
    let (icon_name, color) = match assessment.tier {
        TrustTier::Verified => ("check-circle", "#4ade80"),
        TrustTier::Official => ("shield", "#b8a6f2"),
        TrustTier::Community => ("info", "#8f98ad"),
        TrustTier::Caution => ("shield", "#efb366"),
    };
    let text_color = match assessment.tier {
        TrustTier::Verified => theme::DIFF_ADD,
        TrustTier::Official => theme::ACCENT,
        TrustTier::Community => theme::TEXT_MUTED,
        TrustTier::Caution => iced::Color::from_rgb8(0xef, 0xb3, 0x66),
    };
    container(
        row![
            svg_icon(icon_name, color, 11.0),
            text(assessment.label.clone())
                .size(10)
                .font(theme::FONT_UI_MEDIUM)
                .color(text_color),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([2, 6])
    .style(theme::badge_style)
    .into()
}

fn form_row<'a>(label_txt: &'a str, control: Element<'a, Message>) -> Element<'a, Message> {
    row![
        text(label_txt)
            .size(13)
            .font(theme::FONT_UI_MEDIUM)
            .color(theme::TEXT_SECONDARY),
        space::horizontal(),
        control,
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .into()
}

fn slider_readout<'a>(val: String) -> Element<'a, Message> {
    container(
        text(val)
            .size(12)
            .font(theme::FONT_UI_MEDIUM)
            .color(theme::ACCENT),
    )
    .padding([4, 10])
    .style(theme::mono_pill_style)
    .into()
}

pub fn view_settings_overlay(app: &KayrivaApp) -> Element<'_, Message> {
    let lang = &app.settings.language;
    let head = row![
        text(t(lang, "Ayarlar"))
            .size(17)
            .font(theme::FONT_UI_SEMIBOLD)
            .color(theme::TEXT_PRIMARY),
        space::horizontal(),
        container(text("Esc").size(10.5).font(theme::FONT_MONO).color(theme::TEXT_MUTED))
            .padding([2, 6])
            .style(theme::mono_pill_style),
        button(svg_icon("close", "#9aa4ba", 15.0))
            .padding([5, 8])
            .style(theme::ghost_button_style(false))
            .on_press(Message::CloseSettings),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let nav_items = [
        (SettingsSection::General, t(lang, "Genel"), "settings"),
        (SettingsSection::Models, t(lang, "Modeller"), "models"),
        (SettingsSection::Connections, t(lang, "Bağlantılar"), "tools"),
        (SettingsSection::Team, t(lang, "İş bölümü"), "team"),
        (SettingsSection::Usage, t(lang, "Kullanım"), "chart"),
        (SettingsSection::About, t(lang, "Hakkında"), "info"),
        (SettingsSection::Guide, t(lang, "Nasıl kullanılır"), "book"),
    ];

    let mut nav = Column::new().spacing(4).width(168);
    for (sec, label, icon_name) in nav_items {
        let active = app.settings_section == sec;
        nav = nav.push(
            button(
                row![
                    svg_icon(icon_name, if active { "#cbb8f4" } else { "#9aa4ba" }, 15.0),
                    text(label).size(13).font(if active {
                        theme::FONT_UI_MEDIUM
                    } else {
                        theme::FONT_UI
                    }),
                ]
                .spacing(9)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(theme::settings_nav_style(active))
            .on_press(Message::OpenSettings(sec)),
        );
    }

    let body: Element<'_, Message> = match app.settings_section {
        SettingsSection::General => view_general(app),
        SettingsSection::Models => view_models_page(app),
        SettingsSection::Connections => view_connections(app),
        SettingsSection::Team => view_team(app),
        SettingsSection::Usage => view_usage(app),
        SettingsSection::About => view_about(app),
        SettingsSection::Guide => view_guide(app),
    };

    let download_log_drawer: Element<'_, Message> = if app.download_log.is_empty() {
        space::vertical().height(0.0).into()
    } else {
        let last_line = app.download_log.last().map(|s| s.as_str()).unwrap_or("");
        let mut drawer_col = Column::new().spacing(4).push(
            row![
                button(
                    row![
                        svg_icon("terminal", "#b8a6f2", 12.5),
                        text(if app.download_log_open {
                            "İndirme günlüğü".to_string()
                        } else {
                            format!("Günlük: {last_line}")
                        })
                        .size(11.5)
                        .font(theme::FONT_MONO)
                        .color(theme::TEXT_SECONDARY),
                        svg_icon(
                            if app.download_log_open {
                                "chevron-down"
                            } else {
                                "chevron-right"
                            },
                            "#636b7e",
                            11.0,
                        ),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([3, 6])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ToggleDownloadLogDrawer),
                button(text("Temizle").size(11).color(theme::TEXT_DIM))
                    .padding([2, 7])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::ClearDownloadLog),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        if app.download_log_open {
            let mut lines_col = Column::new().spacing(2);
            for line in app.download_log.iter().rev().take(12).rev() {
                lines_col = lines_col.push(
                    text(line)
                        .size(11)
                        .font(theme::FONT_MONO)
                        .color(theme::TEXT_MUTED),
                );
            }
            drawer_col = drawer_col.push(
                scrollable(container(lines_col).padding([4, 6]).width(Length::Fill))
                    .height(Length::Fixed(110.0)),
            );
        }
        container(drawer_col)
            .padding([6, 10])
            .width(Length::Fill)
            .style(theme::reasoning_box_style)
            .into()
    };

    let overlay_card = mouse_area(
        container(
            column![
                head,
                rule::horizontal(1),
                row![
                    nav,
                    rule::vertical(1),
                    container(body)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .padding([2, 8]),
                ]
                .spacing(16)
                .height(Length::Fill),
                download_log_drawer,
            ]
            .spacing(12)
            .padding(20),
        )
        .max_width(980)
        .max_height(680)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::settings_overlay_style),
    )
    .on_press(Message::Noop);

    let base: Element<'_, Message> = mouse_area(
        container(overlay_card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(28)
            .style(theme::backdrop_style),
    )
    .on_press(Message::CloseSettings)
    .into();

    if app.show_add_remote_server {
        stack![base, view_remote_add_modal(app)].into()
    } else {
        base
    }
}

fn view_general(app: &KayrivaApp) -> Element<'_, Message> {
    let lang = &app.settings.language;
    let tabs = container(
        row![
            button(text(t(lang, "Temel")).size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.general_sub_tab == GeneralSubTab::Basic))
                .on_press(Message::SelectGeneralSubTab(GeneralSubTab::Basic)),
            button(text(t(lang, "Bellek ve Hız")).size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.general_sub_tab == GeneralSubTab::MemorySpeed))
                .on_press(Message::SelectGeneralSubTab(GeneralSubTab::MemorySpeed)),
            button(text(t(lang, "Uzak GPU")).size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.general_sub_tab == GeneralSubTab::RemoteGpu))
                .on_press(Message::SelectGeneralSubTab(GeneralSubTab::RemoteGpu)),
            button(text("Magnitude").size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.general_sub_tab == GeneralSubTab::Magnitude))
                .on_press(Message::SelectGeneralSubTab(GeneralSubTab::Magnitude)),
            button(text(t(lang, "Gizlilik ve İstem")).size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.general_sub_tab == GeneralSubTab::PrivacyPrompt))
                .on_press(Message::SelectGeneralSubTab(GeneralSubTab::PrivacyPrompt)),
        ]
        .spacing(2),
    )
    .padding(3)
    .style(theme::segmented_bar_style);

    let tab_body: Element<'_, Message> = match app.general_sub_tab {
        GeneralSubTab::Basic => view_basic_tab(app),
        GeneralSubTab::MemorySpeed => view_memory_speed_tab(app),
        GeneralSubTab::RemoteGpu => view_remote_gpu_tab(app),
        GeneralSubTab::Magnitude => view_magnitude_tab(app),
        GeneralSubTab::PrivacyPrompt => view_privacy_tab(app),
    };

    let footer = row![
        text(&app.status_line).size(12).color(theme::TEXT_MUTED),
        space::horizontal(),
        button(text(t(lang, "Kaydet")).size(12.5).font(theme::FONT_UI_MEDIUM))
            .padding([7, 20])
            .style(theme::primary_button_style)
            .on_press(Message::SaveSettings),
    ]
    .align_y(Alignment::Center);

    column![
        tabs,
        scrollable(container(tab_body).padding(Padding {
            top: 0.0,
            right: 16.0,
            bottom: 10.0,
            left: 0.0,
        }))
        .style(theme::scrollbar_style)
        .height(Length::Fill),
        rule::horizontal(1),
        footer,
    ]
    .spacing(12)
    .height(Length::Fill)
    .into()
}

fn view_basic_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let langs = vec!["Türkçe", "English"];
    let cur_lang = if app.settings.language == "en" {
        "English"
    } else {
        "Türkçe"
    };

    let backends = vec![
        "llama.cpp · GGUF",
        "Transformers",
        "Magnitude",
        "Uzak GPU · Colab / HTTPS",
    ];
    let cur_backend = match app.settings.backend.as_str() {
        "transformers" => "Transformers",
        "magnitude" => "Magnitude",
        "remote" => "Uzak GPU · Colab / HTTPS",
        _ => "llama.cpp · GGUF",
    };

    let residencies = vec![
        "İlk mesajda hazırla",
        "Uygulamayla birlikte",
        "Yanıttan sonra boşalt",
    ];
    let cur_residency = match app.settings.model_residency.as_str() {
        "always" => "Uygulamayla birlikte",
        "release" => "Yanıttan sonra boşalt",
        _ => "İlk mesajda hazırla",
    };

    let approvals = vec![
        "Sormadan uygula",
        "Yalnızca okumalar",
        "Her işlemde sor",
    ];
    let cur_approval = match app.settings.approval_mode.as_str() {
        "auto_reads" => "Yalnızca okumalar",
        "ask" => "Her işlemde sor",
        _ => "Sormadan uygula",
    };

    let displays = vec!["Tamamlanınca", "Akıcı bloklar", "Canlı akış"];
    let cur_display = match app.settings.reply_display.as_str() {
        "blocks" => "Akıcı bloklar",
        "stream" => "Canlı akış",
        _ => "Tamamlanınca",
    };

    let mut col = Column::new().spacing(12);
    col = col.push(
        container(
            column![
                text(t(&app.settings.language, "Dil ve motor"))
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                form_row(
                    t(&app.settings.language, "Dil"),
                    theme::styled_pick_list(langs, Some(cur_lang), |s| {
                        Message::SetLanguage(if s == "English" { "en" } else { "tr" }.to_string())
                    })
                    .width(Length::Fixed(230.0))
                    .into(),
                ),
                form_row(
                    t(&app.settings.language, "Çalışma motoru"),
                    theme::styled_pick_list(backends, Some(cur_backend), |s| {
                        let code = match s {
                            "Transformers" => "transformers",
                            "Magnitude" => "magnitude",
                            "Uzak GPU · Colab / HTTPS" => "remote",
                            _ => "gguf",
                        };
                        Message::SetBackend(code.to_string())
                    })
                    .width(Length::Fixed(230.0))
                    .into(),
                ),
                form_row(
                    t(&app.settings.language, "Çalışma motoru kurulumu"),
                    row![
                        theme::styled_pick_list(
                            vec!["Vulkan", "CPU", "CUDA"],
                            Some(match app.engine_install_backend.as_str() {
                                "cpu" => "CPU",
                                "cuda" => "CUDA",
                                _ => "Vulkan",
                            }),
                            |s| Message::SetEngineInstallBackend(s.to_ascii_lowercase()),
                        )
                        .width(Length::Fixed(104.0)),
                        button(
                            text(if app.local_engine_busy {
                                "…"
                            } else {
                                t(&app.settings.language, "İndir")
                            })
                            .size(12)
                            .font(theme::FONT_UI_MEDIUM),
                        )
                        .padding([6, 12])
                        .style(theme::primary_button_style)
                        .on_press_maybe(if app.local_engine_busy {
                            None
                        } else {
                            Some(Message::InstallLocalEngine)
                        }),
                        button(
                            text(t(&app.settings.language, "Kontrol et"))
                                .size(12)
                                .font(theme::FONT_UI_MEDIUM),
                        )
                        .padding([6, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::CheckLocalEngine),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .into(),
                ),
                container(
                    text(&app.local_engine_status)
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                )
                .padding([2, 0]),
                form_row(
                    "Transformers etkin",
                    toggler(app.settings.transformers_enabled)
                        .on_toggle(|_| Message::ToggleTransformersEnabled)
                        .style(theme::toggler_style)
                        .into(),
                ),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_style),
    );

    let mut behavior_col = column![
        text("Davranış")
            .size(13.5)
            .font(theme::FONT_UI_SEMIBOLD)
            .color(theme::TEXT_PRIMARY),
        form_row(
            "Model hazırlığı",
            theme::styled_pick_list(residencies, Some(cur_residency), |s| {
                let code = match s {
                    "Uygulamayla birlikte" => "always",
                    "Yanıttan sonra boşalt" => "release",
                    _ => "lazy",
                };
                Message::SetModelResidency(code.to_string())
            })
            .width(Length::Fixed(230.0))
            .into(),
        ),
        form_row(
            "İşlem onayı",
            theme::styled_pick_list(approvals, Some(cur_approval), |s| {
                let code = match s {
                    "Yalnızca okumalar" => "auto_reads",
                    "Her işlemde sor" => "ask",
                    _ => "automatic",
                };
                Message::SetApprovalMode(code.to_string())
            })
            .width(Length::Fixed(230.0))
            .into(),
        ),
        form_row(
            "Yanıt görünümü",
            theme::styled_pick_list(displays, Some(cur_display), |s| {
                let code = match s {
                    "Akıcı bloklar" => "blocks",
                    "Canlı akış" => "stream",
                    _ => "complete",
                };
                Message::SetReplyDisplay(code.to_string())
            })
            .width(Length::Fixed(230.0))
            .into(),
        ),
        form_row(
            "Masaüstü bildirimleri",
            toggler(app.settings.desktop_notifications)
                .on_toggle(Message::ToggleDesktopNotifications)
                .style(theme::toggler_style)
                .into(),
        ),
        form_row(
            "Web arama motoru",
            theme::styled_pick_list(
                vec![
                    "Otomatik (DDG + Wiki)",
                    "DuckDuckGo",
                    "Wikipedia",
                    "SearXNG",
                    "Brave Search (API)",
                    "Tavily (API)",
                ],
                Some(match app.settings.web_search_provider.as_str() {
                    "duckduckgo" => "DuckDuckGo",
                    "wikipedia" => "Wikipedia",
                    "searxng" => "SearXNG",
                    "brave" => "Brave Search (API)",
                    "tavily" => "Tavily (API)",
                    _ => "Otomatik (DDG + Wiki)",
                }),
                |label| {
                    let code = match label {
                        "DuckDuckGo" => "duckduckgo",
                        "Wikipedia" => "wikipedia",
                        "SearXNG" => "searxng",
                        "Brave Search (API)" => "brave",
                        "Tavily (API)" => "tavily",
                        _ => "auto",
                    };
                    Message::SetWebSearchProvider(code.to_string())
                },
            )
            .width(Length::Fixed(230.0))
            .into(),
        ),
        if app.settings.web_search_provider == "searxng" {
            Element::from(form_row(
                "SearXNG URL",
                text_input("https://searx.example.com", &app.settings.searxng_url)
                    .on_input(Message::SetSearxngUrl)
                    .size(12.5)
                    .width(Length::Fixed(230.0))
                    .padding([6, 10])
                    .style(theme::input_style)
                    .into(),
            ))
        } else if app.settings.web_search_provider == "brave" {
            Element::from(form_row(
                "Brave API env değişkeni",
                text_input("BRAVE_API_KEY", &app.settings.web_search_api_key_env)
                    .on_input(Message::SetWebSearchApiKeyEnv)
                    .size(12.5)
                    .width(Length::Fixed(230.0))
                    .padding([6, 10])
                    .style(theme::input_style)
                    .into(),
            ))
        } else if app.settings.web_search_provider == "tavily" {
            Element::from(form_row(
                "Tavily API env değişkeni",
                text_input("TAVILY_API_KEY", &app.settings.web_search_api_key_env)
                    .on_input(Message::SetWebSearchApiKeyEnv)
                    .size(12.5)
                    .width(Length::Fixed(230.0))
                    .padding([6, 10])
                    .style(theme::input_style)
                    .into(),
            ))
        } else {
            Element::from(space::vertical().height(0.0))
        },
        form_row(
            "Araştırma sayfa sayısı",
            row![
                slider(0.0..=10.0, app.settings.web_research_pages.min(10) as f32, |v| {
                    Message::SetWebResearchPages(v.round() as u32)
                })
                .width(Length::Fixed(185.0))
                .style(theme::slider_style),
                slider_readout(if app.settings.web_research_pages == 0 {
                    "Otomatik (10/30sn)".to_string()
                } else {
                    format!("{} sayfa", app.settings.web_research_pages.min(10))
                }),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into(),
        ),
        form_row(
            "Çalışma turu sınırı",
            row![
                slider(4.0..=128.0, app.settings.task_rounds as f32, |v| {
                    Message::SetTaskRounds(v.round() as u32)
                })
                .width(Length::Fixed(185.0))
                .style(theme::slider_style),
                slider_readout(format!("{}", app.settings.task_rounds)),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into(),
        ),
        form_row(
            "Çalışma süresi",
            row![
                slider(1.0..=240.0, app.settings.task_minutes as f32, |v| {
                    Message::SetTaskMinutes(v.round() as u32)
                })
                .width(Length::Fixed(185.0))
                .style(theme::slider_style),
                slider_readout(format!("{} dk", app.settings.task_minutes)),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into(),
        ),
    ]
    .spacing(12);

    if app.settings.remote_enabled {
        behavior_col = behavior_col.push(rule::horizontal(1)).push(
            form_row(
                "Uzak GPU kontrolü",
                row![
                    button(text("Uzakta yükle").size(12))
                        .padding([6, 12])
                        .style(theme::primary_button_style)
                        .on_press(Message::LoadRemoteModel),
                    button(text("Belleği boşalt").size(12))
                        .padding([6, 12])
                        .style(theme::danger_button_style)
                        .on_press(Message::UnloadRemoteModel),
                ]
                .spacing(8)
                .into(),
            ),
        );
    }

    col = col.push(
        container(behavior_col)
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_style),
    );
    col.into()
}

fn view_memory_speed_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let profiles = vec!["Dengeli", "Performans", "Düşük bellek"];
    let cur_profile = match app.settings.memory_profile.as_str() {
        "performance" => "Performans",
        "low_memory" => "Düşük bellek",
        _ => "Dengeli",
    };

    let accels = vec!["GPU + RAM (Hibrit)", "CPU + RAM", "Yalnızca GPU"];
    let cur_accel = match app.settings.acceleration.as_str() {
        "cpu" => "CPU + RAM",
        "gpu" => "Yalnızca GPU",
        _ => "GPU + RAM (Hibrit)",
    };

    let contexts = vec!["Sınırsız", "4096", "8192", "16384", "32768", "65536", "131072"];
    let cur_ctx = match app.settings.context {
        0 => "Sınırsız",
        4096 => "4096",
        8192 => "8192",
        16384 => "16384",
        32768 => "32768",
        65536 => "65536",
        131072 => "131072",
        _ => "16384",
    };

    let replies = vec![
        "Sınırsız", "256", "512", "1024", "2048", "4096", "8192", "16384", "32768", "65536",
    ];
    let cur_reply = match app.settings.max_tokens {
        0 => "Sınırsız",
        256 => "256",
        512 => "512",
        1024 => "1024",
        2048 => "2048",
        4096 => "4096",
        8192 => "8192",
        16384 => "16384",
        32768 => "32768",
        65536 => "65536",
        _ => "Sınırsız",
    };

    let kvs = vec!["FP16 · uyumluluk", "Q8 · dengeli", "Q4 · en az bellek"];
    let cur_kv = match app.settings.kv_cache.as_str() {
        "q8_0" => "Q8 · dengeli",
        "q4_0" => "Q4 · en az bellek",
        _ => "FP16 · uyumluluk",
    };

    let hw = app.active_hardware();
    let (max_ram, max_vram, max_threads) = hw.slider_bounds();
    let clamped_ram = (app.settings.ram_budget_gb as f32).clamp(0.0, max_ram);
    let clamped_vram = (app.settings.vram_budget_gb as f32).clamp(0.0, max_vram);
    let clamped_threads = (app.settings.threads as f32).clamp(1.0, max_threads);

    let gpu_label = if app.settings.gpu_layers < 0 {
        "Otomatik".to_string()
    } else {
        format!("{}", app.settings.gpu_layers)
    };
    let ram_label = if app.settings.ram_budget_gb <= 0.0 {
        format!("Otomatik ({:.0} GB)", hw.ram_total_gb)
    } else {
        format!("{:.0} / {:.0} GB", clamped_ram, hw.ram_total_gb)
    };
    let vram_label = if hw.vram_total_gb < 0.5 {
        "GPU yok".to_string()
    } else if app.settings.vram_budget_gb <= 0.0 {
        format!("Otomatik ({:.0} GB)", hw.vram_total_gb)
    } else {
        format!("{:.0} / {:.0} GB", clamped_vram, hw.vram_total_gb)
    };
    let threads_label = format!("{:.0} / {}", clamped_threads, hw.cpu_threads.max(1));

    let gpu_summary = match &hw.gpu_name {
        Some(name) if hw.vram_total_gb >= 0.5 => {
            format!("{name} · {:.1} / {:.1} GB VRAM", hw.vram_used_gb, hw.vram_total_gb)
        }
        Some(name) => name.clone(),
        None => "GPU algılanmadı (CPU + RAM)".to_string(),
    };
    let ram_summary = if hw.ram_total_gb > 0.0 {
        format!(
            "{:.1} / {:.1} GB ({:.1} GB boş)",
            hw.ram_used_gb, hw.ram_total_gb, hw.ram_free_gb
        )
    } else {
        "Bilinmiyor".to_string()
    };

    let hw_card = container(
        column![
            row![
                container(
                    text(if hw.is_remote {
                        format!("Uzak GPU · {}", hw.source_label)
                    } else {
                        "Yerel makine".to_string()
                    })
                    .size(11)
                    .font(theme::FONT_UI_MEDIUM)
                    .color(if hw.is_remote { theme::ACCENT } else { theme::TEXT_SECONDARY }),
                )
                .padding([3, 9])
                .style(if hw.is_remote {
                    theme::accent_badge_style
                } else {
                    theme::badge_style
                }),
                space::horizontal(),
                button(
                    row![
                        svg_icon("refresh", "#c7cedc", 12.0),
                        text("Yenile").size(11.5).font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([4, 10])
                .style(theme::secondary_button_style)
                .on_press(Message::RefreshHardware),
            ]
            .align_y(Alignment::Center),
            row![
                column![
                    text("RAM").size(11).color(theme::TEXT_DIM),
                    text(ram_summary).size(12.5).font(theme::FONT_UI_MEDIUM).color(theme::TEXT_PRIMARY),
                ]
                .spacing(2)
                .width(Length::Fill),
                column![
                    text("GPU / VRAM").size(11).color(theme::TEXT_DIM),
                    text(gpu_summary).size(12.5).font(theme::FONT_UI_MEDIUM).color(theme::TEXT_PRIMARY),
                ]
                .spacing(2)
                .width(Length::Fill),
                column![
                    text("CPU").size(11).color(theme::TEXT_DIM),
                    text(format!("{} iş parçacığı", hw.cpu_threads))
                        .size(12.5)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(theme::TEXT_PRIMARY),
                ]
                .spacing(2),
            ]
            .spacing(16),
            rule::horizontal(1),
            row![
                row![
                    text(t(&app.settings.language, "Yerel motor"))
                        .size(11.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_SECONDARY),
                    button(
                        text(t(&app.settings.language, "Yükle"))
                            .size(11.5)
                            .font(theme::FONT_UI_MEDIUM),
                    )
                    .padding([5, 10])
                    .style(theme::primary_button_style)
                    .on_press_maybe(if app.local_engine_busy {
                        None
                    } else {
                        Some(Message::LoadLocalModel)
                    }),
                    button(
                        text(t(&app.settings.language, "Boşalt"))
                            .size(11.5)
                            .font(theme::FONT_UI_MEDIUM),
                    )
                    .padding([5, 10])
                    .style(theme::danger_button_style)
                    .on_press(Message::UnloadLocalModel),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .width(Length::Fill),
                row![
                    text(t(&app.settings.language, "Uzak GPU"))
                        .size(11.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_SECONDARY),
                    button(
                        text(t(&app.settings.language, "Yükle"))
                            .size(11.5)
                            .font(theme::FONT_UI_MEDIUM),
                    )
                    .padding([5, 10])
                    .style(theme::primary_button_style)
                    .on_press(Message::LoadRemoteModel),
                    button(
                        text(t(&app.settings.language, "Boşalt"))
                            .size(11.5)
                            .font(theme::FONT_UI_MEDIUM),
                    )
                    .padding([5, 10])
                    .style(theme::danger_button_style)
                    .on_press(Message::UnloadRemoteModel),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .padding([14, 16])
    .width(Length::Fill)
    .style(theme::card_style);

    column![
        hw_card,
        container(
            column![
            text("Donanım ve bellek yerleşimi")
                .size(13.5)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
            form_row(
                "Bellek yaklaşımı",
                theme::styled_pick_list(profiles, Some(cur_profile), |s| {
                    let code = match s {
                        "Performans" => "performance",
                        "Düşük bellek" => "low_memory",
                        _ => "balanced",
                    };
                    Message::SetMemoryProfile(code.to_string())
                })
                .width(Length::Fixed(230.0))
                .into(),
            ),
            form_row(
                "Bellek kullanımı",
                theme::styled_pick_list(accels, Some(cur_accel), |s| {
                    let code = match s {
                        "CPU + RAM" => "cpu",
                        "Yalnızca GPU" => "gpu",
                        _ => "hybrid",
                    };
                    Message::SetAcceleration(code.to_string())
                })
                .width(Length::Fixed(230.0))
                .into(),
            ),
            form_row(
                "GPU katmanı",
                row![
                    slider(-1.0..=99.0, app.settings.gpu_layers as f32, |v| {
                        Message::SetGpuLayers(v.round() as i32)
                    })
                    .width(Length::Fixed(185.0))
                    .style(theme::slider_style),
                    slider_readout(gpu_label),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
            ),
            form_row(
                "RAM sınırı",
                row![
                    slider(0.0..=max_ram, clamped_ram, |v| {
                        Message::SetRamBudget(v.round() as f64)
                    })
                    .width(Length::Fixed(185.0))
                    .style(theme::slider_style),
                    slider_readout(ram_label),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
            ),
            form_row(
                "VRAM sınırı",
                row![
                    slider(0.0..=max_vram, clamped_vram, |v| {
                        Message::SetVramBudget(v.round() as f64)
                    })
                    .width(Length::Fixed(185.0))
                    .style(theme::slider_style),
                    slider_readout(vram_label),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
            ),
            rule::horizontal(1),
            form_row(
                "Bağlam (token)",
                theme::styled_pick_list(contexts, Some(cur_ctx), |s| {
                    let v = if s == "Sınırsız" { 0 } else { s.parse().unwrap_or(16384) };
                    Message::SetContext(v)
                })
                .width(Length::Fixed(230.0))
                .into(),
            ),
            form_row(
                "Yanıt sınırı (token)",
                row![
                    theme::styled_pick_list(replies, Some(cur_reply), |s| {
                        let v = if s == "Sınırsız" {
                            0
                        } else {
                            s.parse().unwrap_or(0)
                        };
                        Message::SetMaxTokens(v)
                    })
                    .width(Length::Fixed(130.0)),
                    text_input(
                        "0 = sınırsız",
                        &if app.settings.max_tokens == 0 {
                            String::new()
                        } else {
                            app.settings.max_tokens.to_string()
                        },
                    )
                    .on_input(|s| {
                        let v = s.trim().parse::<u32>().unwrap_or(0);
                        Message::SetMaxTokens(v)
                    })
                    .size(12)
                    .width(Length::Fixed(92.0))
                    .padding([6, 8])
                    .style(theme::input_style),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into(),
            ),
            form_row(
                "KV önbellek (GGUF)",
                theme::styled_pick_list(kvs, Some(cur_kv), |s| {
                    let code = match s {
                        "Q8 · dengeli" => "q8_0",
                        "Q4 · en az bellek" => "q4_0",
                        _ => "f16",
                    };
                    Message::SetKvCache(code.to_string())
                })
                .width(Length::Fixed(230.0))
                .into(),
            ),
            form_row(
                "CPU iş parçacığı",
                row![
                    slider(1.0..=max_threads, clamped_threads, |v| {
                        Message::SetThreads(v.round() as u32)
                    })
                    .width(Length::Fixed(185.0))
                    .style(theme::slider_style),
                    slider_readout(threads_label),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
            ),
            form_row(
                "Sıcaklık",
                row![
                    slider(0.0..=2.0, app.settings.temperature as f32, |v| {
                        Message::SetTemperature(((v * 10.0).round() / 10.0) as f64)
                    })
                    .step(0.1_f32)
                    .width(Length::Fixed(185.0))
                    .style(theme::slider_style),
                    slider_readout(format!("{:.1}", app.settings.temperature)),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .into(),
            ),
            form_row(
                "Görsel projektörü (mmproj)",
                text_input("Eşleşen mmproj dosya yolu…", &app.settings.mmproj_path)
                    .on_input(Message::MmprojPathChanged)
                    .size(13)
                    .width(Length::Fixed(300.0))
                    .padding([7, 10])
                    .style(theme::input_style)
                    .into(),
            ),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_style),
    ]
    .spacing(12)
    .into()
}

fn view_magnitude_tab(app: &KayrivaApp) -> Element<'_, Message> {
    column![
        row![
            text("Magnitude").size(16).color(theme::TEXT_PRIMARY),
            space::horizontal(),
            toggler(app.settings.magnitude_enabled)
                .label(if app.settings.magnitude_enabled { "Açık" } else { "Kapalı" })
                .on_toggle(|_| Message::ToggleMagnitudeEnabled)
                .style(theme::toggler_style),
        ]
        .align_y(Alignment::Center),
        container(
            column![
                form_row(
                    "Sunucu adresi",
                    text_input("http://127.0.0.1:10100", &app.settings.magnitude_url)
                        .on_input(Message::MagnitudeUrlChanged)
                        .size(13)
                        .width(Length::Fixed(300.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                form_row(
                    "Model adı",
                    text_input("qwen3-coder", &app.settings.magnitude_model)
                        .on_input(Message::MagnitudeModelChanged)
                        .size(13)
                        .width(Length::Fixed(300.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_style),
    ]
    .spacing(12)
    .into()
}

fn view_privacy_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let char_count = app.settings.system_prompt.chars().count();
    container(
        column![
            form_row(
                "Çevrimdışı mod",
                toggler(app.settings.offline)
                    .label("Dış ağ isteklerini engelle")
                    .on_toggle(|_| Message::ToggleOffline)
                    .style(theme::toggler_style)
                    .into(),
            ),
            rule::horizontal(1),
            column![
                row![
                    text("Sistem istemi")
                        .size(13)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(theme::TEXT_SECONDARY),
                    space::horizontal(),
                    container(
                        text(format!("{char_count} karakter"))
                            .size(11)
                            .font(theme::FONT_UI_MEDIUM)
                            .color(theme::TEXT_MUTED),
                    )
                    .padding([2, 8])
                    .style(theme::mono_pill_style),
                ]
                .align_y(Alignment::Center),
                container(
                    text_editor(&app.system_prompt_editor)
                        .placeholder("Her sohbette uygulanacak kalıcı talimatları yaz…")
                        .on_action(Message::SystemPromptEditorAction)
                        .font(theme::FONT_UI)
                        .size(13)
                        .height(Length::Fixed(170.0))
                        .padding(12)
                        .style(theme::borderless_editor_style),
                )
                .width(Length::Fill)
                .style(theme::editor_box_style),
            ]
            .spacing(8),
        ]
        .spacing(16),
    )
    .padding(18)
    .width(Length::Fill)
    .style(theme::card_style)
    .into()
}

fn view_remote_add_modal(app: &KayrivaApp) -> Element<'_, Message> {
    let modal_card = mouse_area(
        container(
            column![
                row![
                    text("Uzak GPU sunucusu ekle")
                        .size(16)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    button(svg_icon("close", "#9aa4ba", 14.0))
                        .padding([4, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::ToggleAddRemoteServer),
                ]
                .align_y(Alignment::Center),
                row![
                    button(
                        row![
                            svg_icon("folder", "#c7cedc", 13.0),
                            text("Colab defterini aç").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 11])
                    .style(theme::secondary_button_style)
                    .on_press(Message::OpenColabFolder),
                    button(
                        row![
                            svg_icon("copy", "#c7cedc", 13.0),
                            text("Yolu kopyala").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 11])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CopyColabPath),
                    space::horizontal(),
                ]
                .spacing(8),
                rule::horizontal(1),
                form_row(
                    "Colab JSON kartı",
                    row![
                        text_input("{\"kayriva_colab\":1,...}", &app.remote_draft.snippet_input)
                            .on_input(Message::DraftSnippetChanged)
                            .size(13)
                            .width(Length::Fixed(272.0))
                            .padding([7, 10])
                            .style(theme::input_style),
                        button(text("Doldur").size(12).font(theme::FONT_UI_MEDIUM))
                            .padding([7, 12])
                            .style(theme::secondary_button_style)
                            .on_press(Message::ApplyColabSnippet),
                    ]
                    .spacing(6)
                    .into(),
                ),
                form_row(
                    "Bağlantı etiketi",
                    text_input("Örn. Colab A100 / L4", &app.remote_draft.label)
                        .on_input(Message::DraftLabelChanged)
                        .size(13)
                        .width(Length::Fixed(348.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                form_row(
                    "Uzak API adresi",
                    text_input("https://gpu.example.com/v1", &app.remote_draft.base_url)
                        .on_input(Message::DraftBaseUrlChanged)
                        .size(13)
                        .width(Length::Fixed(348.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                form_row(
                    "Uzak model kimliği",
                    text_input("İsteğe bağlı", &app.remote_draft.model)
                        .on_input(Message::DraftModelChanged)
                        .size(13)
                        .width(Length::Fixed(348.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                form_row(
                    "Ortam değişkeni",
                    text_input("KAYRIVA_API_KEY", &app.remote_draft.api_key_env)
                        .on_input(Message::DraftApiKeyEnvChanged)
                        .size(13)
                        .width(Length::Fixed(348.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                form_row(
                    "Oturum anahtarı (RAM)",
                    text_input("Diske yazılmaz", &app.remote_draft.session_key)
                        .on_input(Message::DraftSessionKeyChanged)
                        .size(13)
                        .width(Length::Fixed(348.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ),
                text("HTTPS zorunlu (loopback hariç). Oturum anahtarı yalnızca RAM'de tutulur.")
                    .size(11.5)
                    .color(theme::TEXT_DIM),
                rule::horizontal(1),
                row![
                    space::horizontal(),
                    button(text("Vazgeç").size(12.5).font(theme::FONT_UI_MEDIUM))
                        .padding([7, 14])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ToggleAddRemoteServer),
                    button(text("Kaydet").size(12.5).font(theme::FONT_UI_MEDIUM))
                        .padding([7, 18])
                        .style(theme::primary_button_style)
                        .on_press(Message::SaveRemoteServerDraft),
                ]
                .spacing(8),
            ]
            .spacing(12)
            .padding(22),
        )
        .max_width(620)
        .width(Length::Fill)
        .style(theme::settings_overlay_style),
    )
    .on_press(Message::Noop);

    mouse_area(
        container(modal_card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(28)
            .style(theme::backdrop_style),
    )
    .on_press(Message::ToggleAddRemoteServer)
    .into()
}

fn view_remote_gpu_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let mut col = Column::new().spacing(12);
    col = col.push(
        row![
            text("Uzak GPU")
                .size(16)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
            space::horizontal(),
            button(
                row![
                    svg_icon("folder", "#c7cedc", 13.0),
                    text("Colab defterini aç").size(11.5).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([5, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::OpenColabFolder),
            button(svg_icon("copy", "#9aa4ba", 13.0))
                .padding([5, 8])
                .style(theme::secondary_button_style)
                .on_press(Message::CopyColabPath),
            toggler(app.settings.remote_enabled)
                .label(if app.settings.remote_enabled { "Açık" } else { "Kapalı" })
                .on_toggle(|_| Message::ToggleRemoteEnabled)
                .style(theme::toggler_style),
            button(text("+ Sunucu ekle").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::primary_button_style)
                .on_press(Message::ToggleAddRemoteServer),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    if !app.remote_status_note.is_empty() {
        col = col.push(
            container(
                row![
                    text(&app.remote_status_note).size(12).color(theme::ACCENT),
                    space::horizontal(),
                    button(svg_icon("close", "#cbb8f4", 12.0))
                        .padding([2, 5])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::DismissNotice),
                ]
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .width(Length::Fill)
            .style(theme::accent_badge_style),
        );
    }

    if app.settings.remote_servers.len() >= 2 {
        col = col.push(
            container(
                row![
                    svg_icon("check-circle", "#4ade80", 13.5),
                    text(format!(
                        "Çoklu sunucu havuzu etkin ({} sunucu): /swarm ve /teamwork alt ajanları bu sunuculara otomatik paralel dağıtılır.",
                        app.settings.remote_servers.len()
                    ))
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::badge_style),
        );
    }

    if app.settings.remote_servers.is_empty() {
        col = col.push(
            container(
                column![
                    text("Kayıtlı uzak sunucu yok")
                        .size(14)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    text("Colab bağlantısını `+ Sunucu ekle` penceresinden JSON kartı veya elle ekleyebilirsin.")
                        .size(12.5)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(4),
            )
            .padding(20)
            .width(Length::Fill)
            .style(theme::card_style),
        );
    } else {
        for srv in &app.settings.remote_servers {
            let active = app.settings.remote_active_server == srv.id;
            col = col.push(
                container(
                    column![
                        row![
                            text(&srv.label)
                                .size(14)
                                .font(theme::FONT_UI_SEMIBOLD)
                                .color(theme::TEXT_PRIMARY),
                            if active {
                                container(text("Etkin").size(10.5).font(theme::FONT_UI_MEDIUM).color(theme::ACCENT))
                                    .padding([2, 7])
                                    .style(theme::accent_badge_style)
                            } else {
                                container(text("Kayıtlı").size(10.5).color(theme::TEXT_MUTED))
                                    .padding([2, 7])
                                    .style(theme::badge_style)
                            },
                            space::horizontal(),
                            button(text("Seç").size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([4, 10])
                                .style(theme::pill_button_style(active))
                                .on_press(Message::SelectRemoteServer(srv.id.clone())),
                            button(text("Tara").size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([4, 10])
                                .style(theme::secondary_button_style)
                                .on_press(Message::ScanRemoteModels(srv.id.clone())),
                            button(text("Test et").size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([4, 10])
                                .style(theme::secondary_button_style)
                                .on_press(Message::TestRemoteServer(srv.id.clone())),
                            button(text("Sil").size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([4, 10])
                                .style(theme::danger_button_style)
                                .on_press(Message::DeleteRemoteServer(srv.id.clone())),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                        text(&srv.base_url).size(11.5).font(theme::FONT_MONO).color(theme::TEXT_MUTED),
                        text(if srv.model.is_empty() {
                            "Model seçilmedi"
                        } else {
                            &srv.model
                        })
                        .size(11.5)
                        .color(theme::TEXT_DIM),
                    ]
                    .spacing(5),
                )
                .padding(14)
                .width(Length::Fill)
                .style(theme::card_style),
            );
        }
    }

    col.into()
}

fn view_connections(app: &KayrivaApp) -> Element<'_, Message> {
    let tabs = container(
        row![
            button(text("Bağlantılarım").size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.connections_sub_tab == ConnectionsSubTab::Installed))
                .on_press(Message::SelectConnectionsSubTab(ConnectionsSubTab::Installed)),
            button(
                text(format!("Eklenti kütüphanesi ({})", app.extension_catalog.len()))
                    .size(12.5)
                    .font(theme::FONT_UI_MEDIUM),
            )
            .padding([6, 12])
            .style(theme::segmented_tab_style(app.connections_sub_tab == ConnectionsSubTab::Library))
            .on_press(Message::SelectConnectionsSubTab(ConnectionsSubTab::Library)),
            button(text("Beceriler").size(12.5).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::segmented_tab_style(app.connections_sub_tab == ConnectionsSubTab::Skills))
                .on_press(Message::SelectConnectionsSubTab(ConnectionsSubTab::Skills)),
        ]
        .spacing(2),
    )
    .padding(3)
    .style(theme::segmented_bar_style);

    let mut col = Column::new().spacing(12).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 16.0,
        bottom: 8.0,
        left: 0.0,
    });
    col = col.push(
        row![
            column![
                text("Bağlantılar")
                    .size(17)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                text("Yerel araçlar, MCP sunucuları ve beceri kılavuzları")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(2),
            space::horizontal(),
            if app.connections_sub_tab == ConnectionsSubTab::Installed {
                row![
                    button(
                        row![
                            svg_icon("folder", "#c7cedc", 13.0),
                            text("Yerelden içe aktar").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 11])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ImportLocalMcpConfigs),
                    button(text(if app.show_add_mcp { "İptal" } else { "+ Özel bağlantı" }).size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 12])
                        .style(theme::primary_button_style)
                        .on_press(Message::ToggleAddMcp),
                ]
                .spacing(6)
                .into()
            } else if app.connections_sub_tab == ConnectionsSubTab::Library {
                Element::from(
                    button(
                        row![
                            svg_icon("globe", "#0b0d12", 13.0),
                            text(if app.mcp_registry_loading {
                                "Çekiliyor…"
                            } else {
                                "Resmi Dizinden çek"
                            })
                            .size(12)
                            .font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 12])
                    .style(theme::primary_button_style)
                    .on_press(Message::FetchMcpRegistry),
                )
            } else {
                Element::from(
                    button(
                        row![
                            svg_icon("refresh", "#c7cedc", 13.0),
                            text("Yenile").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 12])
                    .style(theme::secondary_button_style)
                    .on_press(Message::RefreshSkills),
                )
            },
        ]
        .align_y(Alignment::Center),
    );
    col = col.push(tabs);

    if !app.remote_status_note.is_empty() {
        col = col.push(
            container(
                row![
                    text(&app.remote_status_note).size(12).color(theme::ACCENT),
                    space::horizontal(),
                    button(svg_icon("close", "#cbb8f4", 12.0))
                        .padding([2, 5])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::DismissNotice),
                ]
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .width(Length::Fill)
            .style(theme::accent_badge_style),
        );
    }

    match app.connections_sub_tab {
        ConnectionsSubTab::Installed => {
            if app.show_add_mcp {
                let transports = vec!["stdio", "http"];
                let cur_t = if app.mcp_draft.transport == "http" { "http" } else { "stdio" };
                col = col.push(
                    container(
                        column![
                            text("Yeni MCP bağlantısı")
                                .size(13.5)
                                .font(theme::FONT_UI_SEMIBOLD)
                                .color(theme::TEXT_PRIMARY),
                            form_row(
                                "Bağlantı adı",
                                text_input("Örn. Blender", &app.mcp_draft.name)
                                    .on_input(Message::McpDraftName)
                                    .size(13)
                                    .width(Length::Fixed(300.0))
                                    .padding([7, 10])
                                    .style(theme::input_style)
                                    .into(),
                            ),
                            form_row(
                                "Taşıma türü",
                                theme::styled_pick_list(transports, Some(cur_t), |s| {
                                    Message::McpDraftTransport(s.to_string())
                                })
                                .width(Length::Fixed(180.0))
                                .into(),
                            ),
                            form_row(
                                if cur_t == "http" { "URL" } else { "Komut" },
                                text_input(
                                    if cur_t == "http" { "https://..." } else { "npx / python3 / binary" },
                                    &app.mcp_draft.endpoint,
                                )
                                .on_input(Message::McpDraftEndpoint)
                                .size(13)
                                .width(Length::Fixed(300.0))
                                .padding([7, 10])
                                .style(theme::input_style)
                                .into(),
                            ),
                            form_row(
                                "Argümanlar",
                                text_input("İsteğe bağlı (boşlukla ayrılmış)", &app.mcp_draft.args)
                                    .on_input(Message::McpDraftArgs)
                                    .size(13)
                                    .width(Length::Fixed(300.0))
                                    .padding([7, 10])
                                    .style(theme::input_style)
                                    .into(),
                            ),
                            row![
                                space::horizontal(),
                                button(text("Bağlantıyı kaydet").size(12).font(theme::FONT_UI_MEDIUM))
                                    .padding([6, 14])
                                    .style(theme::primary_button_style)
                                    .on_press(Message::SaveMcpServerDraft),
                            ],
                        ]
                        .spacing(10),
                    )
                    .padding(16)
                    .width(Length::Fill)
                    .style(theme::card_style),
                );
            }

            if app.settings.mcp_servers.is_empty() {
                col = col.push(
                    container(
                        column![
                            text("Bağlantı yok")
                                .size(14)
                                .font(theme::FONT_UI_SEMIBOLD)
                                .color(theme::TEXT_PRIMARY),
                            text("Eklenti kütüphanesinden tek tıkla ekle veya `+ Özel bağlantı` ile kendi stdio/HTTP sunucunu tanımla.")
                                .size(12.5)
                                .color(theme::TEXT_MUTED),
                        ]
                        .spacing(5),
                    )
                    .padding(20)
                    .width(Length::Fill)
                    .style(theme::card_style),
                );
            } else {
                for (idx, spec) in app.settings.mcp_servers.iter().enumerate() {
                    let name = spec.get("name").and_then(|v| v.as_str()).unwrap_or("MCP");
                    let transport = spec.get("transport").and_then(|v| v.as_str()).unwrap_or("stdio");
                    let enabled = spec.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                    let detail = spec
                        .get("url")
                        .or_else(|| spec.get("command"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let trust = assess_mcp_spec_trust(spec, &app.extension_catalog);
                    col = col.push(
                        container(
                            row![
                                container(extension_logo_icon(transport, name, 18.0))
                                    .padding(7)
                                    .style(theme::badge_style),
                                column![
                                    row![
                                        text(name)
                                            .size(13.5)
                                            .font(theme::FONT_UI_SEMIBOLD)
                                            .color(theme::TEXT_PRIMARY),
                                        container(
                                            text(transport.to_uppercase())
                                                .size(10)
                                                .font(theme::FONT_UI_MEDIUM)
                                                .color(theme::ACCENT),
                                        )
                                        .padding([2, 6])
                                        .style(theme::accent_badge_style),
                                        trust_pill(&trust),
                                    ]
                                    .spacing(8)
                                    .align_y(Alignment::Center),
                                    text(detail).size(11.5).font(theme::FONT_MONO).color(theme::TEXT_MUTED),
                                    text(trust.reason).size(11).color(theme::TEXT_DIM),
                                ]
                                .spacing(2),
                                space::horizontal(),
                                button(text("Test et").size(11.5).font(theme::FONT_UI_MEDIUM))
                                    .padding([5, 10])
                                    .style(theme::secondary_button_style)
                                    .on_press(Message::TestMcpServer(idx)),
                                toggler(enabled)
                                    .on_toggle(move |_| Message::ToggleMcpServer(idx))
                                    .style(theme::toggler_style),
                                button(svg_icon("trash", "#f87171", 14.0))
                                    .padding([5, 7])
                                    .style(theme::danger_button_style)
                                    .on_press(Message::RemoveMcpServer(idx)),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                        )
                        .padding([12, 14])
                        .width(Length::Fill)
                        .style(theme::card_style),
                    );
                }
            }
        }
        ConnectionsSubTab::Library => {
            let mut cat_set = BTreeSet::new();
            for e in &app.extension_catalog {
                if !e.category.is_empty() {
                    cat_set.insert(e.category.clone());
                }
            }
            let mut categories = vec!["Tüm alanlar".to_string()];
            categories.extend(cat_set);
            let cur_cat = if app.extension_category.is_empty() {
                "Tüm alanlar".to_string()
            } else {
                app.extension_category.clone()
            };

            col = col.push(
                row![
                    container(
                        row![
                            svg_icon("search", "#636b7e", 14.0),
                            text_input("Eklenti, yayıncı veya özellik ara…", &app.extension_search)
                                .on_input(Message::ExtensionSearchChanged)
                                .size(13)
                                .padding([7, 4])
                                .style(theme::borderless_input_style),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([1, 12])
                    .width(Length::Fill)
                    .style(theme::search_box_container_style),
                    theme::styled_pick_list(categories, Some(cur_cat), |s| {
                        Message::ExtensionCategoryChanged(if s == "Tüm alanlar" { String::new() } else { s })
                    })
                    .width(Length::Fixed(180.0)),
                    button(
                        row![
                            svg_icon(
                                "shield",
                                if app.only_trusted_extensions {
                                    "#b8a6f2"
                                } else {
                                    "#8f98ad"
                                },
                                12.5,
                            ),
                            text("Yalnızca güvenilir").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 10])
                    .style(theme::pill_button_style(app.only_trusted_extensions))
                    .on_press(Message::ToggleOnlyTrustedExtensions),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );

            let q = app.extension_search.trim().to_lowercase();
            let filtered: Vec<_> = app
                .extension_catalog
                .iter()
                .filter(|e| {
                    let trust_ok = !app.only_trusted_extensions
                        || matches!(
                            assess_extension_trust(e).tier,
                            TrustTier::Verified | TrustTier::Official
                        );
                    trust_ok
                        && (app.extension_category.is_empty() || e.category == app.extension_category)
                        && (q.is_empty()
                            || e.name.to_lowercase().contains(&q)
                            || e.publisher.to_lowercase().contains(&q)
                            || e.description.to_lowercase().contains(&q))
                })
                .collect();

            if filtered.is_empty() {
                col = col.push(
                    container(
                        text("Eşleşen eklenti bulunamadı.")
                            .size(12.5)
                            .color(theme::TEXT_MUTED),
                    )
                    .padding(18)
                    .width(Length::Fill)
                    .style(theme::card_style),
                );
            } else {
                for ext in filtered {
                    let installed = app
                        .settings
                        .mcp_servers
                        .iter()
                        .any(|s| s.get("id").and_then(|v| v.as_str()) == Some(ext.id.as_str()));
                    let trust = assess_extension_trust(ext);
                    col = col.push(
                        container(
                            column![
                                row![
                                    container(extension_logo_icon(&ext.category, &ext.name, 18.0))
                                        .padding(7)
                                        .style(theme::badge_style),
                                    column![
                                        row![
                                            text(&ext.name)
                                                .size(13.5)
                                                .font(theme::FONT_UI_SEMIBOLD)
                                                .color(theme::TEXT_PRIMARY),
                                            container(
                                                text(&ext.category)
                                                    .size(10)
                                                    .font(theme::FONT_UI_MEDIUM)
                                                    .color(theme::ACCENT),
                                            )
                                            .padding([2, 6])
                                            .style(theme::accent_badge_style),
                                            container(
                                                text(if ext.kind.is_empty() { "mcp" } else { &ext.kind })
                                                    .size(10)
                                                    .color(theme::TEXT_MUTED),
                                            )
                                            .padding([2, 6])
                                            .style(theme::badge_style),
                                            trust_pill(&trust),
                                        ]
                                        .spacing(7)
                                        .align_y(Alignment::Center),
                                        text(&ext.publisher).size(11).color(theme::TEXT_DIM),
                                    ]
                                    .spacing(2)
                                    .width(Length::Fill),
                                    if installed {
                                        container(
                                            text("Eklendi")
                                                .size(11.5)
                                                .font(theme::FONT_UI_MEDIUM)
                                                .color(theme::DIFF_ADD),
                                        )
                                        .padding([5, 11])
                                        .style(theme::badge_style)
                                        .into()
                                    } else {
                                        Element::from(
                                            button(text("Ekle").size(12).font(theme::FONT_UI_MEDIUM))
                                                .padding([5, 14])
                                                .style(theme::primary_button_style)
                                                .on_press(Message::InstallExtension(ext.id.clone())),
                                        )
                                    },
                                ]
                                .spacing(10)
                                .align_y(Alignment::Center),
                                text(&ext.description).size(12).color(theme::TEXT_SECONDARY),
                                if !ext.permissions.is_empty() {
                                    text(format!("Erişim: {}", ext.permissions))
                                        .size(11)
                                        .color(theme::TEXT_DIM)
                                } else {
                                    text("").size(1)
                                },
                            ]
                            .spacing(5),
                        )
                        .padding([12, 14])
                        .width(Length::Fill)
                        .style(theme::card_style),
                    );
                }
            }
        }
        ConnectionsSubTab::Skills => {
            col = col.push(
                container(
                    row![
                        svg_icon("info", "#b8a6f2", 13.0),
                        text("Beceriler yalnızca metin kılavuzudur; doğrudan komut veya araç çalıştırma yetkisi vermez.")
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .width(Length::Fill)
                .style(theme::badge_style),
            );
            col = col.push(
                row![
                    container(
                        row![
                            svg_icon("search", "#636b7e", 14.0),
                            text_input("Beceri veya açıklama ara…", &app.skill_search)
                                .on_input(Message::SkillSearchChanged)
                                .size(13)
                                .padding([7, 4])
                                .style(theme::borderless_input_style),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([1, 12])
                    .width(Length::Fill)
                    .style(theme::search_box_container_style),
                    button(
                        row![
                            svg_icon(
                                "shield",
                                if app.only_trusted_skills {
                                    "#b8a6f2"
                                } else {
                                    "#8f98ad"
                                },
                                12.5,
                            ),
                            text("Yalnızca güvenilir").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 10])
                    .style(theme::pill_button_style(app.only_trusted_skills))
                    .on_press(Message::ToggleOnlyTrustedSkills),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
            let sq = app.skill_search.trim().to_lowercase();
            if app.skills_catalog.is_empty() {
                for (id, desc) in DEFAULT_SKILLS {
                    if app.only_trusted_skills {
                        continue;
                    }
                    if !sq.is_empty()
                        && !id.to_lowercase().contains(&sq)
                        && !desc.to_lowercase().contains(&sq)
                    {
                        continue;
                    }
                    let enabled = *app.settings.skill_enabled.get(*id).unwrap_or(&true);
                    col = col.push(
                        container(
                            row![
                                container(extension_logo_icon(desc, id, 16.0))
                                    .padding(6)
                                    .style(theme::badge_style),
                                column![
                                    text(*id)
                                        .size(13.5)
                                        .font(theme::FONT_UI_SEMIBOLD)
                                        .color(theme::TEXT_PRIMARY),
                                    text(*desc).size(12).color(theme::TEXT_MUTED),
                                ]
                                .spacing(3),
                                space::horizontal(),
                                toggler(enabled)
                                    .on_toggle(move |_| Message::ToggleSkill((*id).to_string()))
                                    .style(theme::toggler_style),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                        )
                        .padding([12, 14])
                        .width(Length::Fill)
                        .style(theme::card_style),
                    );
                }
            } else {
                for sk in app.skills_catalog.iter().filter(|s| {
                    let trust = assess_skill_trust(s, &app.verified_skill_hashes);
                    let trust_ok = !app.only_trusted_skills
                        || matches!(trust.tier, TrustTier::Verified | TrustTier::Official);
                    trust_ok
                        && (sq.is_empty()
                            || s.name.to_lowercase().contains(&sq)
                            || s.description.to_lowercase().contains(&sq)
                            || s.category.to_lowercase().contains(&sq))
                }) {
                    let enabled = *app.settings.skill_enabled.get(&sk.id).unwrap_or(&true);
                    let sid = sk.id.clone();
                    let trust = assess_skill_trust(sk, &app.verified_skill_hashes);
                    col = col.push(
                        container(
                            row![
                                container(extension_logo_icon(&sk.category, &sk.name, 16.0))
                                    .padding(6)
                                    .style(theme::badge_style),
                                column![
                                    row![
                                        text(&sk.name)
                                            .size(13.5)
                                            .font(theme::FONT_UI_SEMIBOLD)
                                            .color(theme::TEXT_PRIMARY),
                                        container(
                                            text(&sk.category)
                                                .size(10)
                                                .font(theme::FONT_UI_MEDIUM)
                                                .color(theme::ACCENT),
                                        )
                                        .padding([1, 6])
                                        .style(theme::accent_badge_style),
                                        container(
                                            text(&sk.source).size(10).color(theme::TEXT_DIM),
                                        )
                                        .padding([1, 6])
                                        .style(theme::badge_style),
                                        trust_pill(&trust),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                    text(&sk.description).size(12).color(theme::TEXT_MUTED),
                                    text(trust.reason).size(11).color(theme::TEXT_DIM),
                                ]
                                .spacing(3)
                                .width(Length::Fill),
                                toggler(enabled)
                                    .on_toggle(move |_| Message::ToggleSkill(sid.clone()))
                                    .style(theme::toggler_style),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                        )
                        .padding([12, 14])
                        .width(Length::Fill)
                        .style(theme::card_style),
                    );
                }
            }
        }
    }

    scrollable(col)
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
}

fn view_team(app: &KayrivaApp) -> Element<'_, Message> {
    let modes = vec!["Karşılaştır ve birleştir", "Paralel yanıtlar", "Sıralı devir"];
    let cur_mode = match app.settings.team_mode.as_str() {
        "parallel" => "Paralel yanıtlar",
        "sequential" | "handoff" => "Sıralı devir",
        _ => "Karşılaştır ve birleştir",
    };

    let providers = vec!["Yerel model", "OpenAI API", "Gemini API", "Uyumlu API"];
    let cur_provider = match app.team_draft.provider.as_str() {
        "openai" => "OpenAI API",
        "gemini" => "Gemini API",
        "compatible" => "Uyumlu API",
        _ => "Yerel model",
    };

    let profile_names: Vec<String> = app
        .settings
        .team_profiles
        .iter()
        .enumerate()
        .map(|(i, p)| {
            p.get("name")
                .and_then(|v| v.as_str())
                .map(String::from)
                .unwrap_or_else(|| format!("Profil {}", i + 1))
        })
        .collect();
    let selected_profile_label = app
        .selected_team_index
        .and_then(|i| profile_names.get(i).cloned());
    let name_lookup = profile_names.clone();

    let mut col = Column::new().spacing(12).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 16.0,
        bottom: 8.0,
        left: 0.0,
    });
    col = col.push(
        column![
            text("İş bölümü")
                .size(17)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
            text("Roller, talimatlar ve paralel asistan görevleri")
                .size(12)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(2),
    );

    if !app.remote_status_note.is_empty() {
        col = col.push(
            container(
                row![
                    text(&app.remote_status_note).size(12).color(theme::ACCENT),
                    space::horizontal(),
                    button(svg_icon("close", "#cbb8f4", 12.0))
                        .padding([2, 5])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::DismissNotice),
                ]
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .width(Length::Fill)
            .style(theme::accent_badge_style),
        );
    }

    col = col.push(
        row![
            if !profile_names.is_empty() {
                theme::styled_pick_list(profile_names.clone(), selected_profile_label, move |picked| {
                    let idx = name_lookup.iter().position(|n| n == &picked).unwrap_or(0);
                    Message::SelectTeamProfile(idx)
                })
                .width(Length::Fixed(220.0))
                .into()
            } else {
                Element::from(text("Kayıtlı profil yok").size(12.5).color(theme::TEXT_DIM))
            },
            space::horizontal(),
            button(text("Profili düzenle").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::pill_button_style(app.team_profile_editor_open))
                .on_press(Message::ToggleTeamProfileEditor),
            button(text("+ Yeni profil").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([6, 12])
                .style(theme::primary_button_style)
                .on_press(Message::NewTeamProfile),
            if let Some(idx) = app.selected_team_index {
                button(svg_icon("trash", "#f87171", 14.0))
                    .padding([6, 8])
                    .style(theme::danger_button_style)
                    .on_press(Message::RemoveTeamProfile(idx))
            } else {
                button(text("").size(1)).style(theme::ghost_button_style(false))
            },
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    if app.team_profile_editor_open {
        let mut form = Column::new().spacing(10);
        form = form.push(
            text("Asistan profili")
                .size(13.5)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
        );
        form = form.push(form_row(
            "Asistan adı",
            text_input("Örn. Araştırmacı", &app.team_draft.name)
                .on_input(Message::TeamDraftName)
                .size(13)
                .width(Length::Fixed(310.0))
                .padding([7, 10])
                .style(theme::input_style)
                .into(),
        ));
        form = form.push(form_row(
            "Rol",
            text_input("Örn. Kod inceleyici, editör", &app.team_draft.role)
                .on_input(Message::TeamDraftRole)
                .size(13)
                .width(Length::Fixed(310.0))
                .padding([7, 10])
                .style(theme::input_style)
                .into(),
        ));
        form = form.push(form_row(
            "Çalıştırma sağlayıcısı",
            theme::styled_pick_list(providers, Some(cur_provider), |s| {
                let code = match s {
                    "OpenAI API" => "openai",
                    "Gemini API" => "gemini",
                    "Uyumlu API" => "compatible",
                    _ => "local",
                };
                Message::TeamDraftProvider(code.to_string())
            })
            .width(Length::Fixed(230.0))
            .into(),
        ));

        if app.team_draft.provider == "local" && !app.settings.remote_servers.is_empty() {
            let mut srvs = vec!["Bu bilgisayar".to_string()];
            srvs.extend(app.settings.remote_servers.iter().map(|s| s.label.clone()));
            let cur_srv = if app.team_draft.remote_server.is_empty() {
                "Bu bilgisayar".to_string()
            } else {
                app.team_draft.remote_server.clone()
            };
            form = form.push(form_row(
                "Uzak sunucu",
                theme::styled_pick_list(srvs, Some(cur_srv), |s| {
                    Message::TeamDraftRemoteServer(if s == "Bu bilgisayar" { String::new() } else { s })
                })
                .width(Length::Fixed(230.0))
                .into(),
            ));
        }

        if app.team_draft.provider != "local" {
            form = form.push(form_row(
                "API modeli",
                text_input("Sağlayıcının model kimliği", &app.team_draft.api_model)
                    .on_input(Message::TeamDraftApiModel)
                    .size(13)
                    .width(Length::Fixed(310.0))
                    .padding([7, 10])
                    .style(theme::input_style)
                    .into(),
            ));
            form = form.push(form_row(
                "Anahtar ortam değişkeni",
                text_input("MODEL_API_KEY", &app.team_draft.api_env)
                    .on_input(Message::TeamDraftApiEnv)
                    .size(13)
                    .width(Length::Fixed(310.0))
                    .padding([7, 10])
                    .style(theme::input_style)
                    .into(),
            ));
            if app.team_draft.provider == "compatible" {
                form = form.push(form_row(
                    "Uyumlu API adresi",
                    text_input("https://…/v1", &app.team_draft.api_url)
                        .on_input(Message::TeamDraftApiUrl)
                        .size(13)
                        .width(Length::Fixed(310.0))
                        .padding([7, 10])
                        .style(theme::input_style)
                        .into(),
                ));
            }
        }

        form = form.push(form_row(
            "Talimatlar",
            text_input("Görevlerde uygulanacak talimatlar…", &app.team_draft.instructions)
                .on_input(Message::TeamDraftInstructions)
                .size(13)
                .width(Length::Fixed(310.0))
                .padding([7, 10])
                .style(theme::input_style)
                .into(),
        ));
        form = form.push(row![
            text("Yalnızca devredilen görevlerde uygulanır")
                .size(11.5)
                .color(theme::TEXT_DIM),
            space::horizontal(),
            button(text("Profili kaydet").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([6, 14])
                .style(theme::primary_button_style)
                .on_press(Message::SaveTeamProfile),
        ]);
        col = col.push(
            container(form)
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_style),
        );
    }

    let mut members_col = Column::new().spacing(6);
    if profile_names.is_empty() {
        members_col = members_col.push(
            text("Birlikte çalıştırmak için önce `+ Yeni profil` ile asistan ekle.")
                .size(12)
                .color(theme::TEXT_DIM),
        );
    } else {
        for pname in profile_names {
            let checked = app
                .settings
                .team_selected
                .split(',')
                .any(|s| s.trim() == pname);
            let pname_clone = pname.clone();
            members_col = members_col.push(
                checkbox(checked)
                    .label(pname)
                    .size(15)
                    .text_size(12.5)
                    .on_toggle(move |_| Message::ToggleTeamMember(pname_clone.clone())),
            );
        }
    }

    col = col.push(
        container(
            column![
                text("Birlikte çalışma")
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                text("Seçilen asistanlar aynı görevi çalışır; inceleme modunda gerçek sonuçlarını birbirlerine aktarır.")
                    .size(12)
                    .color(theme::TEXT_MUTED),
                members_col,
                rule::horizontal(1),
                form_row(
                    "Çalışma modu",
                    theme::styled_pick_list(modes, Some(cur_mode), |s| {
                        let code = match s {
                            "Paralel yanıtlar" => "parallel",
                            "Sıralı devir" => "sequential",
                            _ => "review",
                        };
                        Message::SetTeamMode(code.to_string())
                    })
                    .width(Length::Fixed(230.0))
                    .into(),
                ),
                form_row(
                    "Eşzamanlılık",
                    row![
                        slider(1.0..=8.0, app.settings.team_parallelism as f32, |v| {
                            Message::SetTeamParallelism(v.round() as u32)
                        })
                        .width(Length::Fixed(185.0))
                        .style(theme::slider_style),
                        slider_readout(format!("{}", app.settings.team_parallelism)),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .into(),
                ),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_style),
    );

    col = col.push(
        container(
            row![
                column![
                    text("MCP görev köprüsü")
                        .size(13.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    text("Harici MCP istemcilerinden Kayriva ekibine görev kabul et.")
                        .size(12)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
                space::horizontal(),
                toggler(app.team_bridge_enabled)
                    .on_toggle(|_| Message::ToggleTeamBridge)
                    .style(theme::toggler_style),
                button(
                    row![
                        svg_icon("copy", "#c7cedc", 13.0),
                        text("Bağlantıyı kopyala").size(12).font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .style(theme::secondary_button_style)
                .on_press(Message::CopyTeamBridgeSnippet),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_style),
    );

    scrollable(col)
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
}

fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn short_model_name(raw: &str) -> &str {
    raw.rsplit('/').next().unwrap_or(raw)
}

fn view_usage(app: &KayrivaApp) -> Element<'_, Message> {
    let periods = row![
        container(
            row![
                button(text("Anlık").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 11])
                    .style(theme::segmented_tab_style(app.usage_period == UsagePeriod::Live))
                    .on_press(Message::SetUsagePeriod(UsagePeriod::Live)),
                button(text("Bugün").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 11])
                    .style(theme::segmented_tab_style(app.usage_period == UsagePeriod::Day))
                    .on_press(Message::SetUsagePeriod(UsagePeriod::Day)),
                button(text("7 gün").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 11])
                    .style(theme::segmented_tab_style(app.usage_period == UsagePeriod::Week))
                    .on_press(Message::SetUsagePeriod(UsagePeriod::Week)),
                button(text("30 gün").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 11])
                    .style(theme::segmented_tab_style(app.usage_period == UsagePeriod::Month))
                    .on_press(Message::SetUsagePeriod(UsagePeriod::Month)),
                button(text("Tümü").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 11])
                    .style(theme::segmented_tab_style(app.usage_period == UsagePeriod::All))
                    .on_press(Message::SetUsagePeriod(UsagePeriod::All)),
            ]
            .spacing(2),
        )
        .padding(3)
        .style(theme::segmented_bar_style),
        space::horizontal(),
        button(svg_icon("refresh", "#9aa4ba", 14.0))
            .padding([6, 9])
            .style(theme::secondary_button_style)
            .on_press(Message::RefreshUsage),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut content = Column::new().spacing(12);
    content = content.push(
        text("Kullanım")
            .size(17)
            .font(theme::FONT_UI_SEMIBOLD)
            .color(theme::TEXT_PRIMARY),
    );
    content = content.push(periods);

    if app.usage_period == UsagePeriod::Live {
        let hw = app.active_hardware();
        let session_total = app.session_input_tokens + app.session_output_tokens;
        let speed_str = if app.last_tok_per_sec > 0.0 {
            format!("{:.1} tok/s", app.last_tok_per_sec)
        } else {
            "—".to_string()
        };
        let ram_str = if hw.ram_total_gb > 0.0 {
            format!("{:.1} / {:.0} GB", hw.ram_used_gb, hw.ram_total_gb)
        } else {
            "—".to_string()
        };
        let vram_str = if hw.vram_total_gb >= 0.5 {
            format!("{:.1} / {:.0} GB", hw.vram_used_gb, hw.vram_total_gb)
        } else {
            "CPU".to_string()
        };
        content = content.push(
            row![
                stat_card("Oturum token", &fmt_num(session_total)),
                stat_card("Son hız", &speed_str),
                stat_card("Aktif RAM", &ram_str),
                stat_card(if hw.is_remote { "Uzak VRAM" } else { "VRAM" }, &vram_str),
            ]
            .spacing(10),
        );

        let mut recent_tbl = Column::new().spacing(4);
        recent_tbl = recent_tbl.push(
            row![
                container(text("Model").size(11).color(theme::TEXT_DIM)).width(Length::Fill),
                container(text("Girdi").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(64.0)),
                container(text("Çıktı").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(64.0)),
                container(text("Süre").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(64.0)),
                container(text("Durum").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(78.0)),
            ]
            .padding([4, 8]),
        );
        if app.usage_report.recent.is_empty() {
            recent_tbl = recent_tbl.push(
                container(
                    text("Henüz kayıtlı üretim yok.")
                        .size(12)
                        .color(theme::TEXT_MUTED),
                )
                .padding([8, 8]),
            );
        } else {
            for r in &app.usage_report.recent {
                let state_col = match r.state.as_str() {
                    "complete" => theme::DIFF_ADD,
                    "failed" => theme::DIFF_DEL,
                    _ => theme::WARN,
                };
                let state_lbl = match r.state.as_str() {
                    "complete" => "Tamam",
                    "failed" => "Hata",
                    "cancelled" => "İptal",
                    other => other,
                };
                recent_tbl = recent_tbl.push(
                    container(
                        row![
                            container(
                                text(short_model_name(&r.model))
                                    .size(12)
                                    .color(theme::TEXT_PRIMARY),
                            )
                            .width(Length::Fill),
                            container(text(fmt_num(r.input)).size(12).color(theme::TEXT_SECONDARY))
                                .width(Length::Fixed(64.0)),
                            container(text(fmt_num(r.output)).size(12).color(theme::TEXT_SECONDARY))
                                .width(Length::Fixed(64.0)),
                            container(
                                text(format!("{:.1}s", r.seconds))
                                    .size(12)
                                    .font(theme::FONT_MONO)
                                    .color(theme::TEXT_MUTED),
                            )
                            .width(Length::Fixed(64.0)),
                            container(text(state_lbl).size(11).color(state_col))
                                .width(Length::Fixed(78.0)),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 8])
                    .style(theme::activity_card_style),
                );
            }
        }
        content = content.push(
            container(
                column![
                    text("Son üretimler")
                        .size(13.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    recent_tbl,
                ]
                .spacing(6),
            )
            .padding(14)
            .width(Length::Fill)
            .style(theme::card_style),
        );
    } else {
        let speed_str = if app.usage_report.avg_tok_per_sec > 0.0 {
            format!("{:.1} tok/s", app.usage_report.avg_tok_per_sec)
        } else {
            "—".to_string()
        };
        content = content.push(
            row![
                stat_card("Toplam token", &fmt_num(app.usage_report.total_tokens)),
                stat_card("Girdi", &fmt_num(app.usage_report.input_tokens)),
                stat_card("Çıktı", &fmt_num(app.usage_report.output_tokens)),
                stat_card("Ort. hız", &speed_str),
            ]
            .spacing(10),
        );

        let mut table = Column::new().spacing(4);
        table = table.push(
            row![
                container(text("Model").size(11).color(theme::TEXT_DIM)).width(Length::Fill),
                container(text("Girdi").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(72.0)),
                container(text("Çıktı").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(72.0)),
                container(text("Hız").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(76.0)),
                container(text("İstek").size(11).color(theme::TEXT_DIM)).width(Length::Fixed(52.0)),
            ]
            .padding([4, 8]),
        );
        if app.usage_report.by_model.is_empty() {
            table = table.push(
                container(
                    text("Bu dönem için kayıtlı üretim yok.")
                        .size(12)
                        .color(theme::TEXT_MUTED),
                )
                .padding([8, 8]),
            );
        } else {
            for r in app.usage_report.by_model.iter().take(12) {
                let spd = if r.tok_per_sec > 0.0 {
                    format!("{:.1}/s", r.tok_per_sec)
                } else {
                    "—".to_string()
                };
                table = table.push(
                    container(
                        row![
                            container(
                                text(short_model_name(&r.model))
                                    .size(12)
                                    .color(theme::TEXT_PRIMARY),
                            )
                            .width(Length::Fill),
                            container(text(fmt_num(r.input)).size(12).color(theme::TEXT_SECONDARY))
                                .width(Length::Fixed(72.0)),
                            container(text(fmt_num(r.output)).size(12).color(theme::TEXT_SECONDARY))
                                .width(Length::Fixed(72.0)),
                            container(
                                text(spd)
                                    .size(11.5)
                                    .font(theme::FONT_MONO)
                                    .color(theme::TEXT_MUTED),
                            )
                            .width(Length::Fixed(76.0)),
                            container(text(fmt_num(r.requests)).size(12).color(theme::ACCENT))
                                .width(Length::Fixed(52.0)),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 8])
                    .style(theme::activity_card_style),
                );
            }
        }
        content = content.push(
            container(
                column![
                    text("Modellere göre")
                        .size(13.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    table,
                ]
                .spacing(6),
            )
            .padding(14)
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }

    let workspace_cards = row![
        stat_card("Sohbetler", &fmt_num(app.chats.len() as u64)),
        stat_card("Projeler", &fmt_num(app.projects.len() as u64)),
        stat_card("Katalog", &fmt_num(app.catalog.len() as u64)),
        stat_card("Uzak sunucular", &fmt_num(app.settings.remote_servers.len() as u64)),
    ]
    .spacing(10);

    content = content.push(
        text("Çalışma alanı özeti")
            .size(13)
            .font(theme::FONT_UI_MEDIUM)
            .color(theme::TEXT_MUTED),
    );
    content = content.push(workspace_cards);

    scrollable(
        content
        .spacing(12)
        .padding(Padding {
            top: 0.0,
            right: 16.0,
            bottom: 8.0,
            left: 0.0,
        }),
    )
    .style(theme::scrollbar_style)
    .height(Length::Fill)
    .into()
}

fn stat_card<'a>(label: &'a str, value: &str) -> Element<'a, Message> {
    container(
        column![
            text(label).size(11).color(theme::TEXT_MUTED),
            text(value.to_string()).size(22).color(theme::ACCENT),
        ]
        .spacing(4),
    )
    .padding(14)
    .width(Length::Fill)
    .style(theme::card_style)
    .into()
}

fn view_about(app: &KayrivaApp) -> Element<'_, Message> {
    let platform = format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH);
    column![
        container(
            column![
                row![
                    svg_icon("kayriva", "#cbb8f4", 24.0),
                    text("Kayriva").size(18).color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    container(
                        text(format!("v{} · Rust", env!("CARGO_PKG_VERSION")))
                            .size(11)
                            .color(theme::ACCENT),
                    )
                        .padding([3, 9])
                        .style(theme::accent_badge_style),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                rule::horizontal(1),
                form_row("Platform", text(platform).size(12).color(theme::TEXT_SECONDARY).into()),
                form_row(
                    "Güncelleme kaynağı",
                    text(&app.settings.update_repository)
                        .size(12)
                        .color(theme::TEXT_SECONDARY)
                        .into(),
                ),
                form_row(
                    "Açılışta denetle",
                    toggler(app.settings.check_updates_on_startup)
                        .on_toggle(|_| Message::ToggleCheckUpdates)
                        .style(theme::toggler_style)
                        .into(),
                ),
                form_row(
                    "Otomatik indir",
                    toggler(app.settings.auto_install_updates)
                        .on_toggle(|_| Message::ToggleAutoInstallUpdates)
                        .style(theme::toggler_style)
                        .into(),
                ),
                row![
                    button(
                        row![
                            svg_icon("refresh", "#0d0f13", 13.0),
                            text(if app.update_busy {
                                "…"
                            } else {
                                "Güncellemeleri denetle"
                            })
                            .size(12),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 14])
                    .style(theme::primary_button_style)
                    .on_press_maybe(if app.update_busy {
                        None
                    } else {
                        Some(Message::CheckUpdatesNow)
                    }),
                    text(&app.update_status).size(12).color(theme::TEXT_MUTED),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                if let Some(rel) = &app.update_available {
                    container(
                        column![
                            row![
                                text(format!("Yeni sürüm: {}", rel.tag))
                                    .size(12.5)
                                    .font(theme::FONT_UI_SEMIBOLD)
                                    .color(theme::ACCENT),
                                space::horizontal(),
                                button(
                                    text(t(&app.settings.language, "İndir ve doğrula"))
                                        .size(11.5)
                                        .font(theme::FONT_UI_MEDIUM),
                                )
                                .padding([5, 11])
                                .style(theme::primary_button_style)
                                .on_press_maybe(if app.update_busy || rel.asset.is_none() {
                                    None
                                } else {
                                    Some(Message::DownloadUpdateNow)
                                }),
                                if app.update_downloaded_path.is_some() {
                                    Element::from(
                                        row![
                                            button(
                                                text(t(&app.settings.language, "Kur ve yeniden başlat"))
                                                    .size(11.5)
                                                    .font(theme::FONT_UI_MEDIUM),
                                            )
                                            .padding([5, 11])
                                            .style(theme::primary_button_style)
                                            .on_press(Message::ApplyUpdateNow),
                                            button(
                                                text(t(&app.settings.language, "Klasörü aç"))
                                                    .size(11.5)
                                                    .font(theme::FONT_UI_MEDIUM),
                                            )
                                            .padding([5, 10])
                                            .style(theme::secondary_button_style)
                                            .on_press(Message::OpenUpdatesFolder),
                                        ]
                                        .spacing(6),
                                    )
                                } else {
                                    Element::from(space::horizontal().width(0.0))
                                },
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                            if !rel.notes_preview.is_empty() {
                                Element::from(
                                    text(&rel.notes_preview)
                                        .size(11.5)
                                        .color(theme::TEXT_MUTED),
                                )
                            } else {
                                Element::from(space::horizontal().width(0.0))
                            },
                        ]
                        .spacing(8),
                    )
                    .padding(12)
                    .width(Length::Fill)
                    .style(theme::activity_card_style)
                } else {
                    container(space::horizontal().width(0.0)).height(Length::Fixed(0.0))
                },
            ]
            .spacing(12),
        )
        .padding(18)
        .width(Length::Fill)
        .style(theme::card_style),
        container(
            text("API anahtarları ve oturum jetonları asla diske yazılmaz; yalnızca RAM'de veya ortam değişkeni referansıyla tutulur.")
                .size(12)
                .color(theme::TEXT_MUTED),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::activity_card_style),
    ]
    .spacing(12)
    .into()
}

fn view_guide(app: &KayrivaApp) -> Element<'_, Message> {
    let tabs = container(
        row![
            button(text("Başlarken").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([5, 10])
                .style(theme::segmented_tab_style(app.guide_sub_tab == GuideSubTab::GettingStarted))
                .on_press(Message::SelectGuideSubTab(GuideSubTab::GettingStarted)),
            button(text("Uzak GPU ve Colab").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([5, 10])
                .style(theme::segmented_tab_style(app.guide_sub_tab == GuideSubTab::RemoteColab))
                .on_press(Message::SelectGuideSubTab(GuideSubTab::RemoteColab)),
            button(text("Magnitude").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([5, 10])
                .style(theme::segmented_tab_style(app.guide_sub_tab == GuideSubTab::Magnitude))
                .on_press(Message::SelectGuideSubTab(GuideSubTab::Magnitude)),
            button(text("Modeller ve Bellek").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([5, 10])
                .style(theme::segmented_tab_style(app.guide_sub_tab == GuideSubTab::ModelsMemory))
                .on_press(Message::SelectGuideSubTab(GuideSubTab::ModelsMemory)),
            button(text("İş bölümü ve Araçlar").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([5, 10])
                .style(theme::segmented_tab_style(app.guide_sub_tab == GuideSubTab::TeamsTools))
                .on_press(Message::SelectGuideSubTab(GuideSubTab::TeamsTools)),
        ]
        .spacing(2),
    )
    .padding(3)
    .style(theme::segmented_bar_style);

    let sections: Vec<(&str, &str)> = match app.guide_sub_tab {
        GuideSubTab::GettingStarted => vec![
            (
                "1. Yerel veya uzak model ile ilk sohbet",
                "• Ayarlar → Modeller ekranından donanımına uygun bir GGUF model indir veya Uzak GPU sekmesinden Colab sunucunu bağla.\n• Yazma kutusunun sol altındaki `+` yanındaki seçiciden yüklü modelini seç ve yazmaya başla.",
            ),
            (
                "Kısayollar",
                "• Ctrl+N: Yeni sohbet\n• Ctrl+\\: Sağ yan paneli aç / kapat\n• Enter: Gönder · Shift+Enter: Alt satır\n• Esc: Açık menüyü veya Ayarlar penceresini kapat",
            ),
        ],
        GuideSubTab::RemoteColab => vec![
            (
                "Google Colab kurulumu (tek hücre)",
                "1. `colab/Kayriva_Remote_GPU_Server.ipynb` dosyasını Colab'a yükle.\n2. Çalışma zamanı türünü L4 / A100 / H100 / T4 yap ve hücreyi çalıştır.\n3. Çıktıdaki JSON kartını kopyalayıp Ayarlar → Genel → Uzak GPU → + Sunucu ekle içine yapıştır.",
            ),
            (
                "İki uzak kullanım modu",
                "• B Sistemi (Çoklu Sunucu Havuzu): Birden fazla sunucu ekle, her biri kendi modelini tam hızda çalıştırsın.\n• A Sistemi (Özel Ağ RPC): Tek dev modeli yerel ağ / Tailscale üzerinde birden fazla makineye böl (genel internette kullanılmaz).",
            ),
        ],
        GuideSubTab::Magnitude => vec![
            (
                "Magnitude nedir?",
                "Rust ile yazılmış, ağırlıkları GPU/RAM/NVMe arasında dinamik dağıtan yerel çıkarım motoru. Varsayılan adres: http://127.0.0.1:10100.",
            ),
            (
                "Kurulum",
                "npm install -g @magnitudedev/cli\nmagnitude setup\nmagnitude serve\nArdından Ayarlar → Genel → Magnitude sekmesinde anahtarı aç ve model adını yaz.",
            ),
        ],
        GuideSubTab::ModelsMemory => vec![
            (
                "Filtreler ve varyant seçimi",
                "Modeller sayfasında Filtre, Görünüm (Aileler/Varyantlar), Sırala dropdownlarını ve Gelişmiş (Marka / Maks. boyut) filtrelerini kullan. Her aile kartında istediğin bit/kuant boyutunu doğrudan seçebilirsin.",
            ),
            (
                "Bellek ayarları",
                "Bellek ve Hız sekmesindeki kaydırıcılarla GPU katmanı, RAM/VRAM sınırı, KV önbellek (f16/q8_0/q4_0), iş parçacığı ve sıcaklığı ayarla.",
            ),
        ],
        GuideSubTab::TeamsTools => vec![
            (
                "Asistan ekibi (İş bölümü)",
                "Birden fazla profil oluşturup İnceleme (review), Paralel veya Sıralı modlarda çalıştırabilirsin.",
            ),
            (
                "MCP bağlantıları ve güvenlik",
                "Ayarlar → Bağlantılar altından stdio/HTTP MCP sunucuları ve becerileri yönet. Yerel MCP süreçleri kullanıcı yetkinle çalışır; yalnızca güvendiğin sunucuları etkinleştir.",
            ),
        ],
    };

    let mut cards = Column::new().spacing(10).padding(Padding {
        top: 0.0,
        right: 16.0,
        bottom: 8.0,
        left: 0.0,
    });
    for (title, body) in sections {
        cards = cards.push(
            container(
                column![
                    text(title).size(14).color(theme::TEXT_PRIMARY),
                    text(body).size(12).color(theme::TEXT_MUTED),
                ]
                .spacing(6),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }

    column![
        tabs,
        scrollable(cards)
            .style(theme::scrollbar_style)
            .height(Length::Fill),
    ]
    .spacing(12)
    .height(Length::Fill)
    .into()
}
