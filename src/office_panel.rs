use crate::{PentaKuru, office, system, ui_theme as theme};
use eframe::egui::{self, ViewportId};
use serde_json::json;
use std::sync::atomic::Ordering;

impl PentaKuru {
    pub(super) fn poll_office(&mut self, ctx: &egui::Context) {
        if !self.prefs.utilities.enable_office {
            self.office.cancel.store(true, Ordering::Relaxed);
            self.office_open = false;
            self.office.installation_attempted = false;
        }
        if let Some(result) = system::take(&mut self.office.job) {
            match result {
                Ok(office::ResultItem::Indexed(files)) => {
                    self.office.files = files;
                    self.office.indexed = true;
                    self.office.status.clear();
                }
                Ok(office::ResultItem::Labeled(files)) => self.office.files = files,
                Ok(office::ResultItem::Opened(mut file)) => {
                    file.last_opened = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |duration| duration.as_nanos() as u64);
                    if let Some(saved) = self
                        .office
                        .files
                        .iter_mut()
                        .find(|item| item.path == file.path)
                    {
                        saved.last_opened = file.last_opened;
                    } else {
                        self.office.files.push(file);
                    }
                    let _ = office::save_library(&self.office.files);
                    self.office.status = "Đã mở trong LibreOffice.".into();
                }
                Ok(office::ResultItem::Updated(results)) => {
                    self.office.status = results
                        .into_iter()
                        .map(|(path, _, status)| {
                            format!(
                                "{}: {status}",
                                path.file_name().unwrap_or_default().to_string_lossy()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                }
                #[cfg(windows)]
                Ok(office::ResultItem::Installed(message)) => self.office.status = message,
                Err(error) => self.office.status = error,
            }
        }
        if self.office.job.is_none()
            && let Some(file) = self.office.pending_open.take()
        {
            self.open_office_file(ctx, file);
        }
        if self.prefs.utilities.enable_office
            && !self.smoke_test
            && !self.office.installation_attempted
            && self.office.job.is_none()
            && office::program(&self.prefs.office).is_none()
        {
            self.office.installation_attempted = true;
            self.office.status = "Đang tải/cài LibreOffice lần đầu…".into();
            self.office.job = Some(system::Job::spawn(ctx, office::install));
        }
    }
    fn start_office_index(&mut self, ctx: &egui::Context) {
        if self.office.job.is_some() {
            return;
        }
        let settings = self.prefs.office.clone();
        let cancel = self.office.cancel.clone();
        cancel.store(false, Ordering::Relaxed);
        self.office.status = "Đang quét tài liệu…".into();
        self.office.job = Some(system::Job::spawn(ctx, move || {
            office::index(&settings, &cancel).map(office::ResultItem::Indexed)
        }));
    }
    pub(super) fn office_settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Office · Writer / Impress / Calc", |ui| {
            if ui
                .checkbox(
                    &mut self.prefs.utilities.enable_office,
                    "Bật tiện ích Office",
                )
                .changed()
                && !self.prefs.utilities.enable_office
            {
                self.office.cancel.store(true, Ordering::Relaxed);
                self.office_open = false;
            }
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.prefs.office.writer, "Writer · Word");
                ui.checkbox(&mut self.prefs.office.impress, "Impress · PowerPoint");
                ui.checkbox(&mut self.prefs.office.calc, "Calc · Excel");
            });
            theme::caption(
                ui,
                "Mở tài liệu trong LibreOffice thật. Không thêm phím tắt.",
            );
            ui.label("Thư mục tài liệu (mỗi dòng một đường dẫn)");
            ui.add(
                egui::TextEdit::multiline(&mut self.prefs.office.roots)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.label("Thư mục program của LibreOffice (để trống: tự tìm)");
            ui.text_edit_singleline(&mut self.prefs.office.program);
            let found = office::program(&self.prefs.office).is_some();
            theme::caption(
                ui,
                if found {
                    "LibreOffice đã sẵn sàng trên máy."
                } else {
                    "Chưa tìm thấy LibreOffice; cài khi bật tiện ích."
                },
            );
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.prefs.utilities.enable_office,
                        egui::Button::new("Mở Office"),
                    )
                    .clicked()
                {
                    self.office_open = true;
                }
                if ui
                    .add_enabled(
                        self.prefs.utilities.enable_office && !found && self.office.job.is_none(),
                        egui::Button::new("Cài LibreOffice"),
                    )
                    .clicked()
                {
                    self.office.status = "Đang tải/cài LibreOffice…".into();
                    self.office.job = Some(system::Job::spawn(ui.ctx(), office::install));
                }
            });
            if !self.office.status.is_empty() {
                theme::caption(ui, &self.office.status);
            }
        });
    }
    pub(super) fn office_window(&mut self, ctx: &egui::Context) {
        if !self.office_open || !self.prefs.utilities.enable_office {
            return;
        }
        if !self.office.indexed && self.office.job.is_none() && !self.smoke_test {
            self.start_office_index(ctx);
        }
        let height = if self.office.status.is_empty() {
            64.0
        } else {
            88.0
        };
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("office"),
            egui::ViewportBuilder::default()
                .with_title("PentaKuru · Office")
                .with_transparent(false)
                .with_has_shadow(false)
                .with_inner_size([400.0, height])
                .with_min_inner_size([340.0, 64.0])
                .with_resizable(false)
                .with_always_on_top(),
            |ui, _| {
                crate::system::apply_flat_window("PentaKuru · Office");
                if ui.input(|i| i.viewport().close_requested()) {
                    self.office_open = false;
                    self.office.search_open = false;
                    self.office.cancel.store(true, Ordering::Relaxed);
                }
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(10))
                    .show(ui, |ui| {
                        self.office_ui(ui);
                    });
            },
        );
        if self.office.search_open {
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of("office_search"),
                egui::ViewportBuilder::default()
                    .with_title("PentaKuru · Tìm tài liệu")
                    .with_transparent(false)
                    .with_has_shadow(false)
                    .with_inner_size([420.0, 440.0])
                    .with_min_inner_size([320.0, 200.0])
                    .with_resizable(true)
                    .with_always_on_top(),
                |ui, _| {
                    crate::system::apply_flat_window("PentaKuru · Tìm tài liệu");
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.office.search_open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(10))
                        .show(ui, |ui| {
                            self.office_search_ui(ui);
                        });
                },
            );
        }
    }
    /// Launcher: the three LibreOffice apps plus a separate quick-search window.
    pub(super) fn office_ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        let busy = self.office.job.is_some();
        let mut create_kind = None;
        let width = (ui.available_width() - 44.0 - 18.0) / 3.0;
        ui.horizontal(|ui| {
            for (kind, glyph, name) in [
                (office::Kind::Word, theme::Glyph::Word, "Writer"),
                (office::Kind::Excel, theme::Glyph::Excel, "Calc"),
                (
                    office::Kind::PowerPoint,
                    theme::Glyph::Presentation,
                    "Impress",
                ),
            ] {
                if create_button(ui, glyph, name, width, !busy).clicked() {
                    create_kind = Some(kind);
                }
            }
            if office_icon(
                ui,
                theme::Glyph::Search,
                "Tìm nhanh tài liệu",
                true,
                self.office.search_open,
            )
            .clicked()
            {
                self.office.search_open = !self.office.search_open;
                self.office.search_focus = self.office.search_open;
            }
        });
        if !self.office.status.is_empty() || busy {
            ui.horizontal(|ui| {
                if busy {
                    ui.spinner();
                }
                theme::caption(ui, &self.office.status);
            });
        }
        if let Some(kind) = create_kind {
            match kind {
                office::Kind::Word => self.prefs.office.writer = true,
                office::Kind::Excel => self.prefs.office.calc = true,
                office::Kind::PowerPoint => self.prefs.office.impress = true,
            }
            let settings = self.prefs.office.clone();
            self.office.status = format!("Đang mở {} mới…", kind.label());
            self.office.job = Some(system::Job::spawn(ui.ctx(), move || {
                office::create(&settings, kind)
            }));
        }
    }
    /// Separate quick-search window: type, Enter opens the top match.
    pub(super) fn office_search_ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        let busy = self.office.job.is_some();
        let mut open_file = None;
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 38.0).max(120.0);
            let search = ui.add_sized(
                [width, 30.0],
                egui::TextEdit::singleline(&mut self.office.query)
                    .font(egui::FontId::proportional(13.0))
                    .hint_text("Tìm tên file hoặc thư mục… (Enter mở file đầu)")
                    .margin(egui::vec2(10.0, 6.0)),
            );
            if std::mem::take(&mut self.office.search_focus) {
                search.request_focus();
            }
            if search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.office.search_enter = true;
            }
            if office_icon(ui, theme::Glyph::Refresh, "Quét lại tài liệu", !busy, false).clicked()
            {
                self.start_office_index(ui.ctx());
            }
        });
        let query = system::fold(self.office.query.trim());
        let mut files: Vec<_> = self
            .office
            .files
            .iter()
            .filter(|f| {
                query.is_empty()
                    || system::matches_terms(
                        &format!("{} {} {}", f.name, f.path.display(), f.labels.join(" ")),
                        &query,
                    )
            })
            .cloned()
            .collect();
        files.sort_by_cached_key(|file| std::cmp::Reverse(file.last_opened));
        if std::mem::take(&mut self.office.search_enter) && !busy {
            open_file = files.first().cloned();
        }
        theme::caption(
            ui,
            if self.office.indexed || !files.is_empty() {
                format!("{} tài liệu · vừa mở ở đầu", files.len())
            } else {
                "Đang quét tài liệu…".to_owned()
            },
        );
        egui::ScrollArea::vertical()
            .id_salt("office-library")
            .min_scrolled_height(20.0)
            .auto_shrink([false, false])
            .show_rows(ui, 28.0, files.len(), |ui, range| {
                for file in &files[range] {
                    let response = ui
                        .add_enabled(
                            !busy,
                            egui::Button::new(egui::RichText::new(&file.name).size(14.0))
                                .frame(false)
                                .truncate(),
                        )
                        .on_hover_text(file.path.display().to_string());
                    if response.clicked() {
                        open_file = Some(file.clone());
                    }
                }
            });
        if let Some(file) = open_file {
            self.open_office_file(ui.ctx(), file);
        }
    }
    /// Extra height the AI dock needs for the @DOC chip / choice list.
    pub(super) fn doc_strip_height(&self) -> f32 {
        let bound = if self.office.doc_bound.is_some() {
            30.0
        } else {
            0.0
        };
        let choices = self.office.doc_choices.len().min(6) as f32;
        bound
            + if choices > 0.0 {
                32.0 + 26.0 * choices
            } else {
                0.0
            }
    }

    /// Chat strip: attached document chip, and the @DOC / candidate picker.
    pub(super) fn doc_strip_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.ai_prompt.to_lowercase().trim_end().ends_with("@doc")
            && self.office.doc_list_job.is_none()
            && self.office.doc_choices.is_empty()
        {
            let settings = self.prefs.office.clone();
            self.office.doc_choices_bind = true;
            self.office.doc_list_job = Some(system::Job::spawn(&ctx, move || {
                office::open_documents(&settings)
            }));
        }
        if let Some(docs) = system::take(&mut self.office.doc_list_job) {
            let candidates = if docs.is_empty() {
                // Nothing open yet: offer the most recent documents instead.
                let mut recent = if self.office.files.is_empty() {
                    office::load_library()
                } else {
                    self.office.files.clone()
                };
                recent.sort_by_key(|f| std::cmp::Reverse(f.last_opened));
                recent
            } else {
                docs
            };
            let mut seen_paths = std::collections::HashSet::new();
            let mut unique = Vec::new();
            for file in candidates {
                if seen_paths.insert(file.path.clone()) {
                    unique.push(file);
                    if unique.len() == 6 {
                        break;
                    }
                }
            }
            self.office.doc_choices = unique;
            if self.office.doc_choices.is_empty() {
                self.ai_status =
                    Some("Chưa có tài liệu nào. Mở Writer/Calc/Impress trong Office trước.".into());
            }
        }
        if let Some(doc) = self.office.doc_bound.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("@DOC · {}", doc.name))
                        .small()
                        .color(egui::Color32::from_rgb(100, 220, 175)),
                )
                .on_hover_text(format!(
                    "AI đang làm việc trực tiếp trên tài liệu này\n{}",
                    doc.path.display()
                ));
                if ui
                    .small_button("×")
                    .on_hover_text("Ngắt AI khỏi tài liệu")
                    .clicked()
                {
                    self.office.doc_bound = None;
                    self.ai_status = Some(format!("AI đã ngắt khỏi {}.", doc.name));
                }
            });
        }
        if self.office.doc_choices.is_empty() {
            return;
        }
        let mut picked = None;
        ui.horizontal(|ui| {
            theme::caption(
                ui,
                if self.office.doc_choices_bind {
                    "Chọn tài liệu để AI làm việc cùng"
                } else {
                    "Chọn file cần mở"
                },
            );
            if ui
                .small_button("×")
                .on_hover_text("Đóng danh sách")
                .clicked()
            {
                self.office.doc_choices.clear();
                self.strip_doc_token();
            }
        });
        for (index, file) in self.office.doc_choices.iter().take(6).enumerate() {
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new(format!("{}. {}", index + 1, file.name)).size(13.0),
                    )
                    .frame(false)
                    .truncate(),
                )
                .on_hover_text(file.path.display().to_string())
                .clicked()
            {
                picked = Some(index);
            }
        }
        if let Some(index) = picked {
            self.pick_doc_choice(&ctx, index);
        }
    }

    fn strip_doc_token(&mut self) {
        let trimmed = self.ai_prompt.trim_end();
        if trimmed.to_lowercase().ends_with("@doc") {
            self.ai_prompt = trimmed[..trimmed.len() - 4].trim_end().to_owned();
        }
    }

    /// Choice `index` from the chat list: attach it (@DOC) or just open it.
    pub(super) fn pick_doc_choice(&mut self, ctx: &egui::Context, index: usize) {
        if index >= self.office.doc_choices.len() {
            return;
        }
        let file = self.office.doc_choices.remove(index);
        self.office.doc_choices.clear();
        if self.office.doc_choices_bind {
            self.strip_doc_token();
            self.ai_status = Some(format!(
                "AI đã gắn với {} · nhắn yêu cầu để viết/chỉnh, bấm × để ngắt.",
                file.name
            ));
            self.office.doc_bound = Some(file.clone());
        }
        self.open_office_file(ctx, file);
    }

    /// `open_document` chat action: one match opens, several become a choice list.
    pub(super) fn open_document_by_query(&mut self, query: &str) -> String {
        if self.office.files.is_empty() {
            self.office.files = office::load_library();
        }
        let folded = system::fold(query.trim());
        let mut hits: Vec<_> = self
            .office
            .files
            .iter()
            .filter(|f| {
                !folded.is_empty()
                    && system::matches_terms(&format!("{} {}", f.name, f.path.display()), &folded)
            })
            .cloned()
            .collect();
        hits.sort_by_key(|f| std::cmp::Reverse(f.last_opened));
        match hits.len() {
            0 => format!(
                "Chưa tìm thấy tài liệu khớp «{query}». Anh nhớ tên file, thư mục hoặc loại file (Word, Excel, PowerPoint) không?"
            ),
            1 => {
                let file = hits.remove(0);
                let name = file.name.clone();
                self.office.pending_open = Some(file);
                format!("Đang mở «{name}» trong LibreOffice.")
            }
            count => {
                hits.truncate(6);
                self.office.doc_choices = hits;
                self.office.doc_choices_bind = false;
                format!(
                    "Có {count} tài liệu khớp «{query}». Anh chọn file bên dưới (hoặc nhắn số thứ tự), hoặc nói thêm thư mục / loại file để em tìm chính xác hơn."
                )
            }
        }
    }

    /// Message sent while a document is attached: AI writes into it directly.
    /// Returns false when the message is not for the document.
    pub(super) fn send_to_bound_doc(&mut self, ctx: &egui::Context, prompt: &str) -> bool {
        let Some(doc) = self.office.doc_bound.clone() else {
            return false;
        };
        if !self.ai_attached_files.is_empty() || prompt.is_empty() {
            return false;
        }
        if !self.prefs.ai.ready() {
            self.ai_status = Some("Chưa cấu hình AI. Mở Cài đặt (Alt + Q) → Kết nối AI.".into());
            return true;
        }
        self.ai_history.push(crate::ai::Message {
            role: crate::ai::Role::User,
            text: format!("[@DOC {}] {prompt}", doc.name),
            images: Vec::new(),
        });
        self.ai_prompt.clear();
        let operation = office::doc_operation(prompt);
        let request = office::EditRequest {
            paths: vec![doc.path.clone()],
            operation,
            selection: false,
            prompt: if operation == 6 {
                format!(
                    "{prompt}\n(Mặc định viết tiếp vào cuối tài liệu: mode=append; chỉ dùng mode=replace khi người dùng yêu cầu viết lại toàn bộ. Dùng heading cấp 1/2/3 khi nội dung có nhiều phần.)"
                )
            } else {
                prompt.to_owned()
            },
            font: String::new(),
            size: 0.0,
        };
        let settings = self.prefs.office.clone();
        let ai = self.prefs.ai.clone();
        let cancel = self.office.cancel.clone();
        cancel.store(false, Ordering::Relaxed);
        let name = doc.name.clone();
        self.ai_status = Some(format!("AI đang làm việc trên {name}…"));
        self.ai_job = Some(system::Job::spawn(ctx, move || {
            match office::edit(&settings, &ai, &request, &cancel)? {
                office::ResultItem::Updated(results) => Ok(results
                    .into_iter()
                    .map(|(_, _, status)| format!("{name}: {status}"))
                    .collect::<Vec<_>>()
                    .join("\n")),
                _ => Ok(format!("{name}: đã xong.")),
            }
        }));
        true
    }

    fn open_office_file(&mut self, ctx: &egui::Context, file: office::File) {
        if !file.kind.enabled(&self.prefs.office) {
            self.office.status =
                format!("Bật {} trong Settings để mở tài liệu.", file.kind.label());
        } else {
            let settings = self.prefs.office.clone();
            self.office.cancel.store(false, Ordering::Relaxed);
            self.office.status = format!("Đang mở {}…", file.name);
            self.office.job = Some(system::Job::spawn(ctx, move || {
                office::call(&settings, &file.path, "open", json!({}))
                    .map(|_| office::ResultItem::Opened(file))
            }));
        }
    }
}

fn create_button(
    ui: &mut egui::Ui,
    glyph: theme::Glyph,
    name: &str,
    width: f32,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width.max(80.0), 36.0), sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, format!("Tạo {name} mới"))
    });
    let color = if enabled { theme::TEXT } else { theme::MUTED };
    let fill = if enabled && response.hovered() {
        theme::SURFACE
    } else {
        theme::SIDEBAR
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        10,
        fill,
        egui::Stroke::new(1.0, theme::BORDER),
        egui::StrokeKind::Inside,
    );
    theme::draw_icon(
        painter,
        egui::pos2(rect.left() + 20.0, rect.center().y),
        glyph,
        color,
    );
    painter.text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(13.0),
        color,
    );
    if response.has_focus() {
        painter.rect_stroke(
            rect.shrink(1.0),
            10,
            egui::Stroke::new(1.0, theme::TEXT),
            egui::StrokeKind::Inside,
        );
    }
    response.on_hover_text(format!("Tạo {name} mới trong LibreOffice"))
}
fn office_icon(
    ui: &mut egui::Ui,
    glyph: theme::Glyph,
    label: &str,
    enabled: bool,
    selected: bool,
) -> egui::Response {
    let response = ui
        .add_enabled_ui(enabled, |ui| theme::icon(ui, glyph, label, enabled))
        .inner;
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, selected, label)
    });
    if selected {
        let rect = response.rect;
        ui.painter().line_segment(
            [
                rect.left_bottom() + egui::vec2(8.0, -1.0),
                rect.right_bottom() + egui::vec2(-8.0, -1.0),
            ],
            egui::Stroke::new(1.5, theme::TEXT),
        );
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            6,
            egui::Stroke::new(1.0, theme::TEXT),
            egui::StrokeKind::Inside,
        );
    }
    response
}
