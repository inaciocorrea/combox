use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn default_true() -> bool {
    true
}

fn default_zoom() -> f64 {
    1.0
}

fn default_split_ratio() -> f64 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub id: String,
    pub name: String,
    pub short_label: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub url: String,
    pub allowed_hosts: Vec<String>,
    pub user_agent: Option<String>,
    /// Keep `None` so notifications stay active in the background.
    pub hibernate_after_minutes: Option<u64>,
    /// Fallback notification when unread count in `document.title` increases.
    #[serde(default)]
    pub notify_on_title_change: bool,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub hide_message_preview: bool,
    #[serde(default)]
    pub audio_muted: bool,
    #[serde(default = "default_true")]
    pub show_badge: bool,
    #[serde(default)]
    pub open_links_inside: bool,
    /// When false, shares the default WebView2 environment to save RAM.
    #[serde(default)]
    pub isolated_session: bool,
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    pub enabled: bool,
}

fn default_layout() -> String {
    "top".to_string()
}

fn default_language() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub dnd: bool,
    #[serde(default = "default_layout")]
    pub layout: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_split_ratio")]
    pub split_ratio: f64,
    #[serde(default)]
    pub calendar_ics_url: Option<String>,
    #[serde(default)]
    pub calendar_auto_dnd: bool,
    #[serde(default = "default_true")]
    pub spellcheck_enabled: bool,
    #[serde(default)]
    pub spellcheck_language: Option<String>,
    #[serde(default)]
    pub vip_rules: Vec<String>,
    #[serde(default)]
    pub dnd_schedule: crate::dnd_schedule::DndSchedule,
    pub services: Vec<ServiceConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dnd: false,
            layout: default_layout(),
            language: default_language(),
            split_ratio: default_split_ratio(),
            calendar_ics_url: None,
            calendar_auto_dnd: false,
            spellcheck_enabled: true,
            spellcheck_language: None,
            vip_rules: Vec::new(),
            dnd_schedule: crate::dnd_schedule::DndSchedule::default(),
            services: Vec::new(),
        }
    }
}

pub fn app_config_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("combox")
}

pub fn service_data_dir(service_id: &str) -> PathBuf {
    app_config_dir().join("sessions").join(service_id)
}

pub fn load_or_create_config() -> AppConfig {
    let dir = app_config_dir();
    let path = dir.join("config.json");

    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
            return cfg;
        }
    }

    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let dir = app_config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(dir.join("config.json"), json).map_err(|e| e.to_string())
}

pub fn unique_service_id(name: &str, existing: &[ServiceConfig]) -> String {
    let mut base = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            base.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !base.is_empty() {
            base.push('-');
            last_dash = true;
        }
    }
    let base = base.trim_matches('-');
    let base = if base.is_empty() { "app" } else { base };

    if !existing.iter().any(|s| s.id == base) {
        return base.to_string();
    }

    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if !existing.iter().any(|s| s.id == candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_service(id: &str) -> ServiceConfig {
        ServiceConfig {
            id: id.to_string(),
            name: id.to_string(),
            short_label: "TS".to_string(),
            icon: None,
            url: "https://example.com".to_string(),
            allowed_hosts: vec!["example.com".to_string()],
            user_agent: None,
            hibernate_after_minutes: None,
            notify_on_title_change: false,
            muted: false,
            hide_message_preview: false,
            audio_muted: false,
            show_badge: true,
            open_links_inside: false,
            isolated_session: false,
            zoom: 1.0,
            enabled: true,
        }
    }

    #[test]
    fn unique_service_id_slugifies_and_deduplicates() {
        assert_eq!(unique_service_id("Work WhatsApp!", &[]), "work-whatsapp");
        assert_eq!(unique_service_id("   ", &[]), "app");

        let existing = vec![dummy_service("whatsapp"), dummy_service("whatsapp-2")];
        assert_eq!(unique_service_id("WhatsApp", &existing), "whatsapp-3");
    }

    #[test]
    fn default_config_uses_expected_defaults() {
        let cfg = AppConfig::default();
        assert!(!cfg.dnd);
        assert_eq!(cfg.layout, "top");
        assert_eq!(cfg.language, "en");
        assert_eq!(cfg.split_ratio, 0.5);
        assert!(cfg.spellcheck_enabled);
        assert!(cfg.vip_rules.is_empty());
        assert!(!cfg.dnd_schedule.enabled);
        assert!(cfg.services.is_empty());
    }
}
