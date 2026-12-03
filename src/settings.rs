//! Compact controls scoped to the settings window.
use crate::{PentaKuru, ai, theme};

use eframe::egui::{self, FontId, Vec2};

/// Settings the chat may change: never secrets, hotkeys or install bookkeeping.
pub(crate) fn chat_setting_allowed(key: &str) -> bool {
    let lower = key.to_lowercase();
    !lower.is_empty()
        && !["key", "token", "secret", "password"]
            .iter()
            .any(|word| lower.contains(word))
        && !lower.starts_with("bindings")
        && !lower.starts_with("applied_installation")
        && lower != "ai.models"
}

/// Drop secrets and bulky lists from the settings JSON shown to the AI.
fn redact_for_ai(value: &mut serde_json::Value, path: &str) {
    if let serde_json::Value::Object(map) = value {
        map.retain(|name, _| {
            let child = if path.is_empty() {
                name.clone()
            } else {
                format!("{path}.{name}")
            };
            chat_setting_allowed(&child)
        });
        for (name, child) in map.iter_mut() {
            let child_path = if path.is_empty() {
                name.clone()
            } else {
                format!("{path}.{name}")
            };
            redact_for_ai(child, &child_path);
        }
    }
}

impl PentaKuru {
    /// Current settings (secrets removed) so the AI knows the exact keys.
    pub(crate) fn settings_for_ai(&self) -> String {
        let mut value = serde_json::to_value(&self.prefs).unwrap_or_default();
        redact_for_ai(&mut value, "");
        value.to_string()
    }

    /// `update_setting` chat action: same-typed value at a dotted path.
    pub(crate) fn apply_setting_from_chat(
        &mut self,
        key: &str,
        value: &serde_json::Value,
    ) -> Result<String, String> {
        let key = key.trim();
        if !chat_setting_allowed(key) {
            return Err(format!(
                "Cài đặt «{key}» không đổi qua chat được; mở Cài đặt (Alt + Q)."
            ));
        }
        let mut json = serde_json::to_value(&self.prefs).map_err(|e| e.to_string())?;
        let slot = json
            .pointer_mut(&format!("/{}", key.replace('.', "/")))
            .ok_or_else(|| format!("Không có cài đặt «{key}»."))?;
        let same_type = std::mem::discriminant(slot) == std::mem::discriminant(value);
        if !same_type {
            return Err(format!("Giá trị cho «{key}» sai kiểu ({slot} → {value})."));
        }
        *slot = value.clone();
        let prefs = serde_json::from_value(json)
            .map_err(|e| format!("Giá trị cho «{key}» không hợp lệ: {e}"))?;
        let autostart_before = self.prefs.utilities.enable_autostart;
        self.prefs = prefs;
        if self.prefs.utilities.enable_autostart != autostart_before {
            let _ = crate::system::set_autostart(self.prefs.utilities.enable_autostart);
        }
        Ok(format!("Đã đổi cài đặt {key} = {value}."))
    }

    pub(crate) fn compact_settings_style(ui: &mut egui::Ui) {
        let style = ui.style_mut();
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(9.0, 4.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.combo_width = 220.0;
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(18.0));
    }

    pub(crate) fn ai_connection_settings_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let before = (
            self.prefs.ai.provider,
            self.prefs.ai.api_key.clone(),
            self.prefs.ai.base_url.clone(),
            self.prefs.ai.model.clone(),
        );
        egui::CollapsingHeader::new("Kết nối AI")
            .default_open(true)
            .show(ui, |ui| {
                theme::caption(ui, "Dùng chung cho Chat, sửa chính tả và trợ lý AI.");
                ui.label("Nhà cung cấp");
                egui::ComboBox::from_id_salt("provider_select")
                    .width(ui.available_width())
                    .selected_text(self.prefs.ai.provider.label())
                    .show_ui(ui, |ui| {
                        for provider in ai::Provider::ALL {
                            ui.selectable_value(&mut self.prefs.ai.provider, provider, provider.label());
                        }
                    });
                if before.0 != self.prefs.ai.provider {
                    self.prefs.ai.base_url.clear();
                    self.prefs.ai.models.clear();
                    self.prefs.ai.model.clear();
                    self.ai_models_job = None;
                    self.ai_status = None;
                }

                if matches!(self.prefs.ai.provider, ai::Provider::Custom | ai::Provider::Ollama) {
                    ui.label("Base URL");
                    let hint = self.prefs.ai.provider.default_base();
                    if ui.add(
                        egui::TextEdit::singleline(&mut self.prefs.ai.base_url)
                            .desired_width(f32::INFINITY)
                            .hint_text(hint),
                    ).changed() {
                        self.prefs.ai.models.clear();
                        self.ai_models_job = None;
                        self.ai_status = None;
                    }
                    theme::caption(ui, "Dán URL gốc của proxy, gồm /v1 nếu có.");
                } else if !self.prefs.ai.base_url.is_empty() {
                    // Keep existing endpoint overrides visible and editable.
                    ui.label("Base URL (tùy chỉnh)");
                    ui.add(egui::TextEdit::singleline(&mut self.prefs.ai.base_url)
                        .desired_width(f32::INFINITY));
                }

                if self.prefs.ai.uses_builtin() {
                    theme::caption(
                        ui,
                        "Đang dùng AI mặc định của PentaKuru. Nhập API key riêng bên dưới để thay thế.",
                    );
                }
                ui.label("API key");
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 54.0).max(80.0);
                    ui.add_sized([width, 28.0],
                        egui::TextEdit::singleline(&mut self.prefs.ai.api_key)
                            .password(!self.show_api_key)
                            .hint_text("Dán khóa của nhà cung cấp hoặc proxy"));
                    if ui.button(if self.show_api_key { "Ẩn" } else { "Hiện" }).clicked() {
                        self.show_api_key = !self.show_api_key;
                    }
                });
                if self.prefs.ai.api_key.trim() != self.last_scanned_key.trim() {
                    self.last_scanned_key = self.prefs.ai.api_key.trim().to_owned();
                    self.prefs.ai.models.clear();
                    self.ai_models_job = None;
                    self.ai_status = None;
                    // Explicit providers must keep their endpoint even for sk-* proxy keys.
                    if self.prefs.ai.provider == ai::Provider::Auto {
                        self.trigger_fetch_models(ui.ctx());
                    }
                }

                ui.label("Mã mô hình (Model ID)");
                ui.add(egui::TextEdit::singleline(&mut self.prefs.ai.model)
                    .desired_width(f32::INFINITY)
                    .hint_text("Nhập mã mô hình do nhà cung cấp cung cấp"));
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(self.ai_models_job.is_none() && self.prefs.ai.can_list(),
                        egui::Button::new("Tải danh sách mô hình")).clicked() {
                        self.trigger_fetch_models(ui.ctx());
                    }
                    if self.ai_models_job.is_some() {
                        ui.spinner();
                        ui.weak("Đang tải…");
                    }
                });
                if !self.prefs.ai.models.is_empty() {
                    egui::ComboBox::from_id_salt("model_select")
                        .width(ui.available_width())
                        .selected_text("Chọn từ danh sách đã tải")
                        .show_ui(ui, |ui| {
                            for model in &self.prefs.ai.models {
                                ui.selectable_value(&mut self.prefs.ai.model, model.clone(), model);
                            }
                        });
                }
                theme::caption(ui, "Có thể nhập Model ID trực tiếp nếu proxy không hỗ trợ danh sách. Tên hiển thị có thể khác Model ID.");
                if let Some(status) = &self.ai_status {
                    theme::caption(ui, status);
                }
            });
        before
            != (
                self.prefs.ai.provider,
                self.prefs.ai.api_key.clone(),
                self.prefs.ai.base_url.clone(),
                self.prefs.ai.model.clone(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::chat_setting_allowed;

    #[test]
    fn chat_cannot_touch_secrets_or_hotkeys() {
        assert!(chat_setting_allowed("integrations.crossfade"));
        assert!(chat_setting_allowed("edge_tts.voice"));
        assert!(!chat_setting_allowed("ai.api_key"));
        assert!(!chat_setting_allowed("integrations.music_mcp_key"));
        assert!(!chat_setting_allowed("watch_control_key"));
        assert!(!chat_setting_allowed("bindings.spell"));
    }
}
