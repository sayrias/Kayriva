use crate::app::KayrivaApp;
use crate::icons::svg_icon;
use crate::i18n::t;
use crate::state::{group_and_sort_catalog, Message, ModelsFilter, ModelsSort, ModelsViewMode};
use crate::theme;
use iced::widget::{
    button, column, container, row, scrollable, space, text, text_input, Column,
};
use iced::{Alignment, Element, Length, Padding};
use std::collections::BTreeSet;

/// Short single-line label for variant dropdowns: strips verbose `" · 4 bit (3 parça)"` suffixes.
pub fn compact_variant_label(quant: &str, approx_gb: f64) -> String {
    let trimmed = quant.trim();
    let short = if trimmed.is_empty() {
        "std"
    } else {
        let before_dot = trimmed.split(" · ").next().unwrap_or(trimmed);
        let before_paren = before_dot.split(" (").next().unwrap_or(before_dot).trim();
        if before_paren.is_empty() {
            "std"
        } else {
            before_paren
        }
    };
    format!("{short} · {approx_gb:.1} GB")
}

pub fn view_models_page(app: &KayrivaApp) -> Element<'_, Message> {
    let mut groups = group_and_sort_catalog(
        &app.catalog,
        &app.models_search,
        app.models_filter,
        app.models_sort,
    );

    let mut brand_set = BTreeSet::new();
    for m in &app.catalog {
        if !m.brand.trim().is_empty() {
            brand_set.insert(m.brand.clone());
        }
    }
    let mut brand_options: Vec<String> = vec!["Tüm markalar".to_string()];
    brand_options.extend(brand_set);
    let selected_brand = if app.models_brand.is_empty() {
        "Tüm markalar".to_string()
    } else {
        app.models_brand.clone()
    };

    if !app.models_brand.is_empty() {
        let target = app.models_brand.to_lowercase();
        groups.retain(|g| g.brand.to_lowercase() == target);
    }
    if !app.models_task_filter.is_empty() {
        let target = app.models_task_filter.to_lowercase();
        groups.retain(|g| {
            g.variants.iter().any(|v| {
                v.category.to_lowercase().contains(&target)
                    || v.capabilities
                        .iter()
                        .any(|c| c.to_lowercase().contains(&target))
            })
        });
    }
    if let Some(max_gb) = app.models_max_gb {
        groups.retain(|g| g.variants.iter().any(|v| v.approx_gb <= max_gb));
    }

    let has_active_filter = !app.models_search.trim().is_empty()
        || app.models_filter != ModelsFilter::All
        || !app.models_brand.is_empty()
        || !app.models_task_filter.is_empty()
        || app.models_max_gb.is_some();

    let hw = app.active_hardware();
    let hw_line = if hw.vram_total_gb >= 0.5 {
        format!(
            "{} · {:.0} GB VRAM / {:.0} GB RAM",
            hw.gpu_name.as_deref().unwrap_or(&hw.source_label),
            hw.vram_total_gb,
            hw.ram_total_gb
        )
    } else if hw.ram_total_gb > 0.0 {
        format!("{} · {:.0} GB RAM", hw.source_label, hw.ram_total_gb)
    } else {
        hw.source_label.clone()
    };
    let header = row![
        column![
            text("Modeller")
                .size(18)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
            text(format!(
                "{} doğrulanmış model · {} aile · {}",
                app.catalog.len(),
                groups.len(),
                hw_line
            ))
            .size(12)
            .color(theme::TEXT_MUTED),
        ]
        .spacing(2),
        space::horizontal(),
        if has_active_filter {
            button(text("Sıfırla").size(12).font(theme::FONT_UI_MEDIUM))
                .padding([6, 11])
                .style(theme::secondary_button_style)
                .on_press(Message::ResetModelsFilters)
        } else {
            button(text("").size(1)).style(theme::ghost_button_style(false))
        },
        button(
            row![
                svg_icon("plus", "#0b0d12", 13.0),
                text("Yerel model ekle").size(12).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::primary_button_style)
        .on_press(Message::ToggleAddLocalModel),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let search = container(
        row![
            svg_icon("search", "#636b7e", 14.0),
            text_input("Model, marka veya kuant ara…", &app.models_search)
                .on_input(Message::ModelsSearchChanged)
                .size(13)
                .padding([7, 4])
                .style(theme::borderless_input_style),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([1, 12])
    .width(Length::Fill)
    .style(theme::search_box_container_style);

    let filters = vec!["Tümü", "Yüklü", "Sansürsüz", "Kodlama", "Düşünme"];
    let cur_filter = match app.models_filter {
        ModelsFilter::Installed => "Yüklü",
        ModelsFilter::Uncensored => "Sansürsüz",
        ModelsFilter::Coding => "Kodlama",
        ModelsFilter::Thinking => "Düşünme",
        ModelsFilter::All => "Tümü",
    };

    let views = vec!["Aileler", "Varyantlar"];
    let cur_view = match app.models_view {
        ModelsViewMode::Variants => "Varyantlar",
        ModelsViewMode::Families => "Aileler",
    };

    let sorts = vec!["Önerilen", "En güçlü", "En küçük boyut", "A → Z"];
    let cur_sort = match app.models_sort {
        ModelsSort::MostCapable => "En güçlü",
        ModelsSort::Smallest => "En küçük boyut",
        ModelsSort::NameAZ => "A → Z",
        ModelsSort::Recommended => "Önerilen",
    };

    let controls_bar = row![
        theme::styled_pick_list(filters, Some(cur_filter), |s| {
            let f = match s {
                "Yüklü" => ModelsFilter::Installed,
                "Sansürsüz" => ModelsFilter::Uncensored,
                "Kodlama" => ModelsFilter::Coding,
                "Düşünme" => ModelsFilter::Thinking,
                _ => ModelsFilter::All,
            };
            Message::SetModelsFilter(f)
        })
        .width(Length::Fixed(126.0)),
        theme::styled_pick_list(views, Some(cur_view), |s| {
            Message::SetModelsViewMode(if s == "Varyantlar" {
                ModelsViewMode::Variants
            } else {
                ModelsViewMode::Families
            })
        })
        .width(Length::Fixed(122.0)),
        theme::styled_pick_list(sorts, Some(cur_sort), |s| {
            let sort = match s {
                "En güçlü" => ModelsSort::MostCapable,
                "En küçük boyut" => ModelsSort::Smallest,
                "A → Z" => ModelsSort::NameAZ,
                _ => ModelsSort::Recommended,
            };
            Message::SetModelsSort(sort)
        })
        .width(Length::Fixed(152.0)),
        space::horizontal(),
        button(
            row![
                svg_icon("tools", if app.models_advanced_open { "#b8a6f2" } else { "#9aa4ba" }, 13.0),
                text("Gelişmiş").size(12).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style({
            let active = app.models_advanced_open;
            move |t, s| {
                if active {
                    theme::pill_button_style(true)(t, s)
                } else {
                    theme::secondary_button_style(t, s)
                }
            }
        })
        .on_press(Message::ToggleModelsAdvanced),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut content = Column::new().spacing(10).width(Length::Fill);
    content = content.push(header);
    if app.models_advanced_open {
        content = content.push(
            container(
                row![
                    svg_icon("globe", "#cbb8f4", 13.5),
                    text_input(
                        "Hugging Face GGUF deposu (ör. bartowski/Qwen2.5-7B-Instruct-GGUF)…",
                        &app.hf_sync_repo_draft,
                    )
                    .on_input(Message::HfSyncRepoChanged)
                    .on_submit(Message::SyncHfCatalog)
                    .size(12.5)
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(theme::input_style),
                    button(text("Canlı çek").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 12])
                        .style(theme::primary_button_style)
                        .on_press(Message::SyncHfCatalog),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }
    if app.show_add_local_model {
        content = content.push(
            container(
                row![
                    text_input("Yerel .gguf dosya yolu…", &app.local_model_path_draft)
                        .on_input(Message::LocalModelPathChanged)
                        .on_submit(Message::ConfirmAddLocalModel)
                        .size(13)
                        .padding([7, 10])
                        .style(theme::input_style),
                    button(text("Ekle").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([7, 14])
                        .style(theme::primary_button_style)
                        .on_press(Message::ConfirmAddLocalModel),
                    button(text("İptal").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([7, 12])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ToggleAddLocalModel),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }
    content = content.push(search);
    content = content.push(controls_bar);

    if app.models_advanced_open {
        let task_opts = vec!["Her kullanım", "Kod yazma", "Derin düşünme", "Görsel", "Sansürsüz"];
        let cur_task = match app.models_task_filter.as_str() {
            "cod" => "Kod yazma",
            "reason" | "think" => "Derin düşünme",
            "vision" => "Görsel",
            "uncensored" => "Sansürsüz",
            _ => "Her kullanım",
        };
        let size_opts = vec!["Sınırsız", "≤ 4 GB", "≤ 8 GB", "≤ 16 GB", "≤ 32 GB", "≤ 64 GB"];
        let cur_size = match app.models_max_gb {
            Some(4.0) => "≤ 4 GB",
            Some(8.0) => "≤ 8 GB",
            Some(16.0) => "≤ 16 GB",
            Some(32.0) => "≤ 32 GB",
            Some(64.0) => "≤ 64 GB",
            _ => "Sınırsız",
        };
        content = content.push(
            container(
                row![
                    text("Marka:").size(12).font(theme::FONT_UI_MEDIUM).color(theme::TEXT_MUTED),
                    theme::styled_pick_list(brand_options, Some(selected_brand), |s| {
                        Message::SetModelsBrand(if s == "Tüm markalar" { String::new() } else { s })
                    })
                    .width(Length::Fixed(156.0)),
                    text("Amaç:").size(12).font(theme::FONT_UI_MEDIUM).color(theme::TEXT_MUTED),
                    theme::styled_pick_list(task_opts, Some(cur_task), |s| {
                        let code = match s {
                            "Kod yazma" => "cod",
                            "Derin düşünme" => "reason",
                            "Görsel" => "vision",
                            "Sansürsüz" => "uncensored",
                            _ => "",
                        };
                        Message::SetModelsTaskFilter(code.to_string())
                    })
                    .width(Length::Fixed(148.0)),
                    text("Maks. boyut:").size(12).font(theme::FONT_UI_MEDIUM).color(theme::TEXT_MUTED),
                    theme::styled_pick_list(size_opts, Some(cur_size), |s| {
                        let max = match s {
                            "≤ 4 GB" => Some(4.0),
                            "≤ 8 GB" => Some(8.0),
                            "≤ 16 GB" => Some(16.0),
                            "≤ 32 GB" => Some(32.0),
                            "≤ 64 GB" => Some(64.0),
                            _ => None,
                        };
                        Message::SetModelsMaxGb(max)
                    })
                    .width(Length::Fixed(118.0)),
                    space::horizontal(),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([10, 14])
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }

    if app.settings.remote_enabled {
        let mut targets: Vec<String> = vec!["Bu bilgisayar".to_string()];
        for srv in &app.settings.remote_servers {
            targets.push(srv.label.clone());
        }
        let cur_target = if app.download_target == "local" {
            "Bu bilgisayar".to_string()
        } else {
            app.settings
                .remote_servers
                .iter()
                .find(|s| s.id == app.download_target)
                .map(|s| s.label.clone())
                .unwrap_or_else(|| "Bu bilgisayar".to_string())
        };
        let srv_map: Vec<(String, String)> = app
            .settings
            .remote_servers
            .iter()
            .map(|s| (s.label.clone(), s.id.clone()))
            .collect();
        content = content.push(
            container(
                row![
                    text("İndirme hedefi:")
                        .size(12)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(theme::TEXT_MUTED),
                    theme::styled_pick_list(targets, Some(cur_target), move |label| {
                        if label == "Bu bilgisayar" {
                            Message::SetDownloadTarget("local".to_string())
                        } else {
                            let id = srv_map
                                .iter()
                                .find(|(l, _)| l == &label)
                                .map(|(_, id)| id.clone())
                                .unwrap_or_else(|| "local".to_string());
                            Message::SetDownloadTarget(id)
                        }
                    })
                    .width(Length::Fixed(240.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }

    if let Some(dl) = &app.local_download {
        let pct = if dl.total_bytes > 0 {
            ((dl.done_bytes as f64 / dl.total_bytes as f64) * 100.0).clamp(0.0, 100.0) as f32
        } else {
            0.0
        };
        let done_gb = dl.done_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let total_gb = dl.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let part_tag = if dl.part_count > 1 {
            format!(" · Parça {}/{}", dl.part_index, dl.part_count)
        } else {
            String::new()
        };
        let speed_tag = if dl.speed_mb_s >= 0.1 {
            format!(" · {:.1} MB/s", dl.speed_mb_s)
        } else {
            String::new()
        };
        let eta_tag = match dl.eta_secs {
            Some(s) if s >= 3600 => format!(" · ~{} sa {} dk kaldı", s / 3600, (s % 3600) / 60),
            Some(s) if s >= 60 => format!(" · ~{} dk {} sn kaldı", s / 60, s % 60),
            Some(s) if s > 0 => format!(" · ~{s} sn kaldı"),
            _ => String::new(),
        };
        content = content.push(
            container(
                column![
                    row![
                        text(format!("{} · {}{}", dl.name, dl.phase_label, part_tag))
                            .size(12.5)
                            .font(theme::FONT_UI_SEMIBOLD)
                            .color(theme::TEXT_PRIMARY),
                        space::horizontal(),
                        text(format!(
                            "{pct:.0}% · {done_gb:.2}/{total_gb:.2} GB{speed_tag}{eta_tag}"
                        ))
                            .size(11.5)
                            .font(theme::FONT_MONO)
                            .color(theme::ACCENT),
                        button(text("İptal").size(11).font(theme::FONT_UI_MEDIUM))
                            .padding([4, 9])
                            .style(theme::danger_button_style)
                            .on_press(Message::CancelLocalDownload),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    iced::widget::progress_bar(0.0..=100.0, pct)
                        .girth(6.0),
                ]
                .spacing(6),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::card_style),
        );
    }

    if app.local_download.is_none() && !app.remote_status_note.is_empty() {
        content = content.push(
            container(
                row![
                    text(&app.remote_status_note)
                        .size(12)
                        .color(theme::ACCENT),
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

    let mut list = Column::new().spacing(8).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 16.0,
        bottom: 8.0,
        left: 0.0,
    });

    if app.models_filter == ModelsFilter::Installed {
        let installed = app.picker_installed_models();
        if installed.is_empty() {
            list = list.push(
                container(
                    text("Henüz yüklü yerel veya uzak model bulunamadı.")
                        .size(12)
                        .color(theme::TEXT_MUTED),
                )
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_style),
            );
        } else {
            for m in installed {
                let size_gb = m.size_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                let kind = if m.is_remote { "Uzak" } else { "Yerel" };
                list = list.push(
                    container(
                        row![
                            column![
                                text(m.label).size(13).color(theme::TEXT_PRIMARY),
                                text(format!("{kind} · {size_gb:.1} GB"))
                                    .size(11)
                                    .color(theme::TEXT_MUTED),
                            ]
                            .spacing(2),
                            space::horizontal(),
                            button(text("Kullan").size(12))
                                .padding([5, 10])
                                .style(theme::primary_button_style)
                                .on_press(Message::SelectInstalledModel(m.id.clone())),
                            if !m.is_remote {
                                button(text("Sil").size(11))
                                    .padding([5, 9])
                                    .style(theme::danger_button_style)
                                    .on_press(Message::DeleteInstalledModel(m.id))
                            } else {
                                button(text("—").size(11))
                                    .padding([5, 9])
                                    .style(theme::ghost_button_style(false))
                            },
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(theme::card_style),
                );
            }
        }
        content = content.push(
            scrollable(list)
                .style(theme::scrollbar_style)
                .height(Length::Fill),
        );
        return content.height(Length::Fill).width(Length::Fill).into();
    }

    match app.models_view {
        ModelsViewMode::Families => {
            let lang = &app.settings.language;
            for group in groups {
                let chosen_idx = app
                    .selected_family_variants
                    .get(&group.family_key)
                    .copied()
                    .filter(|i| *i < group.variants.len())
                    .unwrap_or(group.default_variant_index);
                let selected = &group.variants[chosen_idx];
                let brand_label = if group.brand.is_empty() {
                    "GGUF".to_string()
                } else {
                    group.brand.clone()
                };
                let params_str = group
                    .params_b
                    .map(|p| format!("{p:.0}B"))
                    .unwrap_or_else(|| "—".to_string());

                let variant_labels: Vec<String> = group
                    .variants
                    .iter()
                    .map(|v| compact_variant_label(&v.quant, v.approx_gb))
                    .collect();
                let current_v_label = variant_labels[chosen_idx].clone();
                let family_key = group.family_key.clone();
                let label_lookup = variant_labels.clone();
                let is_selected = app.settings.default_model == selected.id;
                let sel_fname = selected.filename.to_ascii_lowercase();
                let is_installed = app.installed_models.iter().any(|m| {
                    m.id == selected.id
                        || (!sel_fname.is_empty()
                            && m.path.to_ascii_lowercase().ends_with(&sel_fname))
                });

                let is_downloading_this = app
                    .local_download
                    .as_ref()
                    .is_some_and(|d| d.model_id == selected.id);
                let action_btn = if is_downloading_this {
                    button(text("İptal").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 12])
                        .style(theme::danger_button_style)
                        .on_press(Message::CancelLocalDownload)
                } else if app.settings.remote_enabled && app.download_target != "local" {
                    button(text(t(lang, "Uzakta indir")).size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 12])
                        .style(theme::primary_button_style)
                        .on_press(Message::StartRemoteDownload(selected.id.clone()))
                } else if is_installed {
                    button(
                        text(if is_selected { t(lang, "Seçili") } else { t(lang, "Seç") })
                            .size(12)
                            .font(theme::FONT_UI_MEDIUM),
                    )
                    .padding([6, 12])
                    .style(move |t, s| {
                        if is_selected {
                            theme::pill_button_style(true)(t, s)
                        } else {
                            theme::secondary_button_style(t, s)
                        }
                    })
                    .on_press(Message::SelectQuickModel(selected.id.clone()))
                } else {
                    button(text(t(lang, "İndir")).size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 14])
                        .style(theme::primary_button_style)
                        .on_press(Message::StartRemoteDownload(selected.id.clone()))
                };

                let mut meta_row = row![
                    text(params_str)
                        .size(11)
                        .font(theme::FONT_MONO)
                        .color(theme::TEXT_MUTED),
                    text(format!("· {} varyant", group.variants.len()))
                        .size(11)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(5)
                .align_y(Alignment::Center);
                if is_installed {
                    meta_row = meta_row.push(
                        container(
                            text(t(lang, "Yüklü"))
                                .size(10)
                                .font(theme::FONT_UI_MEDIUM)
                                .color(theme::DIFF_ADD),
                        )
                        .padding([1, 6])
                        .style(theme::badge_style),
                    );
                }
                let mut cap_labels: Vec<&str> = Vec::new();
                if selected.category.to_lowercase().contains("uncensor")
                    || selected.name.to_lowercase().contains("uncensor")
                    || selected.name.to_lowercase().contains("abliterat")
                {
                    cap_labels.push("Sansürsüz");
                }
                if selected.capabilities.iter().any(|c| c.to_lowercase().contains("code"))
                    || selected.name.to_lowercase().contains("coder")
                {
                    cap_labels.push("Kod");
                }
                if selected.capabilities.iter().any(|c| c.to_lowercase().contains("reason") || c.to_lowercase().contains("think"))
                    || selected.name.to_lowercase().contains("thinking")
                {
                    cap_labels.push("Düşünme");
                }
                let fit_label = hw.estimate_model_fit(selected.approx_gb);
                let fit_color = match fit_label {
                    "GPU uyumlu" => theme::DIFF_ADD,
                    "GPU + RAM" => theme::ACCENT,
                    "Sınırda" => theme::WARN,
                    _ => theme::TEXT_MUTED,
                };
                meta_row = meta_row.push(
                    container(
                        text(fit_label)
                            .size(10)
                            .font(theme::FONT_UI_MEDIUM)
                            .color(fit_color),
                    )
                    .padding([1, 6])
                    .style(theme::badge_style),
                );
                for cap in cap_labels.into_iter().take(2) {
                    meta_row = meta_row.push(
                        container(text(cap).size(10).color(theme::TEXT_SECONDARY))
                            .padding([1, 6])
                            .style(theme::badge_style),
                    );
                }

                let card = container(
                    row![
                        column![
                            row![
                                container(
                                    text(brand_label)
                                        .size(10)
                                        .font(theme::FONT_UI_MEDIUM)
                                        .color(theme::ACCENT),
                                )
                                .padding([2, 6])
                                .style(theme::accent_badge_style),
                                text(group.title)
                                    .size(13.5)
                                    .font(theme::FONT_UI_SEMIBOLD)
                                    .color(theme::TEXT_PRIMARY),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                            meta_row,
                        ]
                        .spacing(5)
                        .width(Length::Fill),
                        theme::styled_pick_list(variant_labels, Some(current_v_label), move |picked| {
                            let idx = label_lookup
                                .iter()
                                .position(|l| l == &picked)
                                .unwrap_or(0);
                            Message::SelectFamilyVariant(family_key.clone(), idx)
                        })
                        .width(Length::Fixed(182.0)),
                        action_btn,
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([12, 14])
                .width(Length::Fill)
                .style(theme::card_style);
                list = list.push(card);
            }
        }
        ModelsViewMode::Variants => {
            let lang = &app.settings.language;
            let all_variants: Vec<_> = groups.into_iter().flat_map(|g| g.variants).collect();
            let total_variants = all_variants.len();
            for v in all_variants.into_iter().take(300) {
                    let v_fname = v.filename.to_ascii_lowercase();
                    let v_installed = app.installed_models.iter().any(|m| {
                        m.id == v.id
                            || (!v_fname.is_empty()
                                && m.path.to_ascii_lowercase().ends_with(&v_fname))
                    });
                    let action_btn =
                        if app.settings.remote_enabled && app.download_target != "local" {
                            button(text(t(lang, "Uzakta indir")).size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([5, 10])
                                .style(theme::primary_button_style)
                                .on_press(Message::StartRemoteDownload(v.id.clone()))
                        } else if v_installed {
                            let is_sel = app.settings.default_model == v.id;
                            button(
                                text(if is_sel { t(lang, "Seçili") } else { t(lang, "Seç") })
                                    .size(11.5)
                                    .font(theme::FONT_UI_MEDIUM),
                            )
                            .padding([5, 10])
                            .style(move |t, s| {
                                if is_sel {
                                    theme::pill_button_style(true)(t, s)
                                } else {
                                    theme::secondary_button_style(t, s)
                                }
                            })
                            .on_press(Message::SelectQuickModel(v.id.clone()))
                        } else {
                            button(text(t(lang, "İndir")).size(11.5).font(theme::FONT_UI_MEDIUM))
                                .padding([5, 12])
                                .style(theme::primary_button_style)
                                .on_press(Message::StartRemoteDownload(v.id.clone()))
                        };
                    let card = container(
                        row![
                            column![
                                text(v.name.clone())
                                    .size(13)
                                    .font(theme::FONT_UI_MEDIUM)
                                    .color(theme::TEXT_PRIMARY),
                                text(compact_variant_label(&v.quant, v.approx_gb))
                                    .size(11)
                                    .font(theme::FONT_MONO)
                                    .color(theme::TEXT_MUTED),
                            ]
                            .spacing(2),
                            space::horizontal(),
                            action_btn,
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([9, 12])
                    .width(Length::Fill)
                    .style(theme::card_style);
                    list = list.push(card);
            }
            if total_variants > 300 {
                list = list.push(
                    container(
                        text(format!(
                            "Toplam {} varyanttan ilk 300 gösteriliyor; arama veya filtre ile daraltabilirsin.",
                            total_variants
                        ))
                        .size(12)
                        .color(theme::TEXT_MUTED),
                    )
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(theme::badge_style),
                );
            }
        }
    }

    content = content.push(
        scrollable(list)
            .style(theme::scrollbar_style)
            .height(Length::Fill),
    );
    content.height(Length::Fill).width(Length::Fill).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_variant_label_strips_verbose_suffix_for_single_line_dropdown() {
        assert_eq!(
            compact_variant_label("Q4_K_M · 4 bit (3 parça)", 142.2),
            "Q4_K_M · 142.2 GB"
        );
        assert_eq!(
            compact_variant_label("UD-IQ3_XXS · 3 bit", 44.7),
            "UD-IQ3_XXS · 44.7 GB"
        );
        assert_eq!(compact_variant_label("", 8.0), "std · 8.0 GB");
    }
}
