use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub id: String,
    pub name: String,
    pub short_label: String,
    pub url: String,
    pub allowed_hosts: Vec<String>,
    pub user_agent: Option<String>,
    /// Keep `None` so notifications stay active in the background.
    pub hibernate_after_minutes: Option<u64>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub services: Vec<ServiceConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            services: vec![
                ServiceConfig {
                    id: "whatsapp".into(),
                    name: "WhatsApp".into(),
                    short_label: "WA".into(),
                    url: "https://web.whatsapp.com".into(),
                    allowed_hosts: vec!["web.whatsapp.com".into(), "whatsapp.com".into()],
                    // WhatsApp Web validates User-Agent strings on WebKitGTK.
                    user_agent: Some(
                        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
                            .into(),
                    ),
                    hibernate_after_minutes: None,
                    enabled: true,
                },
                ServiceConfig {
                    id: "telegram".into(),
                    name: "Telegram".into(),
                    short_label: "TG".into(),
                    url: "https://web.telegram.org/k/".into(),
                    allowed_hosts: vec!["web.telegram.org".into(), "telegram.org".into()],
                    user_agent: None,
                    hibernate_after_minutes: None,
                    enabled: true,
                },
            ],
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
    let _ = fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(&cfg) {
        let _ = fs::write(&path, json);
    }
    cfg
}
