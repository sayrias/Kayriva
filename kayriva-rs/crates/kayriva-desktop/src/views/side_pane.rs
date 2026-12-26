use crate::app::KayrivaApp;
use crate::i18n::t;
use crate::icons::{file_type_icon, svg_icon};
use crate::state::{Message, SettingsSection, SideTab};
use crate::theme;
use iced::widget::{
    button, column, container, markdown, row, rule, scrollable, space, text, text_editor,
    text_input, Column,
};
use iced::{Alignment, Element, Font, Length, Padding};
use kayriva_core::{extract_notebook_tags, filter_notebook_sections, TaskState};

pub fn view_side_pane(app: &KayrivaApp) -> Element<'_, Message> {
    let header: Element<'_, Message> = if app.side_tab == SideTab::Home {
        row![
            space::horizontal(),
            button(svg_icon("close", "#8f98ad", 14.0))
                .padding([5, 7])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ToggleSidePane),
        ]
        .align_y(Alignment::Center)
        .into()
    } else {
        let (tab_icon, tab_title) = match app.side_tab {
            SideTab::Home => ("home", "Ana ekran"),
            SideTab::Review => ("diff", "İnceleme"),
            SideTab::Files => ("file", "Dosyalar"),
            SideTab::Terminal => ("terminal", "Terminal"),
            SideTab::Tasks => ("clock", "Görevler"),
            SideTab::Notebook => ("book", "Not defteri"),
        };
        row![
            button(svg_icon("back", "#8f98ad", 14.0))
                .padding([5, 7])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Home)),
            svg_icon(tab_icon, "#cbb8f4", 14.0),
            text(tab_title).size(13).color(theme::TEXT_PRIMARY),
            space::horizontal(),
            button(svg_icon("close", "#8f98ad", 14.0))
                .padding([5, 7])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ToggleSidePane),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
        .into()
    };

    let body: Element<'_, Message> = match app.side_tab {
        SideTab::Home => view_home_tab(app),
        SideTab::Review => view_review_tab(app),
        SideTab::Files => view_files_tab(app),
        SideTab::Terminal => view_terminal_tab(app),
        SideTab::Tasks => view_tasks_tab(app),
        SideTab::Notebook => view_notebook_tab(app),
    };

    let mut panel_col = Column::new().spacing(10).padding(14);
    panel_col = panel_col.push(header);
    if app.side_tab != SideTab::Home {
        panel_col = panel_col.push(rule::horizontal(1));
    }
    panel_col = panel_col.push(body);

    container(panel_col)
        .width(520)
        .height(Length::Fill)
        .style(theme::side_pane_style)
        .into()
}

fn view_home_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let search_box = container(
        row![
            svg_icon("search", "#636b7e", 14.0),
            text_input("Dosya ara veya komut aç…", &app.file_search)
                .on_input(Message::FileSearchChanged)
                .size(13)
                .padding([7, 4])
                .style(theme::borderless_input_style),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([2, 12])
    .width(Length::Fill)
    .style(theme::search_box_container_style);

    let (added, removed) = app
        .diff_summary
        .as_ref()
        .map(|d| (d.total_added, d.total_removed))
        .unwrap_or((0, 0));

    let quick_nav = column![
        home_row(
            "diff",
            "İnceleme",
            if added > 0 || removed > 0 {
                row![
                    text(format!("+{added}")).size(11).color(theme::DIFF_ADD),
                    text(format!("-{removed}")).size(11).color(theme::DIFF_DEL),
                ]
                .spacing(5)
                .into()
            } else {
                space::horizontal().width(0).into()
            },
            Message::SelectSideTab(SideTab::Review),
        ),
        home_row(
            "file",
            t(&app.settings.language, "Dosya aç"),
            space::horizontal().width(0).into(),
            Message::SelectSideTab(SideTab::Files),
        ),
        home_row(
            "terminal",
            t(&app.settings.language, "Terminal"),
            space::horizontal().width(0).into(),
            Message::SelectSideTab(SideTab::Terminal),
        ),
        home_row(
            "book",
            t(&app.settings.language, "Not defteri"),
            space::horizontal().width(0).into(),
            Message::SelectSideTab(SideTab::Notebook),
        ),
        home_row(
            "tools",
            t(&app.settings.language, "Bağlantılar / MCP"),
            svg_icon("chevron-right", "#636b7e", 13.0).into(),
            Message::OpenSettings(SettingsSection::Connections),
        ),
    ]
    .spacing(2);

    let task_count = app.tasks_snapshot.len();
    let mut tasks_section = Column::new().spacing(4);
    tasks_section = tasks_section.push(
        row![
            text(t(&app.settings.language, "Arka plan görevleri")).size(11).color(theme::TEXT_DIM),
            container(text(task_count.to_string()).size(10).color(theme::TEXT_MUTED))
                .padding([1, 6])
                .style(theme::badge_style),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    for t in app.tasks_snapshot.iter().take(5) {
        tasks_section = tasks_section.push(
            button(
                row![
                    svg_icon("terminal", "#636b7e", 13.0),
                    text(&t.title).size(12).color(theme::TEXT_SECONDARY),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 8])
            .style(theme::sidebar_item_style(false))
            .on_press(Message::SelectSideTab(SideTab::Tasks)),
        );
    }
    if task_count > 5 {
        tasks_section = tasks_section.push(
            button(text("Tümünü gör").size(11).color(theme::TEXT_DIM))
                .padding([4, 8])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Tasks)),
        );
    }

    column![
        search_box,
        quick_nav,
        container(tasks_section).padding(Padding {
            top: 12.0,
            right: 0.0,
            bottom: 0.0,
            left: 2.0,
        }),
        space::vertical(),
    ]
    .spacing(16)
    .height(Length::Fill)
    .into()
}

fn home_row<'a>(
    icon_name: &'a str,
    label: &'a str,
    trailing: Element<'a, Message>,
    on_press: Message,
) -> Element<'a, Message> {
    button(
        row![
            svg_icon(icon_name, "#8f98ad", 15.0),
            text(label).size(13).color(theme::TEXT_PRIMARY),
            space::horizontal(),
            trailing,
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 10])
    .style(theme::sidebar_item_style(false))
    .on_press(on_press)
    .into()
}

fn view_review_tab(app: &KayrivaApp) -> Element<'_, Message> {
    if app.active_project_path().is_none() {
        return container(
            column![
                svg_icon("diff", "#636b7e", 22.0),
                text("Proje seçilmedi").size(13).color(theme::TEXT_PRIMARY),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .padding(24)
        .width(Length::Fill)
        .style(theme::activity_card_style)
        .into();
    }

    let mut col = Column::new().spacing(8).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 12.0,
        bottom: 0.0,
        left: 0.0,
    });
    let refresh = button(text("Yenile").size(12))
        .padding([5, 10])
        .style(theme::pill_button_style(false))
        .on_press(Message::RefreshDiff);

    let wt_card = if let Some((branch, _path)) = &app.active_swarm_worktree {
        container(
            row![
                svg_icon("fork", "#4ade80", 13.0),
                text(format!("İzole dal: {branch}"))
                    .size(11.5)
                    .font(theme::FONT_UI_MEDIUM)
                    .color(theme::TEXT_PRIMARY),
                space::horizontal(),
                button(text("Yama (.patch)").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ExportWorktreePatch),
                button(text("Dalı temizle").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CleanupSwarmWorktree),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding(9)
        .width(Length::Fill)
        .style(theme::card_style)
    } else {
        container(
            row![
                svg_icon("fork", "#b8a6f2", 13.0),
                text("İzole çalışma dalı")
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                space::horizontal(),
                button(text("İzole dal aç").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::CreateSwarmWorktree),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding(9)
        .width(Length::Fill)
        .style(theme::card_style)
    };
    col = col.push(wt_card);

    if !app.checkpoints.is_empty() {
        let mut cp_col = Column::new().spacing(5).push(
            row![
                svg_icon("clock", "#b8a6f2", 13.0),
                text(format!("Kontrol noktaları ({})", app.checkpoints.len()))
                    .size(12)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        for cp in app.checkpoints.iter().rev().take(5) {
            cp_col = cp_col.push(
                row![
                    text(&cp.label).size(11.5).color(theme::TEXT_SECONDARY),
                    space::horizontal(),
                    text(format!("{} dosya", cp.files.len()))
                        .size(10.5)
                        .color(theme::TEXT_DIM),
                    button(text("Geri al").size(11).font(theme::FONT_UI_MEDIUM))
                        .padding([3, 8])
                        .style(theme::secondary_button_style)
                        .on_press(Message::RestoreCheckpoint(cp.id.clone())),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
        col = col.push(
            container(cp_col)
                .padding(10)
                .width(Length::Fill)
                .style(theme::card_style),
        );
    }

    if let Some(diff) = &app.diff_summary {
        col = col.push(
            row![
                refresh,
                button(text("Yama (.patch)").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([4, 9])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ExportWorktreePatch),
                space::horizontal(),
                text(format!("+{}", diff.total_added))
                    .size(12)
                    .color(theme::DIFF_ADD),
                text(format!("-{}", diff.total_removed))
                    .size(12)
                    .color(theme::DIFF_DEL),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        for f in &diff.files {
            col = col.push(
                row![
                    text(&f.path).size(12).color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    text(format!("+{}", f.added))
                        .size(11)
                        .color(theme::DIFF_ADD),
                    text(format!("-{}", f.removed))
                        .size(11)
                        .color(theme::DIFF_DEL),
                ]
                .spacing(6),
            );
        }
        let raw = if diff.raw_diff.is_empty() {
            "Değişiklik yok.".to_string()
        } else {
            diff.raw_diff.chars().take(12_000).collect()
        };
        col = col.push(
            container(
                text(raw)
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(theme::TEXT_MUTED),
            )
            .padding(10)
            .width(Length::Fill)
            .style(theme::reasoning_box_style),
        );
    } else {
        col = col.push(refresh);
    }
    scrollable(col)
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
}

fn view_files_tab(app: &KayrivaApp) -> Element<'_, Message> {
    if app.active_project_path().is_none() {
        return container(
            column![
                svg_icon("folder", "#636b7e", 22.0),
                text("Proje seçilmedi").size(13).color(theme::TEXT_PRIMARY),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .padding(24)
        .width(Length::Fill)
        .style(theme::activity_card_style)
        .into();
    }

    let search = row![
        container(
            row![
                svg_icon("search", "#636b7e", 14.0),
                text_input("Dosya ara…", &app.file_search)
                    .on_input(Message::FileSearchChanged)
                    .size(13)
                    .padding([6, 4])
                    .style(theme::borderless_input_style),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([2, 10])
        .width(Length::Fill)
        .style(theme::search_box_container_style),
        button(
            row![
                svg_icon("plus", "#c7cedc", 13.0),
                text("Yeni").size(12).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([6, 10])
        .style(theme::secondary_button_style)
        .on_press(Message::ToggleNewFile),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let q = app.file_search.trim().to_lowercase();
    let mut file_list = Column::new().spacing(2).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 10.0,
        bottom: 0.0,
        left: 0.0,
    });
    for path in app
        .workspace_files
        .iter()
        .filter(|p| q.is_empty() || p.to_lowercase().contains(&q))
        .take(120)
    {
        let active = app.opened_file_path.as_deref() == Some(path.as_str());
        file_list = file_list.push(
            button(
                row![
                    file_type_icon(path, 13.5),
                    text(path).size(12),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(theme::sidebar_item_style(active))
            .on_press(Message::OpenWorkspaceFile(path.clone())),
        );
    }

    let mut body = Column::new().spacing(8).height(Length::Fill);
    body = body.push(search);
    if app.show_new_file {
        body = body.push(
            row![
                text_input("Örn. src/yeni_dosya.rs", &app.new_file_path_draft)
                    .on_input(Message::NewFilePathChanged)
                    .on_submit(Message::ConfirmCreateFile)
                    .size(12.5)
                    .padding([6, 10])
                    .style(theme::input_style),
                button(text("Oluştur").size(12).font(theme::FONT_UI_MEDIUM))
                    .padding([6, 11])
                    .style(theme::primary_button_style)
                    .on_press(Message::ConfirmCreateFile),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }
    body = body.push(
        scrollable(file_list)
            .style(theme::scrollbar_style)
            .height(Length::FillPortion(2)),
    );

    if let Some(path) = &app.opened_file_path {
        body = body.push(rule::horizontal(1));
        let mut head = row![
            file_type_icon(path, 14.0),
            text(path)
                .size(12)
                .font(theme::FONT_MONO)
                .color(theme::ACCENT),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if app.opened_file_dirty {
            head = head.push(
                container(text("Kaydedilmedi").size(10).color(theme::WARN))
                    .padding([1, 6])
                    .style(theme::badge_style),
            );
        }
        head = head.push(space::horizontal());
        if app.editing_opened_file {
            head = head
                .push(
                    button(text("Kaydet").size(11.5).font(theme::FONT_UI_MEDIUM))
                        .padding([4, 10])
                        .style(theme::primary_button_style)
                        .on_press(Message::SaveOpenedFile),
                )
                .push(
                    button(text("İptal").size(11.5).font(theme::FONT_UI_MEDIUM))
                        .padding([4, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ToggleEditFile),
                );
        } else {
            head = head
                .push(
                    button(
                        row![
                            svg_icon("book", "#c7cedc", 11.5),
                            text("Notlara aktar").size(11.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .padding([4, 9])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ImportOpenedFileToNotebook),
                )
                .push(
                    button(text("Düzenle").size(11.5).font(theme::FONT_UI_MEDIUM))
                        .padding([4, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ToggleEditFile),
                );
        }
        body = body.push(head);
        if app.editing_opened_file {
            body = body.push(
                container(
                    text_editor(&app.opened_file_editor)
                        .on_action(Message::FileEditorAction)
                        .font(theme::FONT_MONO)
                        .size(12)
                        .height(Length::Fill)
                        .padding(10)
                        .style(theme::borderless_editor_style),
                )
                .width(Length::Fill)
                .height(Length::FillPortion(3))
                .style(theme::editor_box_style),
            );
        } else {
            let preview: Element<'_, Message> = if path.to_lowercase().ends_with(".md") {
                let md_settings = markdown::Settings::with_style(markdown::Style::from_palette(
                    theme::kayriva_theme().palette(),
                ));
                markdown::view(&app.opened_file_markdown, md_settings).map(Message::OpenLink)
            } else {
                text(&app.opened_file_content)
                    .size(11.5)
                    .font(theme::FONT_MONO)
                    .color(theme::TEXT_SECONDARY)
                    .into()
            };
            body = body.push(
                scrollable(
                    container(preview)
                        .padding(10)
                        .width(Length::Fill)
                        .style(theme::reasoning_box_style),
                )
                .style(theme::scrollbar_style)
                .height(Length::FillPortion(3)),
            );
        }
    }

    body.into()
}

fn view_terminal_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let cwd_display = app.terminal_cwd.to_string_lossy().to_string();
    let header = row![
        text(cwd_display)
            .size(11)
            .font(Font::MONOSPACE)
            .color(theme::TEXT_MUTED),
        space::horizontal(),
        button(text("Temizle").size(11).color(theme::TEXT_DIM))
            .padding([3, 8])
            .style(theme::ghost_button_style(false))
            .on_press(Message::ClearTerminal),
    ]
    .align_y(Alignment::Center);

    let mut stream = Column::new().spacing(6).width(Length::Fill);
    for entry in &app.terminal_history {
        let prompt_line = row![
            text(format!("{}@{}", app.terminal_user, app.terminal_host))
                .size(12)
                .font(Font::MONOSPACE)
                .color(theme::DIFF_ADD),
            text(":").size(12).font(Font::MONOSPACE).color(theme::TEXT_MUTED),
            text(&entry.cwd)
                .size(12)
                .font(Font::MONOSPACE)
                .color(iced::Color::from_rgb8(0x60, 0xb8, 0xf8)),
            text("$ ").size(12).font(Font::MONOSPACE).color(theme::TEXT_PRIMARY),
            text(&entry.command)
                .size(12)
                .font(Font::MONOSPACE)
                .color(theme::TEXT_PRIMARY),
        ];
        stream = stream.push(prompt_line);
        if !entry.output.trim().is_empty() {
            stream = stream.push(
                text(&entry.output)
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(theme::TEXT_SECONDARY),
            );
        }
    }

    let live_prompt = row![
        text(format!("{}@{}", app.terminal_user, app.terminal_host))
            .size(12.5)
            .font(theme::FONT_MONO)
            .color(theme::DIFF_ADD),
        text(":").size(12.5).font(theme::FONT_MONO).color(theme::TEXT_MUTED),
        text(app.terminal_cwd.to_string_lossy().to_string())
            .size(12.5)
            .font(theme::FONT_MONO)
            .color(iced::Color::from_rgb8(0x60, 0xb8, 0xf8)),
        text("$ ").size(12.5).font(theme::FONT_MONO).color(theme::TEXT_PRIMARY),
        text_input("", &app.terminal_input)
            .on_input(Message::TerminalInputChanged)
            .on_submit(Message::RunTerminalCommand)
            .font(theme::FONT_MONO)
            .size(12.5)
            .padding([0, 2])
            .style(theme::borderless_input_style),
    ]
    .align_y(Alignment::Center);
    stream = stream.push(live_prompt);

    let console = container(
        scrollable(stream)
            .style(theme::scrollbar_style)
            .height(Length::Fill)
            .width(Length::Fill),
    )
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(theme::terminal_surface_style);

    column![header, console]
        .spacing(8)
        .height(Length::Fill)
        .into()
}

fn view_tasks_tab(app: &KayrivaApp) -> Element<'_, Message> {
    let mut col = Column::new().spacing(8).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 10.0,
        bottom: 0.0,
        left: 0.0,
    });
    if app.tasks_snapshot.is_empty() {
        col = col.push(
            container(
                text("Açık arka plan görevi yok.")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::activity_card_style),
        );
    } else {
        for t in &app.tasks_snapshot {
            let mut card_col = Column::new().spacing(4);
            card_col = card_col.push(
                row![
                    text(&t.title).size(12).color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    text(format!("{:?}", t.state)).size(11).color(theme::ACCENT),
                ]
                .spacing(6),
            );
            if !t.summary.is_empty() {
                card_col = card_col.push(text(&t.summary).size(11).color(theme::TEXT_MUTED));
            }
            if t.state == TaskState::Running {
                card_col = card_col.push(
                    button(text("İptal").size(11))
                        .padding([3, 8])
                        .style(theme::danger_button_style)
                        .on_press(Message::CancelTask(t.id.clone())),
                );
            }
            col = col.push(
                container(card_col)
                    .padding(10)
                    .width(Length::Fill)
                    .style(theme::card_style),
            );
        }
    }
    scrollable(col)
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
}

fn view_notebook_tab(app: &KayrivaApp) -> Element<'_, Message> {
    if app.active_notebook_id.is_some() {
        let nb_title = app
            .active_notebook_id
            .as_deref()
            .and_then(|id| app.notebooks.iter().find(|n| n.id == id))
            .map(|n| n.title.as_str())
            .unwrap_or("Not defteri");
        let q = app.notebook_filter.trim().to_lowercase();
        let mut all_tags = std::collections::BTreeSet::new();
        for s in &app.notebook_sections {
            for t in s.tags.split_whitespace() {
                if t.starts_with('#') && t.len() > 1 {
                    all_tags.insert(t.to_lowercase());
                }
            }
        }
        let sel_count = app.selected_notebook_sections.len();

        let header = row![
            column![
                text(t(&app.settings.language, "Bölümler ve Kaynaklar"))
                    .size(13)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                text(format!(
                    "{nb_title} · {} bölüm{}",
                    app.notebook_sections.len(),
                    if sel_count > 0 {
                        format!(" · {sel_count} seçili")
                    } else {
                        String::new()
                    }
                ))
                .size(11.5)
                .color(theme::TEXT_MUTED),
            ]
            .spacing(2),
            space::horizontal(),
            if sel_count > 0 {
                button(text("Temizle").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([4, 8])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::ClearNotebookSectionSelection)
            } else {
                button(
                    row![
                        svg_icon("plus", "#cbb8f4", 12.0),
                        text("Kaynak").size(11.5).font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([5, 9])
                .style(theme::secondary_button_style)
                .on_press(Message::ToggleAddNotebookSource)
            },
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let filter_row = row![
            text_input(
                t(&app.settings.language, "Bölümlerde veya #etiket ara…"),
                &app.notebook_filter,
            )
                .on_input(Message::NotebookFilterChanged)
                .size(12)
                .padding([6, 9])
                .style(theme::input_style),
        ]
        .spacing(6);

        let mut tag_row = iced::widget::Row::new().spacing(5).align_y(Alignment::Center);
        let has_tags = !all_tags.is_empty();
        for tag in all_tags.into_iter().take(8) {
            let active = q == tag;
            let next = if active { String::new() } else { tag.clone() };
            tag_row = tag_row.push(
                button(text(tag).size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::pill_button_style(active))
                    .on_press(Message::NotebookFilterChanged(next)),
            );
        }

        let mut cards = Column::new().spacing(8).width(Length::Fill);
        let mut shown = 0usize;
        for sec in &app.notebook_sections {
            if !q.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    sec.title, sec.category, sec.tags, sec.summary, sec.content
                )
                .to_lowercase();
                if !hay.contains(&q) {
                    continue;
                }
            }
            shown += 1;
            let selected = app.selected_notebook_sections.contains(&sec.id);
            let expanded = app.expanded_notebook_sections.contains(&sec.id);

            let top_row = row![
                button(
                    row![
                        svg_icon(
                            if selected { "check-circle" } else { "circle" },
                            if selected { "#b8a6f2" } else { "#828da6" },
                            14.0,
                        ),
                        text(&sec.category)
                            .size(10.5)
                            .font(theme::FONT_UI_SEMIBOLD)
                            .color(theme::ACCENT),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([2, 6])
                .style(theme::ghost_button_style(selected))
                .on_press(Message::ToggleNotebookSectionSelect(sec.id.clone())),
                space::horizontal(),
                text(&sec.source_label).size(10.5).color(theme::TEXT_DIM),
                button(svg_icon("close", "#828da6", 11.0))
                    .padding([2, 5])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::DeleteNotebookSection(sec.id.clone())),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            let title_btn = button(
                column![
                    text(&sec.title)
                        .size(13)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    text(if expanded { &sec.content } else { &sec.summary })
                        .size(12)
                        .color(theme::TEXT_SECONDARY),
                ]
                .spacing(4)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([4, 2])
            .style(theme::ghost_button_style(false))
            .on_press(Message::ToggleNotebookSectionExpand(sec.id.clone()));

            let sec_actions = row![
                button(text("Test").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: Some(sec.id.clone()),
                        mode: crate::state::StudyBuilderMode::Quiz,
                    }),
                button(text("Kartlar").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: Some(sec.id.clone()),
                        mode: crate::state::StudyBuilderMode::Flashcards,
                    }),
                button(text("Harita").size(11).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: Some(sec.id.clone()),
                        mode: crate::state::StudyBuilderMode::Mindmap,
                    }),
                space::horizontal(),
                if !sec.tags.is_empty() {
                    text(&sec.tags).size(10.5).color(theme::TEXT_MUTED)
                } else {
                    text(if expanded { "Daralt" } else { "Aç" })
                        .size(10.5)
                        .color(theme::TEXT_DIM)
                },
            ]
            .spacing(5)
            .align_y(Alignment::Center);

            cards = cards.push(
                container(column![top_row, title_btn, sec_actions].spacing(6))
                    .padding(11)
                    .width(Length::Fill)
                    .style(theme::card_style),
            );
        }

        if shown == 0 {
            cards = cards.push(
                container(
                    column![
                        svg_icon("book", "#b8a6f2", 20.0),
                        text(if app.notebook_sections.is_empty() {
                            t(&app.settings.language, "Henüz bölüm yok")
                        } else {
                            t(&app.settings.language, "Eşleşen bölüm bulunamadı")
                        })
                        .size(13)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                        text(t(&app.settings.language, "Orta ekranda sohbet ettikçe model yanıtları otomatik olarak bölümlere ayrılıp buraya eklenir; istersen '+ Kaynak' ile dosya/PDF veya not ekleyebilirsin."))
                            .size(12)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(6),
                )
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_style),
            );
        }

        let scope_label = if sel_count > 0 {
            format!("Seçili ({sel_count})")
        } else {
            "Tümünden".to_string()
        };
        let studio_bar = container(
            column![
                row![
                    button(
                        row![
                            svg_icon("sparkles", "#cbb8f4", 12.0),
                            text(format!("{scope_label} Test"))
                                .size(11.5)
                                .font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 10])
                    .style(theme::primary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: None,
                        mode: crate::state::StudyBuilderMode::Quiz,
                    }),
                    button(text("Kartlar").size(11.5).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::GenerateFromNotebookSection {
                            section_id: None,
                            mode: crate::state::StudyBuilderMode::Flashcards,
                        }),
                    button(text("Harita").size(11.5).font(theme::FONT_UI_MEDIUM))
                        .padding([6, 10])
                        .style(theme::secondary_button_style)
                        .on_press(Message::GenerateFromNotebookSection {
                            section_id: None,
                            mode: crate::state::StudyBuilderMode::Mindmap,
                        }),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                row![
                    text(format!(
                        "Tekrar: {} · Ort: %{}",
                        app.quiz_analytics.due_srs_count, app.quiz_analytics.avg_percent
                    ))
                    .size(11)
                    .color(theme::TEXT_MUTED),
                    space::horizontal(),
                    button(text("Anki").size(10.5).font(theme::FONT_UI_MEDIUM))
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::ExportAnkiTsv),
                    button(text("Föy").size(10.5).font(theme::FONT_UI_MEDIUM))
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::ExportStudySheet),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            ]
            .spacing(7),
        )
        .padding([9, 11])
        .width(Length::Fill)
        .style(theme::editor_box_style);

        let mut root_col = column![header, filter_row].spacing(8).height(Length::Fill);
        if has_tags {
            root_col = root_col.push(scrollable(tag_row).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(2).scroller_width(2),
            )));
        }
        return root_col
            .push(
                scrollable(cards)
                    .style(theme::scrollbar_style)
                    .height(Length::Fill),
            )
            .push(studio_bar)
            .into();
    }

    let toolbar = row![
        button(
            text(if app.notebook_editing { "Önizle" } else { "Düzenle" })
                .size(11.5)
                .font(theme::FONT_UI_MEDIUM),
        )
        .padding([5, 10])
        .style(theme::secondary_button_style)
        .on_press(Message::ToggleNotebookEdit),
        button(
            text(if app.notebook_dirty { "Kaydet *" } else { "Kaydet" })
                .size(11.5)
                .font(theme::FONT_UI_MEDIUM),
        )
        .padding([5, 10])
        .style(if app.notebook_dirty {
            theme::primary_button_style
        } else {
            theme::secondary_button_style
        })
        .on_press(Message::SaveNotebook),
        button(
            row![
                svg_icon(
                    "book",
                    if app.notebook_use_as_context {
                        "#b8a6f2"
                    } else {
                        "#8f98ad"
                    },
                    12.0,
                ),
                text("Bağlama ekle").size(11.5).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([5, 9])
        .style(theme::pill_button_style(app.notebook_use_as_context))
        .on_press(Message::ToggleNotebookContext),
        space::horizontal(),
        button(
            row![
                svg_icon("sparkles", "#c7cedc", 12.0),
                text("Notlardan test").size(11.5).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([5, 9])
        .style(theme::secondary_button_style)
        .on_press(Message::GenerateQuizFromNotebook),
        button(
            row![
                svg_icon("layers", "#c7cedc", 12.0),
                text("Kartlar").size(11.5).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([5, 9])
        .style(theme::secondary_button_style)
        .on_press(Message::GenerateFlashcardsFromNotebook),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let body: Element<'_, Message> = if app.notebook_editing {
        container(
            text_editor(&app.notebook_editor)
                .placeholder("Çalışma notlarını Markdown olarak yaz…")
                .on_action(Message::NotebookEditorAction)
                .height(Length::Fill)
                .padding(10)
                .style(theme::borderless_editor_style),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::editor_box_style)
        .into()
    } else if app.notebook_content.trim().is_empty() {
        container(
            column![
                svg_icon("book", "#b8a6f2", 20.0),
                text("Çalışma not defteri boş")
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                text("Sohbet yanıtlarının altındaki 'Notlara kaydet' veya test sonundaki 'Yanlışları notlara kaydet' düğmesiyle not biriktirebilir, tek tıkla yeni test ya da bilgi kartı üretebilirsin.")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(8),
        )
        .padding(18)
        .width(Length::Fill)
        .style(theme::card_style)
        .into()
    } else if !app.notebook_filter.trim().is_empty() {
        let filtered = filter_notebook_sections(&app.notebook_content, &app.notebook_filter);
        let display = if filtered.trim().is_empty() {
            "Bu filtreyle eşleşen not bölümü bulunamadı.".to_string()
        } else {
            filtered
        };
        scrollable(
            container(text(display).size(12.5).color(theme::TEXT_SECONDARY))
                .padding([6, 6])
                .width(Length::Fill),
        )
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
    } else {
        let md_settings = markdown::Settings::with_style(markdown::Style::from_palette(
            theme::kayriva_theme().palette(),
        ));
        scrollable(
            container(markdown::view(&app.notebook_markdown, md_settings).map(Message::OpenLink))
                .padding([4, 4])
                .width(Length::Fill),
        )
        .style(theme::scrollbar_style)
        .height(Length::Fill)
        .into()
    };

    let tags = extract_notebook_tags(&app.notebook_content);
    let mut filter_row = row![
        text_input("Notlarda veya #etiket ara…", &app.notebook_filter)
            .on_input(Message::NotebookFilterChanged)
            .size(11.5)
            .padding([5, 8])
            .style(theme::input_style),
    ]
    .spacing(5)
    .align_y(Alignment::Center);
    if !app.notebook_filter.trim().is_empty() {
        filter_row = filter_row.push(
            button(text("Temizle").size(10.5))
                .padding([4, 7])
                .style(theme::ghost_button_style(false))
                .on_press(Message::NotebookFilterChanged(String::new())),
        );
    }
    let mut tag_row = iced::widget::Row::new().spacing(4).align_y(Alignment::Center);
    for tag in tags.into_iter().take(8) {
        let active = app.notebook_filter.trim().eq_ignore_ascii_case(&tag);
        let next = if active { String::new() } else { tag.clone() };
        tag_row = tag_row.push(
            button(text(tag).size(10.5).font(theme::FONT_UI_MEDIUM))
                .padding([2, 7])
                .style(theme::pill_button_style(active))
                .on_press(Message::NotebookFilterChanged(next)),
        );
    }

    let mut stats_row = row![
        text(format!(
            "Günü gelen kart: {}",
            app.quiz_analytics.due_srs_count
        ))
        .size(11.5)
        .color(theme::TEXT_SECONDARY),
        text(format!(
            "·  Test ort.: %{} ({})",
            app.quiz_analytics.avg_percent, app.quiz_analytics.total_quizzes
        ))
        .size(11.5)
        .color(theme::TEXT_MUTED),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    if let Some(weak) = &app.quiz_analytics.weakest_topic {
        stats_row = stats_row.push(
            container(text(format!("Zayıf: {weak}")).size(10.5).color(theme::WARN))
                .padding([2, 6])
                .style(theme::badge_style),
        );
    }
    stats_row = stats_row.push(space::horizontal());
    if app.quiz_analytics.due_srs_count > 0 {
        stats_row = stats_row.push(
            button(text("Tekrarı başlat").size(11.5).font(theme::FONT_UI_MEDIUM))
                .padding([4, 10])
                .style(theme::primary_button_style)
                .on_press(Message::StartDueSrsReview),
        );
    }

    let focus_label = match (app.focus_is_break, app.focus_seconds_left) {
        (true, Some(s)) => format!("Mola {:02}:{:02}", s / 60, s % 60),
        (false, Some(s)) => format!("Odak {:02}:{:02}", s / 60, s % 60),
        _ => "Odak 25:00".to_string(),
    };
    let mut tools_row = row![
        button(
            row![
                svg_icon(
                    "clock",
                    if app.focus_running {
                        "#b8a6f2"
                    } else {
                        "#8f98ad"
                    },
                    12.0,
                ),
                text(focus_label).size(11.0).font(theme::FONT_MONO),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([4, 8])
        .style(theme::pill_button_style(app.focus_running))
        .on_press(Message::ToggleFocusTimer),
    ]
    .spacing(5)
    .align_y(Alignment::Center);
    if app.focus_seconds_left.is_some() {
        tools_row = tools_row.push(
            button(svg_icon("refresh", "#8f98ad", 11.5))
                .padding([4, 6])
                .style(theme::secondary_button_style)
                .on_press(Message::ResetFocusTimer),
        );
    }
    tools_row = tools_row
        .push(space::horizontal())
        .push(
            button(text("Anki al").size(11.0).font(theme::FONT_UI_MEDIUM))
                .padding([4, 8])
                .style(theme::secondary_button_style)
                .on_press(Message::ImportAnkiTsv),
        )
        .push(
            button(text("Anki (.tsv)").size(11.0).font(theme::FONT_UI_MEDIUM))
                .padding([4, 8])
                .style(theme::secondary_button_style)
                .on_press(Message::ExportAnkiTsv),
        )
        .push(
            button(text("Föy (.md)").size(11.0).font(theme::FONT_UI_MEDIUM))
                .padding([4, 8])
                .style(theme::secondary_button_style)
                .on_press(Message::ExportStudySheet),
        );

    let stats_bar = container(column![stats_row, tools_row].spacing(6))
        .padding([7, 10])
        .width(Length::Fill)
        .style(theme::editor_box_style);

    let has_tags = !extract_notebook_tags(&app.notebook_content).is_empty();
    let mut root_col = column![toolbar, stats_bar, filter_row].spacing(8).height(Length::Fill);
    if has_tags {
        root_col = root_col.push(scrollable(tag_row).direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(2).scroller_width(2),
        )));
    }
    root_col.push(body).into()
}
