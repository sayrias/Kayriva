use crate::icons::svg_icon;
use crate::state::{
    ChecklistWidgetState, FlashcardWidgetState, Message, MindmapWidgetState, QuizWidgetState,
    StudyBuilderDraft, StudyBuilderMode,
};
use crate::theme;
use iced::widget::{button, column, container, progress_bar, row, rule, space, text, text_input, Column};
use iced::{Alignment, Element, Length};

const LETTERS: &[&str] = &["A", "B", "C", "D", "E", "F", "G", "H"];
const COUNT_OPTIONS: &[usize] = &[3, 5, 10, 15];
const DIFF_OPTIONS: &[&str] = &["Kolay", "Orta", "Zor", "Sınav"];

pub fn view_quiz_card<'a>(msg_idx: usize, state: &'a QuizWidgetState) -> Element<'a, Message> {
    let total = state.deck.questions.len();
    let cur = state.current.min(total.saturating_sub(1));
    let answered_count = state.submitted.iter().filter(|&&s| s).count();

    // Header: title + progress on left; timer + compact < > nav buttons on top-right
    let mut nav_btns = row![].spacing(4).align_y(Alignment::Center);
    if !state.finished {
        let timer_label = match state.timer_seconds_left {
            Some(secs) => format!("{:02}:{:02}", secs / 60, secs % 60),
            None => "Süre".to_string(),
        };
        let urgent = state.timer_seconds_left.is_some_and(|s| s <= 30);
        nav_btns = nav_btns.push(
            button(
                row![
                    svg_icon(
                        "clock",
                        if urgent {
                            "#f87171"
                        } else if state.timer_running {
                            "#b8a6f2"
                        } else {
                            "#8f98ad"
                        },
                        12.5,
                    ),
                    text(timer_label)
                        .size(11.5)
                        .font(theme::FONT_MONO)
                        .color(if urgent {
                            theme::DIFF_DEL
                        } else if state.timer_running {
                            theme::ACCENT
                        } else {
                            theme::TEXT_SECONDARY
                        }),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([4, 8])
            .style(theme::pill_button_style(state.timer_running))
            .on_press(Message::QuizToggleTimer(msg_idx)),
        );
    }
    if !state.finished && cur > 0 {
        nav_btns = nav_btns.push(
            button(svg_icon("chevron-left", "#c7cedc", 14.0))
                .padding([5, 6])
                .style(theme::secondary_button_style)
                .on_press(Message::QuizPrev(msg_idx)),
        );
    }
    if !state.finished && cur + 1 < total {
        nav_btns = nav_btns.push(
            button(svg_icon("chevron-right", "#c7cedc", 14.0))
                .padding([5, 6])
                .style(theme::secondary_button_style)
                .on_press(Message::QuizNext(msg_idx)),
        );
    }

    let meta_txt = if state.finished {
        format!("Tamamlandı · {total} soru")
    } else if !state.deck.difficulty.is_empty() {
        format!("Soru {} / {total} · {}", cur + 1, state.deck.difficulty)
    } else {
        format!("Soru {} / {total}", cur + 1)
    };

    let header = column![
        row![
            row![
                svg_icon("sparkles", "#b8a6f2", 14.0),
                column![
                    text(&state.deck.title)
                        .size(13.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    text(meta_txt).size(11.5).color(theme::TEXT_MUTED),
                ]
                .spacing(1),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            space::horizontal(),
            nav_btns,
        ]
        .align_y(Alignment::Center),
        progress_bar(0.0..=total.max(1) as f32, answered_count as f32).girth(Length::Fixed(4.0)),
    ]
    .spacing(8);

    if state.finished {
        let (correct, total_q) = state.score();
        let wrong_count = total_q.saturating_sub(correct);
        let pct = if total_q == 0 {
            0
        } else {
            ((correct * 100) as f32 / total_q as f32).round() as usize
        };

        let mut dots = row![].spacing(5).align_y(Alignment::Center);
        for (qi, q) in state.deck.questions.iter().enumerate() {
            let is_ok = state.submitted.get(qi).copied().unwrap_or(false)
                && state.answers.get(qi).copied().flatten() == Some(q.correct_index);
            let pill_color = if is_ok {
                theme::DIFF_ADD
            } else {
                theme::DIFF_DEL
            };
            dots = dots.push(
                container(
                    text(format!("{}", qi + 1))
                        .size(11)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(pill_color),
                )
                .padding([3, 8])
                .style(theme::badge_style),
            );
        }

        let mut retry_row = row![
            button(
                row![
                    svg_icon("refresh", "#c7cedc", 13.0),
                    text("Baştan çöz").size(12).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .style(theme::secondary_button_style)
            .on_press(Message::QuizRetryAll(msg_idx)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if wrong_count > 0 {
            retry_row = retry_row.push(
                button(
                    row![
                        svg_icon("x-circle", "#f87171", 13.0),
                        text(format!("Yanlışları tekrar çöz ({wrong_count})"))
                            .size(12)
                            .font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .style(theme::danger_button_style)
                .on_press(Message::QuizRetryWrong(msg_idx)),
            );
            retry_row = retry_row.push(
                button(
                    row![
                        svg_icon("book", "#c7cedc", 13.0),
                        text("Yanlışları notlara kaydet")
                            .size(12)
                            .font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([6, 11])
                .style(theme::secondary_button_style)
                .on_press(Message::SaveQuizWrongToNotebook(msg_idx)),
            );
        }

        let mut count_row = row![text("Soru:").size(11.5).color(theme::TEXT_MUTED)]
            .spacing(5)
            .align_y(Alignment::Center);
        for &n in COUNT_OPTIONS {
            count_row = count_row.push(
                button(text(format!("{n}")).size(11.5).font(theme::FONT_UI_MEDIUM))
                    .padding([4, 9])
                    .style(theme::pill_button_style(state.next_count == n))
                    .on_press(Message::QuizNextCountChanged(msg_idx, n)),
            );
        }

        let mut diff_row = row![text("Zorluk:").size(11.5).color(theme::TEXT_MUTED)]
            .spacing(5)
            .align_y(Alignment::Center);
        for &d in DIFF_OPTIONS {
            diff_row = diff_row.push(
                button(text(d).size(11.5).font(theme::FONT_UI_MEDIUM))
                    .padding([4, 9])
                    .style(theme::pill_button_style(state.next_difficulty == d))
                    .on_press(Message::QuizNextDifficultyChanged(msg_idx, d.to_string())),
            );
        }

        let new_quiz_box = container(
            column![
                text("Yeni sorular oluştur")
                    .size(12.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                text_input("Konu (ör. Türev, Osmanlı Tarihi…)", &state.next_topic)
                    .on_input(move |v| Message::QuizNextTopicChanged(msg_idx, v))
                    .size(12.5)
                    .padding([7, 10])
                    .style(theme::input_style),
                row![count_row, space::horizontal(), diff_row].align_y(Alignment::Center),
                row![
                    space::horizontal(),
                    button(
                        row![
                            svg_icon("sparkles", "#0b0d12", 13.0),
                            text("Yeni test oluştur").size(12).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 14])
                    .style(theme::primary_button_style)
                    .on_press(Message::QuizRequestNew(msg_idx)),
                ],
            ]
            .spacing(8),
        )
        .padding(12)
        .width(Length::Fill)
        .style(theme::editor_box_style);

        let body = column![
            header,
            rule::horizontal(1),
            row![
                column![
                    text(format!("{correct} / {total_q} Doğru"))
                        .size(20)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(if pct >= 70 {
                            theme::DIFF_ADD
                        } else if pct >= 40 {
                            theme::ACCENT
                        } else {
                            theme::DIFF_DEL
                        }),
                    text(format!("Başarı oranı: %{pct}"))
                        .size(12)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
                space::horizontal(),
                dots,
            ]
            .align_y(Alignment::Center),
            retry_row,
            new_quiz_box,
        ]
        .spacing(12);

        return container(body)
            .padding(18)
            .max_width(760)
            .width(Length::Fill)
            .style(theme::card_style)
            .into();
    }

    let q = &state.deck.questions[cur];
    let selected = state.answers.get(cur).copied().flatten();
    let is_submitted = state.submitted.get(cur).copied().unwrap_or(false);
    let pulse = state.reveal_progress;

    let mut opts_col = Column::new().spacing(8);
    for (oi, opt) in q.options.iter().enumerate() {
        let letter = LETTERS.get(oi).copied().unwrap_or("•");
        let is_sel = selected == Some(oi);
        let is_correct = oi == q.correct_index;
        let reveal_state = if !is_submitted {
            None
        } else if is_correct {
            Some(true)
        } else if is_sel {
            Some(false)
        } else {
            None
        };

        let mut opt_row = row![
            container(
                text(letter)
                    .size(11.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(match reveal_state {
                        Some(true) => theme::DIFF_ADD,
                        Some(false) => theme::DIFF_DEL,
                        None if is_sel => theme::ACCENT,
                        None => theme::TEXT_MUTED,
                    }),
            )
            .padding([3, 7])
            .style(theme::badge_style),
            text(opt)
                .size(13)
                .color(theme::TEXT_PRIMARY)
                .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        if is_submitted && is_correct {
            opt_row = opt_row.push(svg_icon("check-circle", "#4ade80", 15.0));
        } else if is_submitted && is_sel && !is_correct {
            opt_row = opt_row.push(svg_icon("x-circle", "#f87171", 15.0));
        }

        let mut btn = button(opt_row)
            .width(Length::Fill)
            .padding([10, 12])
            .style(theme::quiz_option_style(is_sel, reveal_state, pulse));
        if !is_submitted {
            btn = btn.on_press(Message::QuizSelectOption(msg_idx, oi));
        }
        opts_col = opts_col.push(btn);
    }

    let mut content = column![
        header,
        rule::horizontal(1),
        text(&q.question)
            .size(14.5)
            .font(theme::FONT_UI_SEMIBOLD)
            .color(theme::TEXT_PRIMARY),
        opts_col,
    ]
    .spacing(12);

    if is_submitted {
        let user_correct = selected == Some(q.correct_index);
        let correct_letter = LETTERS.get(q.correct_index).copied().unwrap_or("?");
        let headline = if user_correct {
            "Doğru cevap!".to_string()
        } else {
            format!("Yanlış · Doğru cevap: {correct_letter}")
        };
        let mut fb_col = column![
            row![
                svg_icon(
                    if user_correct { "check-circle" } else { "x-circle" },
                    if user_correct { "#4ade80" } else { "#f87171" },
                    15.0,
                ),
                text(headline)
                    .size(12.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(if user_correct {
                        theme::DIFF_ADD
                    } else {
                        theme::DIFF_DEL
                    }),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        ]
        .spacing(4);
        if !q.explanation.trim().is_empty() {
            fb_col = fb_col.push(
                text(&q.explanation)
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            );
        }
        content = content.push(
            container(fb_col)
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::feedback_banner_style(user_correct, pulse)),
        );
    }

    let hint_open = state.hint_shown.get(cur).copied().unwrap_or(false);
    if !is_submitted && hint_open && !q.hint.trim().is_empty() {
        content = content.push(
            container(
                row![
                    svg_icon("thinking", "#b8a6f2", 14.0),
                    text(format!("İpucu: {}", q.hint))
                        .size(12)
                        .color(theme::TEXT_SECONDARY),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .padding([8, 11])
            .width(Length::Fill)
            .style(theme::accent_badge_style),
        );
    }

    let mut footer = row![].spacing(8).align_y(Alignment::Center);
    if !is_submitted && !q.hint.trim().is_empty() {
        footer = footer.push(
            button(
                row![
                    svg_icon("thinking", "#b8a6f2", 13.0),
                    text(if hint_open { "İpucunu gizle" } else { "İpucu" })
                        .size(12)
                        .font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([6, 11])
            .style(theme::secondary_button_style)
            .on_press(Message::QuizToggleHint(msg_idx)),
        );
    }
    footer = footer.push(space::horizontal());
    if !is_submitted {
        let mut submit_btn = button(text("Gönder").size(12.5).font(theme::FONT_UI_MEDIUM))
            .padding([7, 16])
            .style(if selected.is_some() {
                theme::primary_button_style
            } else {
                theme::secondary_button_style
            });
        if selected.is_some() {
            submit_btn = submit_btn.on_press(Message::QuizSubmit(msg_idx));
        }
        footer = footer.push(submit_btn);
    } else if cur + 1 < total {
        footer = footer.push(
            button(
                row![
                    text("Geç").size(12.5).font(theme::FONT_UI_MEDIUM),
                    svg_icon("chevron-right", "#0b0d12", 14.0),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([7, 16])
            .style(theme::primary_button_style)
            .on_press(Message::QuizNext(msg_idx)),
        );
    } else {
        footer = footer.push(
            button(
                row![
                    svg_icon("check-circle", "#0b0d12", 14.0),
                    text("Bitir").size(12.5).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([7, 16])
            .style(theme::primary_button_style)
            .on_press(Message::QuizFinish(msg_idx)),
        );
    }

    content = content.push(footer);
    container(content)
        .padding(18)
        .max_width(760)
        .width(Length::Fill)
        .style(theme::card_style)
        .into()
}
pub fn view_flashcard_card<'a>(
    msg_idx: usize,
    state: &'a FlashcardWidgetState,
) -> Element<'a, Message> {
    let total = state.deck.cards.len();
    let cur = state.current.min(total.saturating_sub(1));
    let card = &state.deck.cards[cur];
    let known_count = state.known.iter().filter(|k| **k == Some(true)).count();

    let mut nav = row![
        button(
            row![
                svg_icon("refresh", "#c7cedc", 12.0),
                text("Karıştır").size(11.5).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding([5, 8])
        .style(theme::secondary_button_style)
        .on_press(Message::FlashcardShuffle(msg_idx)),
    ]
    .spacing(4)
    .align_y(Alignment::Center);
    if cur > 0 {
        nav = nav.push(
            button(svg_icon("chevron-left", "#c7cedc", 14.0))
                .padding([5, 6])
                .style(theme::secondary_button_style)
                .on_press(Message::FlashcardPrev(msg_idx)),
        );
    }
    if cur + 1 < total {
        nav = nav.push(
            button(svg_icon("chevron-right", "#c7cedc", 14.0))
                .padding([5, 6])
                .style(theme::secondary_button_style)
                .on_press(Message::FlashcardNext(msg_idx)),
        );
    }

    let face_label = if state.flipped { "Cevap" } else { "Soru / Kavram" };
    let face_text = if state.flipped { &card.back } else { &card.front };
    let mut face_col = column![
        text(face_label)
            .size(11)
            .font(theme::FONT_UI_MEDIUM)
            .color(theme::ACCENT),
        text(face_text)
            .size(15)
            .font(theme::FONT_UI_SEMIBOLD)
            .color(theme::TEXT_PRIMARY),
    ]
    .spacing(8);
    if !state.flipped && !card.hint.trim().is_empty() {
        face_col = face_col.push(
            text(format!("İpucu: {}", card.hint))
                .size(12)
                .color(theme::TEXT_DIM),
        );
    }

    let surface = button(
        container(face_col)
            .padding(20)
            .width(Length::Fill)
            .style(theme::editor_box_style),
    )
    .width(Length::Fill)
    .padding(0)
    .style(theme::ghost_button_style(false))
    .on_press(Message::FlashcardFlip(msg_idx));

    let footer = row![
        button(
            text(if state.flipped {
                "Soruyu göster"
            } else {
                "Cevabı göster"
            })
            .size(12)
            .font(theme::FONT_UI_MEDIUM),
        )
        .padding([6, 12])
        .style(theme::secondary_button_style)
        .on_press(Message::FlashcardFlip(msg_idx)),
        space::horizontal(),
        button(text("Tekrar et").size(12).font(theme::FONT_UI_MEDIUM))
            .padding([6, 11])
            .style(theme::danger_button_style)
            .on_press(Message::FlashcardMark(msg_idx, false)),
        button(
            row![
                svg_icon("check-circle", "#0b0d12", 13.0),
                text("Biliyorum").size(12).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::primary_button_style)
        .on_press(Message::FlashcardMark(msg_idx, true)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(
        column![
            row![
                row![
                    svg_icon("layers", "#b8a6f2", 14.0),
                    column![
                        text(&state.deck.title)
                            .size(13.5)
                            .font(theme::FONT_UI_SEMIBOLD)
                            .color(theme::TEXT_PRIMARY),
                        text(format!(
                            "Kart {} / {total} · {known_count} öğrenildi",
                            cur + 1
                        ))
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                    ]
                    .spacing(1),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                space::horizontal(),
                nav,
            ]
            .align_y(Alignment::Center),
            surface,
            footer,
        ]
        .spacing(12),
    )
    .padding(18)
    .max_width(760)
    .width(Length::Fill)
    .style(theme::card_style)
    .into()
}

pub fn view_checklist_card<'a>(
    msg_idx: usize,
    state: &'a ChecklistWidgetState,
) -> Element<'a, Message> {
    let total = state.deck.items.len();
    let done = state.deck.items.iter().filter(|i| i.done).count();
    let mut items_col = Column::new().spacing(6);
    for (idx, it) in state.deck.items.iter().enumerate() {
        items_col = items_col.push(
            button(
                row![
                    svg_icon(
                        if it.done { "check-circle" } else { "clock" },
                        if it.done { "#4ade80" } else { "#636b7e" },
                        14.0,
                    ),
                    text(&it.text)
                        .size(13)
                        .color(if it.done {
                            theme::TEXT_MUTED
                        } else {
                            theme::TEXT_PRIMARY
                        }),
                ]
                .spacing(9)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(theme::ghost_button_style(it.done))
            .on_press(Message::ChecklistToggle(msg_idx, idx)),
        );
    }

    let mut footer = row![space::horizontal()].align_y(Alignment::Center);
    if done < total {
        footer = footer.push(
            button(
                row![
                    svg_icon("sparkles", "#c7cedc", 13.0),
                    text("Kalanları açıkla").size(12).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([6, 12])
            .style(theme::secondary_button_style)
            .on_press(Message::ChecklistAskRemaining(msg_idx)),
        );
    }

    container(
        column![
            row![
                svg_icon("plan", "#b8a6f2", 14.0),
                text(&state.deck.title)
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                space::horizontal(),
                text(format!("{done} / {total}"))
                    .size(11.5)
                    .font(theme::FONT_UI_MEDIUM)
                    .color(if done == total {
                        theme::DIFF_ADD
                    } else {
                        theme::TEXT_MUTED
                    }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            progress_bar(0.0..=total.max(1) as f32, done as f32).girth(Length::Fixed(4.0)),
            items_col,
            footer,
        ]
        .spacing(10),
    )
    .padding(18)
    .max_width(760)
    .width(Length::Fill)
    .style(theme::card_style)
    .into()
}

pub fn view_study_builder_bar<'a>(draft: &'a StudyBuilderDraft) -> Element<'a, Message> {
    let mode_tabs = container(
        row![
            button(text("Test").size(11.5).font(theme::FONT_UI_MEDIUM))
                .padding([4, 10])
                .style(theme::segmented_tab_style(draft.mode == StudyBuilderMode::Quiz))
                .on_press(Message::ToggleStudyBuilder(Some(StudyBuilderMode::Quiz))),
            button(text("Bilgi kartı").size(11.5).font(theme::FONT_UI_MEDIUM))
                .padding([4, 10])
                .style(theme::segmented_tab_style(
                    draft.mode == StudyBuilderMode::Flashcards,
                ))
                .on_press(Message::ToggleStudyBuilder(Some(
                    StudyBuilderMode::Flashcards,
                ))),
            button(text("Kontrol listesi").size(11.5).font(theme::FONT_UI_MEDIUM))
                .padding([4, 10])
                .style(theme::segmented_tab_style(
                    draft.mode == StudyBuilderMode::Checklist,
                ))
                .on_press(Message::ToggleStudyBuilder(Some(
                    StudyBuilderMode::Checklist,
                ))),
            button(text("Kavram haritası").size(11.5).font(theme::FONT_UI_MEDIUM))
                .padding([4, 10])
                .style(theme::segmented_tab_style(
                    draft.mode == StudyBuilderMode::Mindmap,
                ))
                .on_press(Message::ToggleStudyBuilder(Some(
                    StudyBuilderMode::Mindmap,
                ))),
        ]
        .spacing(2),
    )
    .padding(2)
    .style(theme::segmented_bar_style);

    let mut body = column![
        row![
            svg_icon("sparkles", "#b8a6f2", 14.0),
            text("Çalışma materyali oluştur")
                .size(12.5)
                .font(theme::FONT_UI_SEMIBOLD)
                .color(theme::TEXT_PRIMARY),
            space::horizontal(),
            mode_tabs,
            button(svg_icon("close", "#8f98ad", 13.0))
                .padding([3, 5])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ToggleStudyBuilder(None)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text_input("Konu (ör. Newton Yasaları, Rust Ownership, SQL Join…)", &draft.topic)
            .on_input(Message::StudyBuilderTopicChanged)
            .on_submit(Message::SubmitStudyBuilder)
            .size(12.5)
            .padding([7, 10])
            .style(theme::input_style),
    ]
    .spacing(8);

    let mut options_row = row![].spacing(6).align_y(Alignment::Center);
    if matches!(
        draft.mode,
        StudyBuilderMode::Quiz | StudyBuilderMode::Flashcards
    ) {
        options_row = options_row.push(text("Adet:").size(11.5).color(theme::TEXT_MUTED));
        for &n in COUNT_OPTIONS {
            options_row = options_row.push(
                button(text(format!("{n}")).size(11.5).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::pill_button_style(draft.count == n))
                    .on_press(Message::StudyBuilderCountChanged(n)),
            );
        }
    }
    if draft.mode == StudyBuilderMode::Quiz {
        options_row = options_row.push(space::horizontal().width(Length::Fixed(8.0)));
        options_row = options_row.push(text("Zorluk:").size(11.5).color(theme::TEXT_MUTED));
        for &d in DIFF_OPTIONS {
            options_row = options_row.push(
                button(text(d).size(11.5).font(theme::FONT_UI_MEDIUM))
                    .padding([3, 8])
                    .style(theme::pill_button_style(draft.difficulty == d))
                    .on_press(Message::StudyBuilderDifficultyChanged(d.to_string())),
            );
        }
    }
    options_row = options_row.push(space::horizontal());
    options_row = options_row.push(
        button(
            row![
                svg_icon("sparkles", "#0b0d12", 12.5),
                text("Oluştur").size(12).font(theme::FONT_UI_MEDIUM),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .padding([6, 14])
        .style(theme::primary_button_style)
        .on_press(Message::SubmitStudyBuilder),
    );
    body = body.push(options_row);

    container(body)
        .padding([11, 14])
        .max_width(820)
        .width(Length::Fill)
        .style(theme::card_style)
        .into()
}

pub fn view_mindmap_card<'a>(
    msg_idx: usize,
    state: &'a MindmapWidgetState,
) -> Element<'a, Message> {
    let mut branches_col = Column::new().spacing(8);
    for (b_idx, br) in state.deck.branches.iter().enumerate() {
        let is_open = state.expanded.get(b_idx).copied().unwrap_or(false);
        let mut br_col = Column::new().spacing(6).push(
            button(
                row![
                    svg_icon(
                        if is_open { "chevron-down" } else { "chevron-right" },
                        "#b8a6f2",
                        13.0,
                    ),
                    text(&br.label)
                        .size(13)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    text(format!("{} alt kavram", br.children.len()))
                        .size(11)
                        .color(theme::TEXT_DIM),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 8])
            .style(theme::ghost_button_style(is_open))
            .on_press(Message::MindmapToggleBranch(msg_idx, b_idx)),
        );
        if is_open {
            if !br.note.trim().is_empty() {
                br_col = br_col.push(
                    text(&br.note)
                        .size(12)
                        .color(theme::TEXT_SECONDARY),
                );
            }
            if !br.children.is_empty() {
                let mut chips = Column::new().spacing(4);
                for ch in &br.children {
                    chips = chips.push(
                        container(text(ch).size(12).color(theme::TEXT_SECONDARY))
                            .padding([4, 9])
                            .width(Length::Fill)
                            .style(theme::badge_style),
                    );
                }
                br_col = br_col.push(chips);
            }
            br_col = br_col.push(
                row![
                    space::horizontal(),
                    button(
                        row![
                            svg_icon("sparkles", "#c7cedc", 12.0),
                            text("Bu dalı açıkla").size(11.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .padding([4, 10])
                    .style(theme::secondary_button_style)
                    .on_press(Message::MindmapAskBranch(msg_idx, b_idx)),
                ],
            );
        }
        branches_col = branches_col.push(
            container(br_col)
                .padding([8, 10])
                .width(Length::Fill)
                .style(theme::editor_box_style),
        );
    }

    container(
        column![
            row![
                svg_icon("fork", "#b8a6f2", 14.0),
                text(&state.deck.title)
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
                space::horizontal(),
                container(
                    text(&state.deck.root)
                        .size(11.5)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(theme::ACCENT),
                )
                .padding([3, 9])
                .style(theme::accent_badge_style),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            rule::horizontal(1),
            branches_col,
        ]
        .spacing(10),
    )
    .padding(18)
    .max_width(760)
    .width(Length::Fill)
    .style(theme::card_style)
    .into()
}
