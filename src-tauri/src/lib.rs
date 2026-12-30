mod calendar;
mod config;
mod links;
#[cfg(target_os = "windows")]
mod notif_icon;

use config::{
    load_or_create_config, save_config, service_data_dir, unique_service_id, unique_workspace_id,
    AppConfig, ServiceConfig, WorkspaceConfig,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::{NewWindowResponse, WebviewBuilder},
    window::WindowBuilder,
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewUrl, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartExt};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const SIDEBAR_WIDTH: f64 = 64.0;
const TOP_BAR_HEIGHT: f64 = 42.0;
const MAIN_WINDOW_LABEL: &str = "main";
const SIDEBAR_LABEL: &str = "sidebar";
const TRAY_ID: &str = "main-tray";
const MAX_NOTIFICATION_HISTORY: usize = 50;

#[cfg(target_os = "windows")]
const WEBVIEW2_NOTIF_BRIDGE_JS: &str = r#"
(() => {
  if (window.__comboxWebMsgNotif) return;
  window.__comboxWebMsgNotif = true;

  function postNotif(title, options) {
    try {
      if (!window.chrome || !window.chrome.webview || !window.chrome.webview.postMessage) return;
      const body = (options && options.body) ? String(options.body) : "";
      const icon = (options && options.icon) ? String(options.icon) : "";
      const send = (resolvedIcon) => {
        window.chrome.webview.postMessage(JSON.stringify({
          type: "combox-notification",
          title: String(title || ""),
          body,
          icon: resolvedIcon || "",
        }));
      };
      if (icon && icon.startsWith("blob:")) {
        fetch(icon)
          .then((r) => r.blob())
          .then((blob) => {
            const reader = new FileReader();
            reader.onloadend = () => send(typeof reader.result === "string" ? reader.result : "");
            reader.onerror = () => send("");
            reader.readAsDataURL(blob);
          })
          .catch(() => send(""));
      } else {
        send(icon);
      }
    } catch (_) {}
  }

  if (typeof window.Notification === "function") {
    const NativeNotification = window.Notification;
    function ComboxNotification(title, options) {
      postNotif(title, options);
      try {
        return new NativeNotification(title, options);
      } catch (_) {
        return { close() {}, onclick: null, onerror: null, onshow: null, onclose: null };
      }
    }
    Object.defineProperty(ComboxNotification, "permission", {
      get: () => NativeNotification.permission,
    });
    ComboxNotification.requestPermission = NativeNotification.requestPermission.bind(NativeNotification);
    ComboxNotification.prototype = NativeNotification.prototype;
    window.Notification = ComboxNotification;
  }

  if (typeof ServiceWorkerRegistration === "function" && ServiceWorkerRegistration.prototype.showNotification) {
    const origShow = ServiceWorkerRegistration.prototype.showNotification;
    ServiceWorkerRegistration.prototype.showNotification = function (title, options) {
      postNotif(title, options);
      return origShow.call(this, title, options);
    };
  }

  // Forward external <a target="_blank"> clicks (e.g. rel="noopener noreferrer" in WhatsApp Web)
  // directly to the Combox host, since WebView2 may drop them before on_new_window fires.
  document.addEventListener("click", (event) => {
    if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    const target = event.target;
    const anchor = target && typeof target.closest === "function" ? target.closest("a[href]") : null;
    if (!anchor) return;
    if (anchor.target !== "_blank") return;
    let url;
    try {
      url = new URL(anchor.href, window.location.href);
    } catch (_) {
      return;
    }
    if (url.protocol !== "http:" && url.protocol !== "https:") return;
    if (url.origin === window.location.origin) return;
    if (!window.chrome || !window.chrome.webview || !window.chrome.webview.postMessage) return;
    event.preventDefault();
    event.stopPropagation();
    window.chrome.webview.postMessage(JSON.stringify({
      type: "combox-open-url",
      url: url.href,
    }));
  }, true);

  window.addEventListener("keydown", function (event) {
    if (!(event.ctrlKey || event.metaKey)) return;
    if (!window.chrome || !window.chrome.webview || !window.chrome.webview.postMessage) return;

    let delta = 0;
    if (event.key === "Tab") {
      delta = event.shiftKey ? -1 : 1;
    } else if (event.altKey && (event.key === "ArrowDown" || event.key === "ArrowRight")) {
      delta = 1;
    } else if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowLeft")) {
      delta = -1;
    }
    if (delta === 0) return;

    event.preventDefault();
    event.stopPropagation();
    window.chrome.webview.postMessage(JSON.stringify({
      type: "combox-cycle-workspace",
      delta,
    }));
  }, true);
})();
"#;

#[derive(Clone, serde::Serialize)]
struct NotificationRecord {
    service_id: String,
    service_name: String,
    title: String,
    body: String,
    timestamp: u64,
}

struct AppState {
    config: Mutex<AppConfig>,
    active_service: Mutex<Option<String>>,
    secondary_service: Mutex<Option<String>>,
    panel_expanded: Mutex<bool>,
    unread_counts: Mutex<HashMap<String, u32>>,
    hibernated: Mutex<HashSet<String>>,
    last_active: Mutex<HashMap<String, Instant>>,
    dnd_set_by_calendar: Mutex<bool>,
    dnd_until: Mutex<Option<Instant>>,
    notification_history: Mutex<VecDeque<NotificationRecord>>,
    notification_targets: Mutex<HashMap<i32, String>>,
    #[cfg(not(target_os = "windows"))]
    next_notification_id: Mutex<i32>,
}

#[derive(Clone, serde::Serialize)]
struct MemoryStats {
    total_mb: f64,
    rust_mb: f64,
    process_count: usize,
}

#[derive(Clone, serde::Serialize)]
struct SplitStatePayload {
    secondary_id: Option<String>,
}

#[derive(Clone, serde::Serialize)]
struct UnreadPayload {
    service_id: String,
    count: u32,
}

#[derive(Clone, serde::Serialize)]
struct HibernatedPayload {
    service_id: String,
    hibernated: bool,
}

#[derive(Clone, serde::Serialize)]
struct RemovedPayload {
    service_id: String,
    next_id: Option<String>,
}

#[derive(serde::Deserialize)]
struct NewServiceInput {
    name: String,
    short_label: Option<String>,
    icon: Option<String>,
    url: String,
    allowed_hosts: Option<Vec<String>>,
    user_agent: Option<String>,
    hibernate_after_minutes: Option<u64>,
    notify_on_title_change: Option<bool>,
    muted: Option<bool>,
    hide_message_preview: Option<bool>,
    audio_muted: Option<bool>,
    show_badge: Option<bool>,
    open_links_inside: Option<bool>,
    isolated_session: Option<bool>,
    workspace: Option<String>,
}

#[derive(serde::Deserialize)]
struct UpdateServiceInput {
    id: String,
    name: String,
    short_label: Option<String>,
    icon: Option<String>,
    url: String,
    allowed_hosts: Option<Vec<String>>,
    user_agent: Option<String>,
    hibernate_after_minutes: Option<u64>,
    notify_on_title_change: Option<bool>,
    muted: Option<bool>,
    hide_message_preview: Option<bool>,
    audio_muted: Option<bool>,
    show_badge: Option<bool>,
    open_links_inside: Option<bool>,
    isolated_session: Option<bool>,
    workspace: Option<String>,
}

fn service_label(service_id: &str) -> String {
    format!("svc-{service_id}")
}

fn is_allowed_url(url: &tauri::Url, allowed_hosts: &[String]) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    allowed_hosts
        .iter()
        .any(|allowed| host == allowed || host.ends_with(&format!(".{allowed}")))
}

fn default_short_label(name: &str) -> String {
    let chars: String = name
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if chars.is_empty() {
        "AP".to_string()
    } else {
        chars
    }
}

fn normalize_url_and_hosts(
    raw_url: &str,
    input_hosts: Option<Vec<String>>,
) -> Result<(String, Vec<String>), String> {
    let trimmed = raw_url.trim();
    let normalized_url = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed: tauri::Url = normalized_url
        .parse()
        .map_err(|_| "URL inválida. Use algo como https://app.exemplo.com".to_string())?;

    let host = parsed
        .host_str()
        .ok_or_else(|| "URL precisa conter um domínio válido.".to_string())?
        .to_string();

    let mut allowed_hosts = input_hosts
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect::<Vec<_>>();
    if allowed_hosts.is_empty() {
        allowed_hosts.push(host.clone());
        if let Some(root) = host.strip_prefix("www.") {
            allowed_hosts.push(root.to_string());
        }
    }

    Ok((parsed.to_string(), allowed_hosts))
}

/// Extracts unread count from titles like "(3) WhatsApp", "(12) Telegram", or "[4] Chat".
fn parse_unread_count(title: &str) -> u32 {
    for (open, close) in [('(', ')'), ('[', ']')] {
        if let Some(start) = title.find(open) {
            if let Some(end_offset) = title[start + 1..].find(close) {
                let inside = title[start + 1..start + 1 + end_offset].trim();
                let digits = inside.trim_end_matches('+');
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(n) = digits.parse::<u32>() {
                        return n;
                    }
                }
            }
        }
    }
    0
}

#[cfg(target_os = "windows")]
fn should_hide_message_preview(app: &AppHandle, service_id: &str) -> bool {
    app.state::<AppState>()
        .config
        .lock()
        .ok()
        .and_then(|cfg| {
            cfg.services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| s.hide_message_preview)
        })
        .unwrap_or(false)
}

fn matches_vip_rule(app: &AppHandle, title: &str, body: &str) -> bool {
    let rules = app
        .state::<AppState>()
        .config
        .lock()
        .map(|cfg| cfg.vip_rules.clone())
        .unwrap_or_default();
    if rules.is_empty() {
        return false;
    }
    let title_lower = title.to_lowercase();
    let body_lower = body.to_lowercase();
    rules.iter().any(|rule| {
        let needle = rule.trim().to_lowercase();
        !needle.is_empty() && (title_lower.contains(&needle) || body_lower.contains(&needle))
    })
}

fn is_notifications_suppressed(app: &AppHandle, service_id: &str) -> bool {
    let state = app.state::<AppState>();
    let Ok(cfg) = state.config.lock() else {
        return false;
    };
    if cfg.dnd {
        return true;
    }
    cfg.services
        .iter()
        .find(|s| s.id == service_id)
        .map(|s| s.muted)
        .unwrap_or(false)
}

fn total_unread(app: &AppHandle) -> u32 {
    let state = app.state::<AppState>();
    let hidden_ids: HashSet<String> = state
        .config
        .lock()
        .map(|cfg| {
            cfg.services
                .iter()
                .filter(|s| !s.show_badge)
                .map(|s| s.id.clone())
                .collect()
        })
        .unwrap_or_default();

    state
        .unread_counts
        .lock()
        .map(|counts| {
            counts
                .iter()
                .filter(|(id, _)| !hidden_ids.contains(*id))
                .map(|(_, c)| *c)
                .sum()
        })
        .unwrap_or(0)
}

/// Generates a crisp circular red badge overlay (16x16 RGBA) for the Windows taskbar icon.
#[cfg(target_os = "windows")]
fn build_badge_overlay() -> tauri::image::Image<'static> {
    let size: usize = 16;
    let mut rgba = vec![0u8; size * size * 4];
    let center = (size as f32 - 1.0) / 2.0;
    let radius = 6.5f32;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius + 0.8 {
                let alpha = if dist <= radius - 0.3 {
                    255u8
                } else {
                    (((radius + 0.8 - dist) / 1.1).clamp(0.0, 1.0) * 255.0) as u8
                };
                let idx = (y * size + x) * 4;
                rgba[idx] = 229; // #e5484d
                rgba[idx + 1] = 72;
                rgba[idx + 2] = 77;
                rgba[idx + 3] = alpha;
            }
        }
    }

    tauri::image::Image::new_owned(rgba, size as u32, size as u32)
}

fn update_taskbar_and_tray(app: &AppHandle, total: u32) {
    let dnd = app
        .state::<AppState>()
        .config
        .lock()
        .map(|cfg| cfg.dnd)
        .unwrap_or(false);

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let mut tooltip = if total > 0 {
            format!(
                "Combox ({total} não lida{})",
                if total == 1 { "" } else { "s" }
            )
        } else {
            "Combox".to_string()
        };
        if dnd {
            tooltip.push_str(" — Não perturbe");
        }
        let _ = tray.set_tooltip(Some(tooltip));
    }

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = window.set_badge_count(if total > 0 {
            Some(total as i64)
        } else {
            None
        });

        #[cfg(target_os = "windows")]
        {
            if total > 0 {
                let _ = window.set_overlay_icon(Some(build_badge_overlay()));
            } else {
                let _ = window.set_overlay_icon(None);
            }
        }
    }
}

fn is_pt_language(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .config
        .lock()
        .map(|cfg| cfg.language.to_ascii_lowercase().starts_with("pt"))
        .unwrap_or(false)
}

fn apply_all_audio_mutes(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let (dnd, services) = app
            .state::<AppState>()
            .config
            .lock()
            .map(|cfg| (cfg.dnd, cfg.services.clone()))
            .unwrap_or_else(|_| (false, Vec::new()));

        if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
            for svc in services.iter().filter(|s| s.enabled) {
                if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
                    apply_webview_audio_mute(&wv, dnd || svc.audio_muted);
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
    }
}

fn build_tray_menu(app: &AppHandle, dnd: bool) -> tauri::Result<Menu<tauri::Wry>> {
    let pt = is_pt_language(app);
    let show_item = MenuItem::with_id(
        app,
        "show",
        if pt { "Abrir Combox" } else { "Open Combox" },
        true,
        None::<&str>,
    )?;
    let dnd_label = match (pt, dnd) {
        (true, true) => "Desativar Não perturbe",
        (true, false) => "Não perturbe",
        (false, true) => "Disable Do Not Disturb",
        (false, false) => "Do Not Disturb",
    };
    let dnd_item = MenuItem::with_id(app, "toggle-dnd", dnd_label, true, None::<&str>)?;
    let snooze_30_item = MenuItem::with_id(
        app,
        "dnd-30",
        if pt { "Pausar 30 min" } else { "Snooze 30 min" },
        true,
        None::<&str>,
    )?;
    let snooze_60_item = MenuItem::with_id(
        app,
        "dnd-60",
        if pt { "Pausar 1 hora" } else { "Snooze 1 hour" },
        true,
        None::<&str>,
    )?;
    let snooze_120_item = MenuItem::with_id(
        app,
        "dnd-120",
        if pt { "Pausar 2 horas" } else { "Snooze 2 hours" },
        true,
        None::<&str>,
    )?;
    let test_notif_item = MenuItem::with_id(
        app,
        "test-notification",
        if pt {
            "Testar notificação"
        } else {
            "Test notification"
        },
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(
        app,
        "quit",
        if pt { "Sair" } else { "Quit" },
        true,
        None::<&str>,
    )?;
    Menu::with_items(
        app,
        &[
            &show_item,
            &dnd_item,
            &snooze_30_item,
            &snooze_60_item,
            &snooze_120_item,
            &test_notif_item,
            &quit_item,
        ],
    )
}

fn refresh_tray_menu(app: &AppHandle, dnd: bool) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_tray_menu(app, dnd) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn emit_services_updated(app: &AppHandle) {
    let services = app
        .state::<AppState>()
        .config
        .lock()
        .map(|cfg| {
            cfg.services
                .iter()
                .filter(|s| s.enabled)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let _ = app.emit_to(SIDEBAR_LABEL, "services-updated", services);
}

fn set_dnd_state(app: &AppHandle, enabled: bool) -> Result<bool, String> {
    {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.dnd = enabled;
        save_config(&cfg)?;
        if !enabled {
            if let Ok(mut until) = state.dnd_until.lock() {
                *until = None;
            }
        }
    }

    refresh_tray_menu(app, enabled);
    apply_all_audio_mutes(app);
    update_taskbar_and_tray(app, total_unread(app));
    let _ = app.emit_to(SIDEBAR_LABEL, "dnd-changed", enabled);
    Ok(enabled)
}

fn snooze_dnd(app: &AppHandle, minutes: u64) -> Result<bool, String> {
    {
        let state = app.state::<AppState>();
        if let Ok(mut by_cal) = state.dnd_set_by_calendar.lock() {
            *by_cal = false;
        }
        if let Ok(mut until) = state.dnd_until.lock() {
            *until = Some(Instant::now() + Duration::from_secs(minutes.saturating_mul(60)));
        };
    }
    set_dnd_state(app, true)
}

fn spawn_dnd_snooze_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        let expired = {
            let state = app.state::<AppState>();
            let Ok(mut until) = state.dnd_until.lock() else {
                continue;
            };
            match *until {
                Some(deadline) if Instant::now() >= deadline => {
                    *until = None;
                    true
                }
                _ => false,
            }
        };
        if expired {
            let _ = set_dnd_state(&app, false);
        }
    });
}

fn toggle_service_mute(app: &AppHandle, service_id: &str) -> Result<bool, String> {
    let muted = {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let svc = cfg
            .services
            .iter_mut()
            .find(|s| s.id == service_id)
            .ok_or_else(|| format!("Serviço '{service_id}' não encontrado"))?;
        svc.muted = !svc.muted;
        let new_state = svc.muted;
        save_config(&cfg)?;
        new_state
    };
    emit_services_updated(app);
    Ok(muted)
}

fn toggle_service_audio_mute(app: &AppHandle, service_id: &str) -> Result<bool, String> {
    let audio_muted = {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let svc = cfg
            .services
            .iter_mut()
            .find(|s| s.id == service_id)
            .ok_or_else(|| format!("Service '{service_id}' not found"))?;
        svc.audio_muted = !svc.audio_muted;
        let new_state = svc.audio_muted;
        save_config(&cfg)?;
        new_state
    };

    #[cfg(target_os = "windows")]
    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        if let Some(wv) = window.get_webview(&service_label(service_id)) {
            apply_webview_audio_mute(&wv, audio_muted);
        }
    }

    emit_services_updated(app);
    Ok(audio_muted)
}

fn open_deep_link(app: &AppHandle, raw_url: &str, only_if_other_than: Option<&str>) -> bool {
    let Some((kind, target_url)) = links::resolve_deep_link(raw_url) else {
        return false;
    };

    let target_service_id = {
        let state = app.state::<AppState>();
        let Ok(cfg) = state.config.lock() else {
            return false;
        };
        links::find_service_for_kind(&cfg.services, kind).map(|s| s.id.clone())
    };

    let Some(target_service_id) = target_service_id else {
        return false;
    };

    if only_if_other_than == Some(target_service_id.as_str()) {
        return false;
    }

    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        show_main_window(&app_clone);
        if perform_switch(&app_clone, &target_service_id).is_ok() {
            let _ = app_clone.emit_to(SIDEBAR_LABEL, "service-activated", target_service_id.clone());
            if let Ok(js_url) = serde_json::to_string(&target_url) {
                if let Some(window) = app_clone.get_window(MAIN_WINDOW_LABEL) {
                    if let Some(wv) = window.get_webview(&service_label(&target_service_id)) {
                        let _ = wv.eval(&format!("window.location.href = {js_url};"));
                    }
                }
            }
        }
    });

    true
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn normalize_language(raw: &str) -> String {
    let trimmed = raw.trim();
    let valid = !trimmed.is_empty()
        && trimmed.len() <= 16
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if valid {
        trimmed.to_string()
    } else {
        "en".to_string()
    }
}

fn clamp_zoom(z: f64) -> f64 {
    if !z.is_finite() {
        return 1.0;
    }
    (z.clamp(0.5, 2.0) * 100.0).round() / 100.0
}

fn clamp_split_ratio(r: f64) -> f64 {
    if !r.is_finite() {
        return 0.5;
    }
    (r.clamp(0.25, 0.75) * 100.0).round() / 100.0
}

fn normalize_layout(raw: &str) -> String {
    if raw.eq_ignore_ascii_case("side") {
        "side".to_string()
    } else {
        "top".to_string()
    }
}

fn current_layout(app: &AppHandle) -> String {
    app.state::<AppState>()
        .config
        .lock()
        .map(|cfg| normalize_layout(&cfg.layout))
        .unwrap_or_else(|_| "top".to_string())
}

fn content_bounds(window: &tauri::Window, layout: &str) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or_default().to_logical::<f64>(scale);
    if layout == "side" {
        let width = (inner.width - SIDEBAR_WIDTH).max(1.0);
        let height = inner.height.max(1.0);
        (
            LogicalPosition::new(SIDEBAR_WIDTH, 0.0),
            LogicalSize::new(width, height),
        )
    } else {
        let width = inner.width.max(1.0);
        let height = (inner.height - TOP_BAR_HEIGHT).max(1.0);
        (
            LogicalPosition::new(0.0, TOP_BAR_HEIGHT),
            LogicalSize::new(width, height),
        )
    }
}

fn emit_split_state(app: &AppHandle) {
    let secondary_id = app
        .state::<AppState>()
        .secondary_service
        .lock()
        .ok()
        .and_then(|g| g.clone());
    let _ = app.emit_to(SIDEBAR_LABEL, "split-changed", SplitStatePayload { secondary_id });
}

fn sync_layout(app: &AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let state = app.state::<AppState>();
    let expanded = state.panel_expanded.lock().map(|g| *g).unwrap_or(false);
    let active_id = state.active_service.lock().ok().and_then(|g| g.clone());
    let secondary_id = state.secondary_service.lock().ok().and_then(|g| g.clone());
    let (layout, split_ratio, services) = state
        .config
        .lock()
        .map(|g| {
            (
                normalize_layout(&g.layout),
                clamp_split_ratio(g.split_ratio),
                g.services.clone(),
            )
        })
        .unwrap_or_else(|_| ("top".to_string(), 0.5, Vec::new()));

    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or_default().to_logical::<f64>(scale);

    if let Some(sidebar) = window.get_webview(SIDEBAR_LABEL) {
        let _ = sidebar.set_position(LogicalPosition::new(0.0, 0.0));
        if expanded {
            let _ = sidebar.set_size(LogicalSize::new(inner.width.max(1.0), inner.height.max(1.0)));
        } else if layout == "side" {
            let _ = sidebar.set_size(LogicalSize::new(SIDEBAR_WIDTH, inner.height.max(1.0)));
        } else {
            let _ = sidebar.set_size(LogicalSize::new(inner.width.max(1.0), TOP_BAR_HEIGHT));
        }
    }

    let (pos, size) = content_bounds(&window, &layout);
    let split_active = secondary_id
        .as_deref()
        .is_some_and(|sec| active_id.as_deref() != Some(sec));

    if split_active {
        let left_w = ((size.width - 2.0) * split_ratio).max(1.0);
        let left_pos = pos;
        let left_size = LogicalSize::new(left_w, size.height);
        let right_pos = LogicalPosition::new(pos.x + left_w + 2.0, pos.y);
        let right_size = LogicalSize::new((size.width - left_w - 2.0).max(1.0), size.height);

        for svc in services.iter().filter(|s| s.enabled) {
            if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
                if active_id.as_deref() == Some(svc.id.as_str()) {
                    let _ = wv.set_position(left_pos);
                    let _ = wv.set_size(left_size);
                } else if secondary_id.as_deref() == Some(svc.id.as_str()) {
                    let _ = wv.set_position(right_pos);
                    let _ = wv.set_size(right_size);
                } else {
                    let _ = wv.set_position(pos);
                    let _ = wv.set_size(size);
                }
            }
        }
    } else {
        for svc in services.iter().filter(|s| s.enabled) {
            if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
                let _ = wv.set_position(pos);
                let _ = wv.set_size(size);
            }
        }
    }
}

fn apply_visibility(app: &AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let state = app.state::<AppState>();
    let expanded = state.panel_expanded.lock().map(|g| *g).unwrap_or(false);
    let active_id = state.active_service.lock().ok().and_then(|g| g.clone());
    let secondary_id = state.secondary_service.lock().ok().and_then(|g| g.clone());
    let services = state
        .config
        .lock()
        .map(|g| g.services.clone())
        .unwrap_or_default();

    sync_layout(app);

    for svc in services.iter().filter(|s| s.enabled) {
        if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
            let is_primary = active_id.as_deref() == Some(svc.id.as_str());
            let is_secondary = secondary_id.as_deref() == Some(svc.id.as_str());
            if !expanded && (is_primary || is_secondary) {
                let _ = wv.show();
                if is_primary {
                    let _ = wv.set_focus();
                }
            } else {
                let _ = wv.hide();
            }
        }
    }
}

fn record_notification(app: &AppHandle, service_id: &str, title: &str, body: &str) {
    let service_name = app
        .state::<AppState>()
        .config
        .lock()
        .ok()
        .and_then(|cfg| {
            cfg.services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| s.name.clone())
        })
        .unwrap_or_else(|| service_id.to_string());

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let snapshot = {
        let state = app.state::<AppState>();
        let Ok(mut history) = state.notification_history.lock() else {
            return;
        };
        history.push_front(NotificationRecord {
            service_id: service_id.to_string(),
            service_name,
            title: title.to_string(),
            body: body.to_string(),
            timestamp,
        });
        while history.len() > MAX_NOTIFICATION_HISTORY {
            history.pop_back();
        }
        history.iter().cloned().collect::<Vec<_>>()
    };

    let _ = app.emit_to(SIDEBAR_LABEL, "notification-history-updated", snapshot);
}

fn send_service_notification(
    app: &AppHandle,
    service_id: &str,
    title: String,
    body: String,
    icon_path: Option<String>,
) -> Result<(), String> {
    record_notification(app, service_id, &title, &body);
    #[cfg(target_os = "windows")]
    {
        use std::path::Path;
        use tauri_winrt_notification::{IconCrop, Toast};

        let app_id = {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.display().to_string()))
                .unwrap_or_default();
            if exe_dir.ends_with(r"target\debug") || exe_dir.ends_with(r"target\release") {
                Toast::POWERSHELL_APP_ID.to_string()
            } else {
                app.config().identifier.clone()
            }
        };

        let app_click = app.clone();
        let svc_id_click = service_id.to_string();
        let mut toast = Toast::new(&app_id)
            .title(&title)
            .text1(&body)
            .on_activated(move |_| {
                let app_clone = app_click.clone();
                let svc_id = svc_id_click.clone();
                tauri::async_runtime::spawn(async move {
                    show_main_window(&app_clone);
                    if perform_switch(&app_clone, &svc_id).is_ok() {
                        let _ = app_clone.emit_to(SIDEBAR_LABEL, "service-activated", svc_id);
                    }
                });
                Ok(())
            });

        if let Some(ref path) = icon_path {
            let p = Path::new(path);
            if p.exists() {
                toast = toast.icon(p, IconCrop::Circular, &title);
            }
        }

        return toast.show().map_err(|e| e.to_string());
    }

    #[cfg(not(target_os = "windows"))]
    {
        let notif_id = {
            let state = app.state::<AppState>();
            let id = {
                let Ok(mut next) = state.next_notification_id.lock() else {
                    return Err("notification state lock error".to_string());
                };
                let current = *next;
                *next = next.wrapping_add(1).max(1);
                current
            };
            if let Ok(mut map) = state.notification_targets.lock() {
                map.insert(id, service_id.to_string());
                // Keep the map bounded to avoid unbounded growth during long sessions.
                if map.len() > 256 {
                    let oldest = id.wrapping_sub(256);
                    map.remove(&oldest);
                }
            }
            id
        };

        let mut builder = app
            .notification()
            .builder()
            .id(notif_id)
            .title(title)
            .body(body);

        if let Some(path) = icon_path {
            builder = builder.icon(path);
        }

        builder.show().map_err(|e| e.to_string())
    }
}

fn handle_title_change(app: &AppHandle, service_id: &str, service_name: &str, title: &str) {
    let count = parse_unread_count(title);
    let state = app.state::<AppState>();

    let (previous, _raw_total) = {
        let Ok(mut counts) = state.unread_counts.lock() else {
            return;
        };
        let prev = counts.insert(service_id.to_string(), count).unwrap_or(0);
        let sum: u32 = counts.values().sum();
        (prev, sum)
    };

    if count == previous {
        return;
    }

    let _ = app.emit_to(
        SIDEBAR_LABEL,
        "service-unread",
        UnreadPayload {
            service_id: service_id.to_string(),
            count,
        },
    );
    update_taskbar_and_tray(app, total_unread(app));

    let (should_notify_from_title, hide_preview) = state
        .config
        .lock()
        .ok()
        .and_then(|cfg| {
            cfg.services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| (s.notify_on_title_change, s.hide_message_preview))
        })
        .unwrap_or((false, false));

    if count > previous && should_notify_from_title && !is_notifications_suppressed(app, service_id)
    {
        let is_window_focused = app
            .get_window(MAIN_WINDOW_LABEL)
            .and_then(|w| w.is_focused().ok())
            .unwrap_or(false);
        let is_service_active = state
            .active_service
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .as_deref()
            == Some(service_id);
        let is_panel_open = state.panel_expanded.lock().map(|g| *g).unwrap_or(false);

        if !is_window_focused || !is_service_active || is_panel_open {
            let body = if hide_preview {
                "Nova mensagem".to_string()
            } else if count == 1 {
                "1 mensagem não lida".to_string()
            } else {
                format!("{count} mensagens não lidas")
            };
            let _ = send_service_notification(app, service_id, service_name.to_string(), body, None);
        }
    }
}

fn perform_hibernate(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        if let Some(wv) = window.get_webview(&service_label(service_id)) {
            wv.close().map_err(|e| e.to_string())?;
        }
    }

    state
        .hibernated
        .lock()
        .map_err(|e| e.to_string())?
        .insert(service_id.to_string());

    let cleared_split = state
        .secondary_service
        .lock()
        .ok()
        .map(|mut sec| {
            if sec.as_deref() == Some(service_id) {
                *sec = None;
                true
            } else {
                false
            }
        })
        .unwrap_or(false);

    if cleared_split {
        apply_visibility(app);
        emit_split_state(app);
    }

    let _ = app.emit_to(
        SIDEBAR_LABEL,
        "service-hibernated",
        HibernatedPayload {
            service_id: service_id.to_string(),
            hibernated: true,
        },
    );
    Ok(())
}

fn perform_remove(app: &AppHandle, service_id: &str) -> Result<Option<String>, String> {
    let state = app.state::<AppState>();
    let next_service = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.services.retain(|s| s.id != service_id);
        save_config(&cfg)?;
        cfg.services
            .iter()
            .find(|s| s.enabled)
            .map(|s| s.id.clone())
    };

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        if let Some(wv) = window.get_webview(&service_label(service_id)) {
            let _ = wv.close();
        }
    }

    if let Ok(mut hib) = state.hibernated.lock() {
        hib.remove(service_id);
    }
    if let Ok(mut last) = state.last_active.lock() {
        last.remove(service_id);
    }

    let total = {
        let Ok(mut counts) = state.unread_counts.lock() else {
            return Ok(next_service);
        };
        counts.remove(service_id);
        counts.values().sum()
    };
    update_taskbar_and_tray(app, total);

    let mut secondary = state.secondary_service.lock().map_err(|e| e.to_string())?;
    let mut split_changed = false;
    if secondary.as_deref() == Some(service_id) {
        *secondary = None;
        split_changed = true;
    }
    drop(secondary);

    let mut active = state.active_service.lock().map_err(|e| e.to_string())?;
    if active.as_deref() == Some(service_id) {
        *active = next_service.clone();
    }
    let has_any = next_service.is_some();
    drop(active);

    if !has_any {
        *state.panel_expanded.lock().map_err(|e| e.to_string())? = true;
    }
    if split_changed {
        emit_split_state(app);
    }
    apply_visibility(app);

    let _ = app.emit_to(
        SIDEBAR_LABEL,
        "service-removed",
        RemovedPayload {
            service_id: service_id.to_string(),
            next_id: next_service.clone(),
        },
    );

    Ok(next_service)
}

fn perform_set_split(app: &AppHandle, secondary_id: Option<String>) -> Result<Option<String>, String> {
    let state = app.state::<AppState>();
    let active_id = state.active_service.lock().ok().and_then(|g| g.clone());

    let next_secondary = match secondary_id {
        Some(id) if active_id.as_deref() == Some(id.as_str()) => None,
        Some(id) => {
            let target = state
                .config
                .lock()
                .map_err(|e| e.to_string())?
                .services
                .iter()
                .find(|s| s.id == id && s.enabled)
                .cloned();
            let Some(target) = target else {
                return Err(format!("Serviço '{id}' não encontrado"));
            };
            if let Ok(mut last) = state.last_active.lock() {
                last.insert(target.id.clone(), Instant::now());
            }
            let was_hibernated = state
                .hibernated
                .lock()
                .map(|mut h| h.remove(&target.id))
                .unwrap_or(false);
            if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
                if window.get_webview(&service_label(&target.id)).is_none() {
                    create_service_webview(app, &window, &target, true)?;
                }
            }
            if was_hibernated {
                let _ = app.emit_to(
                    SIDEBAR_LABEL,
                    "service-hibernated",
                    HibernatedPayload {
                        service_id: target.id.clone(),
                        hibernated: false,
                    },
                );
            }
            Some(target.id)
        }
        None => None,
    };

    *state.secondary_service.lock().map_err(|e| e.to_string())? = next_secondary.clone();
    *state.panel_expanded.lock().map_err(|e| e.to_string())? = false;
    apply_visibility(app);
    emit_split_state(app);
    Ok(next_secondary)
}

fn perform_toggle_split(app: &AppHandle) -> Result<Option<String>, String> {
    let (active_id, current_secondary, fallback_id) = {
        let state = app.state::<AppState>();
        let active = state.active_service.lock().ok().and_then(|g| g.clone());
        let sec = state.secondary_service.lock().ok().and_then(|g| g.clone());
        let fallback = state
            .config
            .lock()
            .ok()
            .and_then(|cfg| {
                cfg.services
                    .iter()
                    .filter(|s| s.enabled && active.as_deref() != Some(s.id.as_str()))
                    .map(|s| s.id.clone())
                    .next()
            });
        (active, sec, fallback)
    };

    if current_secondary.is_some() {
        return perform_set_split(app, None);
    }
    if active_id.is_none() || fallback_id.is_none() {
        return Ok(None);
    }
    perform_set_split(app, fallback_id)
}

fn perform_switch(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;

    let target = state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .services
        .iter()
        .find(|s| s.id == service_id && s.enabled)
        .ok_or_else(|| format!("Serviço '{service_id}' não encontrado"))?
        .clone();

    if let Ok(mut last) = state.last_active.lock() {
        last.insert(target.id.clone(), Instant::now());
    }

    *state.active_service.lock().map_err(|e| e.to_string())? = Some(target.id.clone());
    *state.panel_expanded.lock().map_err(|e| e.to_string())? = false;

    let cleared_split = state
        .secondary_service
        .lock()
        .ok()
        .map(|mut sec| {
            if sec.as_deref() == Some(target.id.as_str()) {
                *sec = None;
                true
            } else {
                false
            }
        })
        .unwrap_or(false);
    if cleared_split {
        emit_split_state(app);
    }

    sync_layout(app);

    let was_hibernated = state
        .hibernated
        .lock()
        .map(|mut h| h.remove(&target.id))
        .unwrap_or(false);

    if window.get_webview(&service_label(&target.id)).is_none() {
        create_service_webview(app, &window, &target, true)?;
    }

    if was_hibernated {
        let _ = app.emit_to(
            SIDEBAR_LABEL,
            "service-hibernated",
            HibernatedPayload {
                service_id: target.id.clone(),
                hibernated: false,
            },
        );
    }

    apply_visibility(app);
    Ok(())
}

fn spawn_calendar_dnd_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        let (enabled, url) = {
            let state = app.state::<AppState>();
            let cfg = state.config.lock().ok();
            match cfg {
                Some(c) => (c.calendar_auto_dnd, c.calendar_ics_url.clone()),
                None => (false, None),
            }
        };

        if enabled {
            if let Some(ics_url) = url.filter(|u| !u.trim().is_empty()) {
                if let Ok(in_meeting) = calendar::fetch_is_in_meeting(&ics_url) {
                    let (current_dnd, set_by_cal) = {
                        let state = app.state::<AppState>();
                        let dnd = state.config.lock().map(|c| c.dnd).unwrap_or(false);
                        let by_cal = state.dnd_set_by_calendar.lock().map(|g| *g).unwrap_or(false);
                        (dnd, by_cal)
                    };

                    if in_meeting && !current_dnd {
                        if let Ok(mut by_cal) = app.state::<AppState>().dnd_set_by_calendar.lock() {
                            *by_cal = true;
                        }
                        let _ = set_dnd_state(&app, true);
                    } else if !in_meeting && set_by_cal {
                        if let Ok(mut by_cal) = app.state::<AppState>().dnd_set_by_calendar.lock() {
                            *by_cal = false;
                        }
                        let _ = set_dnd_state(&app, false);
                    }
                }
            }
        }

        std::thread::sleep(Duration::from_secs(120));
    });
}

#[derive(Clone, serde::Serialize)]
struct CalendarSettings {
    ics_url: String,
    auto_dnd: bool,
}

#[derive(Clone, serde::Serialize)]
struct SpellcheckSettings {
    enabled: bool,
    language: String,
}

fn build_spellcheck_script(enabled: bool, language: &str) -> String {
    let lang_json = serde_json::to_string(language).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"
(() => {{
  const enabled = {enabled};
  const lang = {lang_json};
  const apply = () => {{
    if (!document.documentElement) return;
    document.documentElement.spellcheck = enabled;
    if (lang) document.documentElement.lang = lang;
  }};
  if (document.readyState === "loading") {{
    document.addEventListener("DOMContentLoaded", apply, {{ once: true }});
  }} else {{
    apply();
  }}
}})();
"#
    )
}

#[tauri::command]
fn get_spellcheck_settings(state: State<'_, AppState>) -> Result<SpellcheckSettings, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?;
    Ok(SpellcheckSettings {
        enabled: cfg.spellcheck_enabled,
        language: cfg.spellcheck_language.clone().unwrap_or_default(),
    })
}

#[tauri::command]
fn set_spellcheck_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
    language: String,
) -> Result<SpellcheckSettings, String> {
    let trimmed = language.trim().to_string();
    {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.spellcheck_enabled = enabled;
        cfg.spellcheck_language = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.clone())
        };
        save_config(&cfg)?;
    }

    let script = build_spellcheck_script(enabled, &trimmed);
    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        let services = state
            .config
            .lock()
            .map(|c| c.services.clone())
            .unwrap_or_default();
        for svc in services.iter().filter(|s| s.enabled) {
            if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
                let _ = wv.eval(&script);
            }
        }
    }

    Ok(SpellcheckSettings {
        enabled,
        language: trimmed,
    })
}

#[tauri::command]
fn get_notification_history(state: State<'_, AppState>) -> Result<Vec<NotificationRecord>, String> {
    Ok(state
        .notification_history
        .lock()
        .map_err(|e| e.to_string())?
        .iter()
        .cloned()
        .collect())
}

#[tauri::command]
fn clear_notification_history(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .notification_history
        .lock()
        .map_err(|e| e.to_string())?
        .clear();
    let _ = app.emit_to(
        SIDEBAR_LABEL,
        "notification-history-updated",
        Vec::<NotificationRecord>::new(),
    );
    Ok(())
}

#[tauri::command]
fn get_vip_rules(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    Ok(state.config.lock().map_err(|e| e.to_string())?.vip_rules.clone())
}

#[tauri::command]
fn set_vip_rules(state: State<'_, AppState>, rules: Vec<String>) -> Result<Vec<String>, String> {
    let cleaned: Vec<String> = rules
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect();
    let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
    cfg.vip_rules = cleaned.clone();
    save_config(&cfg)?;
    Ok(cleaned)
}

#[tauri::command]
fn get_calendar_settings(state: State<'_, AppState>) -> Result<CalendarSettings, String> {
    let cfg = state.config.lock().map_err(|e| e.to_string())?;
    Ok(CalendarSettings {
        ics_url: cfg.calendar_ics_url.clone().unwrap_or_default(),
        auto_dnd: cfg.calendar_auto_dnd,
    })
}

#[tauri::command]
fn set_calendar_settings(
    state: State<'_, AppState>,
    ics_url: String,
    auto_dnd: bool,
) -> Result<CalendarSettings, String> {
    let trimmed = ics_url.trim().to_string();
    if auto_dnd && !trimmed.is_empty() && !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Calendar URL must start with http:// or https://".to_string());
    }
    let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
    cfg.calendar_ics_url = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.clone())
    };
    cfg.calendar_auto_dnd = auto_dnd;
    save_config(&cfg)?;
    Ok(CalendarSettings {
        ics_url: trimmed,
        auto_dnd,
    })
}

fn spawn_auto_hibernate_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        let candidates = {
            let state = app.state::<AppState>();
            let active = state.active_service.lock().ok().and_then(|g| g.clone());
            let hibernated = state
                .hibernated
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            let last_active = state
                .last_active
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            let services = state
                .config
                .lock()
                .map(|g| g.services.clone())
                .unwrap_or_default();

            services
                .into_iter()
                .filter_map(|svc| {
                    let mins = svc.hibernate_after_minutes?;
                    if !svc.enabled || mins == 0 {
                        return None;
                    }
                    if active.as_deref() == Some(svc.id.as_str()) || hibernated.contains(&svc.id) {
                        return None;
                    }
                    let last = last_active.get(&svc.id)?;
                    if last.elapsed() >= Duration::from_secs(mins.saturating_mul(60)) {
                        Some(svc.id)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };

        for id in candidates {
            let _ = perform_hibernate(&app, &id);
        }
    });
}

fn send_test_notification(app: &AppHandle) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Combox")
        .body("Notificações nativas funcionando!")
        .show()
        .map_err(|e| {
            eprintln!("[combox] erro ao enviar notificação de teste: {e}");
            e.to_string()
        })
}

fn setup_tray(app: &AppHandle, dnd: bool) -> tauri::Result<()> {
    let menu = build_tray_menu(app, dnd)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(if dnd {
            "Combox — Não perturbe"
        } else {
            "Combox"
        })
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

fn handle_menu_event(app: &AppHandle, id: &str) {
    if id == "show" {
        show_main_window(app);
        return;
    }
    if id == "toggle-dnd" {
        let current = app
            .state::<AppState>()
            .config
            .lock()
            .map(|c| c.dnd)
            .unwrap_or(false);
        let _ = set_dnd_state(app, !current);
        return;
    }
    if id == "dnd-30" {
        let _ = snooze_dnd(app, 30);
        return;
    }
    if id == "dnd-60" {
        let _ = snooze_dnd(app, 60);
        return;
    }
    if id == "dnd-120" {
        let _ = snooze_dnd(app, 120);
        return;
    }
    if id == "test-notification" {
        let _ = send_test_notification(app);
        return;
    }
    if id == "quit" {
        app.exit(0);
        return;
    }

    if let Some(svc_id) = id.strip_prefix("ctx-reload:") {
        if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
            if let Some(wv) = window.get_webview(&service_label(svc_id)) {
                let _ = wv.eval("window.location.reload()");
            }
        }
    } else if let Some(svc_id) = id.strip_prefix("ctx-mute:") {
        let _ = toggle_service_mute(app, svc_id);
    } else if let Some(svc_id) = id.strip_prefix("ctx-audio:") {
        let _ = toggle_service_audio_mute(app, svc_id);
    } else if let Some(svc_id) = id.strip_prefix("ctx-hibernate:") {
        let _ = perform_hibernate(app, svc_id);
    } else if let Some(svc_id) = id.strip_prefix("ctx-wake:") {
        let app_clone = app.clone();
        let svc_id = svc_id.to_string();
        tauri::async_runtime::spawn(async move {
            let _ = perform_switch(&app_clone, &svc_id);
        });
    } else if let Some(svc_id) = id.strip_prefix("ctx-split:") {
        let app_clone = app.clone();
        let svc_id = svc_id.to_string();
        tauri::async_runtime::spawn(async move {
            let current = app_clone
                .state::<AppState>()
                .secondary_service
                .lock()
                .ok()
                .and_then(|g| g.clone());
            let next = if current.as_deref() == Some(svc_id.as_str()) {
                None
            } else {
                Some(svc_id)
            };
            let _ = perform_set_split(&app_clone, next);
        });
    } else if let Some(svc_id) = id.strip_prefix("ctx-remove:") {
        let _ = perform_remove(app, svc_id);
    }
}

#[cfg(target_os = "windows")]
fn apply_webview_audio_mute(webview: &tauri::Webview, muted: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows_core::Interface;

    let _ = webview.with_webview(move |platform_webview| unsafe {
        let Ok(core) = platform_webview.controller().CoreWebView2() else {
            return;
        };
        if let Ok(core_8) = core.cast::<ICoreWebView2_8>() {
            let _ = core_8.SetIsMuted(muted);
        }
    });
}

#[cfg(target_os = "windows")]
fn setup_webview_hooks(
    webview: &tauri::Webview,
    app: AppHandle,
    service_id: String,
    service_name: String,
    audio_muted: bool,
) {
    use webview2_com::{
        take_pwstr,
        Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_8, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
            COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        },
        AcceleratorKeyPressedEventHandler, PermissionRequestedEventHandler,
        WebMessageReceivedEventHandler,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
    use windows_core::{Interface, PWSTR};

    let app_for_keys = app.clone();
    let _ = webview.with_webview(move |platform_webview| unsafe {
        let controller = platform_webview.controller();
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };

        if let Ok(core_8) = core.cast::<ICoreWebView2_8>() {
            let _ = core_8.SetIsMuted(audio_muted);
        }

        let permission_handler =
            PermissionRequestedEventHandler::create(Box::new(|_sender, args| {
                if let Some(args) = args {
                    let mut kind = Default::default();
                    if args.PermissionKind(&mut kind).is_ok()
                        && kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS
                    {
                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                    }
                }
                Ok(())
            }));
        let mut permission_token = 0i64;
        let _ = core.add_PermissionRequested(&permission_handler, &mut permission_token);

        let web_msg_handler = WebMessageReceivedEventHandler::create(Box::new(
            move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut raw = PWSTR::null();
                if args.TryGetWebMessageAsString(&mut raw).is_err() {
                    return Ok(());
                }
                let text = take_pwstr(raw);
                let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
                    return Ok(());
                };
                let msg_type = value.get("type").and_then(|v| v.as_str());

                if msg_type == Some("combox-cycle-workspace") {
                    let delta = value.get("delta").and_then(|v| v.as_i64()).unwrap_or(1);
                    let _ = app.emit_to(SIDEBAR_LABEL, "cycle-workspace", delta);
                    return Ok(());
                }

                if msg_type == Some("combox-open-url") {
                    if let Some(raw_url) = value.get("url").and_then(|v| v.as_str()) {
                        let trimmed = raw_url.trim();
                        if let Ok(parsed) = tauri::Url::parse(trimmed) {
                            let (open_inside, allowed_hosts) = app
                                .state::<AppState>()
                                .config
                                .lock()
                                .ok()
                                .and_then(|cfg| {
                                    cfg.services
                                        .iter()
                                        .find(|s| s.id == service_id)
                                        .map(|s| (s.open_links_inside, s.allowed_hosts.clone()))
                                })
                                .unwrap_or((false, Vec::new()));

                            if open_deep_link(&app, trimmed, Some(&service_id)) {
                                return Ok(());
                            }
                            if open_inside || is_allowed_url(&parsed, &allowed_hosts) {
                                if let Ok(js_url) = serde_json::to_string(trimmed) {
                                    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
                                        if let Some(wv) =
                                            window.get_webview(&service_label(&service_id))
                                        {
                                            let _ = wv
                                                .eval(&format!("window.location.href = {js_url};"));
                                        }
                                    }
                                }
                            } else {
                                open_in_browser(&app, trimmed);
                            }
                        }
                    }
                    return Ok(());
                }

                if msg_type != Some("combox-notification") {
                    return Ok(());
                }
                let raw_title = value
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let raw_body = value
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let is_vip = matches_vip_rule(&app, &raw_title, &raw_body);
                if is_notifications_suppressed(&app, &service_id) && !is_vip {
                    return Ok(());
                }

                let display_title = if raw_title.is_empty() {
                    service_name.clone()
                } else {
                    raw_title
                };

                let hide_preview = should_hide_message_preview(&app, &service_id);
                let body = if hide_preview {
                    "New message".to_string()
                } else {
                    raw_body
                };
                let icon_uri = if hide_preview {
                    None
                } else {
                    value
                        .get("icon")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                };

                let app_bg = app.clone();
                let svc_id_bg = service_id.clone();
                let icon_scheme = icon_uri
                    .as_deref()
                    .and_then(|u| u.split(':').next())
                    .unwrap_or("none")
                    .to_string();
                std::thread::spawn(move || {
                    let local_icon = icon_uri
                        .as_deref()
                        .and_then(notif_icon::resolve_icon_to_local_file);
                    eprintln!(
                        "[combox] notif({svc_id_bg}): icon_scheme={icon_scheme}, cached={}",
                        local_icon.is_some()
                    );
                    if let Err(e) = send_service_notification(
                        &app_bg,
                        &svc_id_bg,
                        display_title,
                        body,
                        local_icon,
                    ) {
                        eprintln!("[combox] notification error: {e}");
                    }
                });

                Ok(())
            },
        ));
        let mut msg_token = 0i64;
        let _ = core.add_WebMessageReceived(&web_msg_handler, &mut msg_token);

        // Intercept Ctrl+K, Ctrl+R, and Ctrl+1..9 while a child WebView has focus.
        let key_handler = AcceleratorKeyPressedEventHandler::create(Box::new(
            move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = Default::default();
                if args.KeyEventKind(&mut kind).is_err()
                    || kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                {
                    return Ok(());
                }

                let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
                let alt = GetKeyState(VK_MENU.0 as i32) < 0;
                let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
                if !ctrl || alt || shift {
                    return Ok(());
                }

                let mut vk = 0u32;
                if args.VirtualKey(&mut vk).is_err() {
                    return Ok(());
                }

                if vk == 0x4B {
                    // Ctrl+K -> open quick-switch palette
                    let app_clone = app_for_keys.clone();
                    let _ = app_for_keys.run_on_main_thread(move || {
                        if let Some(state) = app_clone.try_state::<AppState>() {
                            if let Ok(mut expanded) = state.panel_expanded.lock() {
                                *expanded = true;
                            }
                        }
                        apply_visibility(&app_clone);
                        if let Some(window) = app_clone.get_window(MAIN_WINDOW_LABEL) {
                            if let Some(sidebar) = window.get_webview(SIDEBAR_LABEL) {
                                let _ = sidebar.set_focus();
                            }
                        }
                        let _ = app_clone.emit_to(SIDEBAR_LABEL, "open-palette", ());
                    });
                    let _ = args.SetHandled(true);
                } else if vk == 0xBB || vk == 0x6B {
                    // Ctrl++ / Ctrl+= -> zoom in active service
                    let app_clone = app_for_keys.clone();
                    let _ = app_for_keys.run_on_main_thread(move || {
                        adjust_active_zoom(&app_clone, Some(0.1));
                    });
                    let _ = args.SetHandled(true);
                } else if vk == 0xBD || vk == 0x6D {
                    // Ctrl+- -> zoom out active service
                    let app_clone = app_for_keys.clone();
                    let _ = app_for_keys.run_on_main_thread(move || {
                        adjust_active_zoom(&app_clone, Some(-0.1));
                    });
                    let _ = args.SetHandled(true);
                } else if vk == 0x30 || vk == 0x60 {
                    // Ctrl+0 -> reset zoom
                    let app_clone = app_for_keys.clone();
                    let _ = app_for_keys.run_on_main_thread(move || {
                        adjust_active_zoom(&app_clone, None);
                    });
                    let _ = args.SetHandled(true);
                } else if vk == 0xDC {
                    // Ctrl+\ -> toggle split view
                    let app_clone = app_for_keys.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = perform_toggle_split(&app_clone);
                    });
                    let _ = args.SetHandled(true);
                } else if vk == 0x52 {
                    // Ctrl+R -> reload active service
                    let app_clone = app_for_keys.clone();
                    let _ = app_for_keys.run_on_main_thread(move || {
                        let active = app_clone
                            .state::<AppState>()
                            .active_service
                            .lock()
                            .ok()
                            .and_then(|g| g.clone());
                        if let (Some(id), Some(window)) =
                            (active, app_clone.get_window(MAIN_WINDOW_LABEL))
                        {
                            if let Some(wv) = window.get_webview(&service_label(&id)) {
                                let _ = wv.eval("window.location.reload()");
                            }
                        }
                    });
                    let _ = args.SetHandled(true);
                } else if (0x31..=0x39).contains(&vk) {
                    // Ctrl+1..9 -> switch service by position
                    let idx = (vk - 0x31) as usize;
                    let target_id = app_for_keys
                        .state::<AppState>()
                        .config
                        .lock()
                        .ok()
                        .and_then(|cfg| {
                            cfg.services
                                .iter()
                                .filter(|s| s.enabled)
                                .nth(idx)
                                .map(|s| s.id.clone())
                        });
                    if let Some(target_id) = target_id {
                        let app_clone = app_for_keys.clone();
                        tauri::async_runtime::spawn(async move {
                            if perform_switch(&app_clone, &target_id).is_ok() {
                                let _ = app_clone.emit_to(
                                    SIDEBAR_LABEL,
                                    "service-activated",
                                    target_id,
                                );
                            }
                        });
                        let _ = args.SetHandled(true);
                    }
                }

                Ok(())
            },
        ));
        let mut key_token = 0i64;
        let _ = controller.add_AcceleratorKeyPressed(&key_handler, &mut key_token);
    });
}

fn open_in_browser(app: &AppHandle, url: &str) {
    let app_bg = app.clone();
    let url_owned = url.to_string();
    std::thread::spawn(move || {
        if let Err(e) = app_bg.opener().open_url(&url_owned, None::<&str>) {
            eprintln!("[combox] failed to open URL '{url_owned}': {e}");
        }
    });
}

fn create_service_webview(
    app: &AppHandle,
    window: &tauri::Window,
    service: &ServiceConfig,
    visible: bool,
) -> Result<(), String> {
    let parsed_url: tauri::Url = service.url.parse().map_err(|e| format!("{e}"))?;
    let allowed_hosts = service.allowed_hosts.clone();
    let allowed_hosts_new_win = service.allowed_hosts.clone();
    let app_for_nav = app.clone();
    let app_for_new_win = app.clone();
    let app_for_title = app.clone();
    let svc_id = service.id.clone();
    let svc_name = service.name.clone();

    let layout = current_layout(app);
    let (pos, size) = content_bounds(window, &layout);

    let open_links_inside = service.open_links_inside;
    let svc_id_for_nav = service.id.clone();
    let svc_id_for_new_win = service.id.clone();

    let mut builder = WebviewBuilder::new(service_label(&service.id), WebviewUrl::External(parsed_url))
        .on_navigation(move |url| {
            let scheme = url.scheme();
            if scheme == "about" || scheme == "blob" || scheme == "data" {
                return true;
            }
            if open_deep_link(&app_for_nav, url.as_str(), Some(&svc_id_for_nav)) {
                return false;
            }
            if open_links_inside || is_allowed_url(url, &allowed_hosts) {
                return true;
            }
            open_in_browser(&app_for_nav, url.as_str());
            false
        })
        // Handle target="_blank" and window.open() links (used by WhatsApp, Telegram, Slack, etc.).
        .on_new_window(move |url, _features| {
            let scheme = url.scheme();
            if scheme == "about" || scheme == "blob" || scheme == "data" {
                return NewWindowResponse::Allow;
            }
            if open_deep_link(&app_for_new_win, url.as_str(), Some(&svc_id_for_new_win)) {
                return NewWindowResponse::Deny;
            }
            if open_links_inside || is_allowed_url(&url, &allowed_hosts_new_win) {
                if let Ok(js_url) = serde_json::to_string(url.as_str()) {
                    if let Some(window) = app_for_new_win.get_window(MAIN_WINDOW_LABEL) {
                        if let Some(wv) = window.get_webview(&service_label(&svc_id_for_new_win)) {
                            let _ = wv.eval(&format!("window.location.href = {js_url};"));
                        }
                    }
                }
                return NewWindowResponse::Deny;
            }
            open_in_browser(&app_for_new_win, url.as_str());
            NewWindowResponse::Deny
        })
        .on_document_title_changed(move |_webview, title| {
            handle_title_change(&app_for_title, &svc_id, &svc_name, &title);
        });

    #[cfg(target_os = "windows")]
    {
        builder = builder.initialization_script(WEBVIEW2_NOTIF_BRIDGE_JS);
    }

    let (sc_enabled, sc_lang) = app
        .state::<AppState>()
        .config
        .lock()
        .map(|cfg| {
            (
                cfg.spellcheck_enabled,
                cfg.spellcheck_language
                    .clone()
                    .unwrap_or_else(|| cfg.language.clone()),
            )
        })
        .unwrap_or_else(|_| (true, "en".to_string()));
    builder = builder.initialization_script(&build_spellcheck_script(sc_enabled, &sc_lang));

    // Isolate cookies/storage only for multi-account or explicitly isolated services.
    if service.isolated_session {
        let data_dir = service_data_dir(&service.id);
        fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        builder = builder.data_directory(data_dir);
    }

    if let Some(ua) = &service.user_agent {
        let ua = ua.trim();
        if !ua.is_empty() {
            builder = builder.user_agent(ua);
        }
    }

    let webview = window.add_child(builder, pos, size).map_err(|e| {
        eprintln!("[combox] erro ao criar webview '{}': {e}", service.id);
        e.to_string()
    })?;

    let dnd_active = app
        .state::<AppState>()
        .config
        .lock()
        .map(|cfg| cfg.dnd)
        .unwrap_or(false);

    #[cfg(target_os = "windows")]
    setup_webview_hooks(
        &webview,
        app.clone(),
        service.id.clone(),
        service.name.clone(),
        dnd_active || service.audio_muted,
    );
    #[cfg(not(target_os = "windows"))]
    let _ = dnd_active;

    let zoom = clamp_zoom(service.zoom);
    if (zoom - 1.0).abs() > f64::EPSILON {
        let _ = webview.set_zoom(zoom);
    }

    if visible {
        let _ = webview.show();
        let _ = webview.set_focus();
    } else {
        let _ = webview.hide();
    }

    Ok(())
}

#[tauri::command]
fn get_services(state: State<'_, AppState>) -> Result<Vec<ServiceConfig>, String> {
    Ok(state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .services
        .iter()
        .filter(|s| s.enabled)
        .cloned()
        .collect())
}

#[tauri::command]
fn get_dnd(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.config.lock().map_err(|e| e.to_string())?.dnd)
}

#[tauri::command]
fn get_language(state: State<'_, AppState>) -> Result<String, String> {
    Ok(normalize_language(
        &state.config.lock().map_err(|e| e.to_string())?.language,
    ))
}

#[tauri::command]
fn set_language(
    app: AppHandle,
    state: State<'_, AppState>,
    language: String,
) -> Result<String, String> {
    let normalized = normalize_language(&language);
    let (normalized, dnd) = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.language = normalized.clone();
        save_config(&cfg)?;
        (normalized, cfg.dnd)
    };
    refresh_tray_menu(&app, dnd);
    let _ = app.emit_to(SIDEBAR_LABEL, "language-changed", normalized.clone());
    Ok(normalized)
}

#[tauri::command]
async fn check_for_updates(app: AppHandle) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;

    let updater = match app.updater() {
        Ok(u) => u,
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("pubkey") || msg.contains("key") || msg.contains("empty") {
                return Err("updater_unconfigured".to_string());
            }
            return Err(msg);
        }
    };

    match updater.check().await {
        Ok(Some(update)) => {
            let _version = update.version.clone();
            update
                .download_and_install(|_, _| {}, || {})
                .await
                .map_err(|e| e.to_string())?;
            app.restart();
            #[allow(unreachable_code)]
            Ok(_version)
        }
        Ok(None) => Ok("up_to_date".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn get_layout(state: State<'_, AppState>) -> Result<String, String> {
    Ok(normalize_layout(
        &state.config.lock().map_err(|e| e.to_string())?.layout,
    ))
}

#[tauri::command]
fn set_layout(app: AppHandle, state: State<'_, AppState>, layout: String) -> Result<String, String> {
    let normalized = normalize_layout(&layout);
    {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.layout = normalized.clone();
        save_config(&cfg)?;
    }
    sync_layout(&app);
    let _ = app.emit_to(SIDEBAR_LABEL, "layout-changed", normalized.clone());
    Ok(normalized)
}

#[tauri::command]
fn set_dnd(app: AppHandle, enabled: bool) -> Result<bool, String> {
    set_dnd_state(&app, enabled)
}

#[tauri::command]
fn snooze_dnd_minutes(app: AppHandle, minutes: u64) -> Result<bool, String> {
    snooze_dnd(&app, minutes)
}

#[tauri::command]
fn toggle_mute_service(app: AppHandle, service_id: String) -> Result<bool, String> {
    toggle_service_mute(&app, &service_id)
}

#[tauri::command]
fn toggle_audio_mute_service(app: AppHandle, service_id: String) -> Result<bool, String> {
    toggle_service_audio_mute(&app, &service_id)
}

#[tauri::command]
fn set_panel_mode(app: AppHandle, state: State<'_, AppState>, expanded: bool) -> Result<(), String> {
    *state.panel_expanded.lock().map_err(|e| e.to_string())? = expanded;
    apply_visibility(&app);
    Ok(())
}

fn apply_service_zoom(app: &AppHandle, service_id: &str, new_zoom: f64) -> Result<f64, String> {
    let clamped = clamp_zoom(new_zoom);
    {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let svc = cfg
            .services
            .iter_mut()
            .find(|s| s.id == service_id)
            .ok_or_else(|| format!("Service '{service_id}' not found"))?;
        svc.zoom = clamped;
        save_config(&cfg)?;
    }

    if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
        if let Some(wv) = window.get_webview(&service_label(service_id)) {
            let _ = wv.set_zoom(clamped);
        }
    }

    emit_services_updated(app);
    Ok(clamped)
}

fn adjust_active_zoom(app: &AppHandle, delta: Option<f64>) {
    let active_and_zoom = {
        let state = app.state::<AppState>();
        let active = state.active_service.lock().ok().and_then(|g| g.clone());
        let zoom = active.as_deref().and_then(|id| {
            state
                .config
                .lock()
                .ok()
                .and_then(|cfg| cfg.services.iter().find(|s| s.id == id).map(|s| s.zoom))
        });
        active.zip(zoom)
    };

    if let Some((id, current)) = active_and_zoom {
        let target = match delta {
            Some(d) => current + d,
            None => 1.0,
        };
        let _ = apply_service_zoom(app, &id, target);
    }
}

#[tauri::command]
fn set_service_zoom(app: AppHandle, service_id: String, zoom: f64) -> Result<f64, String> {
    apply_service_zoom(&app, &service_id, zoom)
}

#[tauri::command]
fn get_split_ratio(state: State<'_, AppState>) -> Result<f64, String> {
    Ok(clamp_split_ratio(
        state.config.lock().map_err(|e| e.to_string())?.split_ratio,
    ))
}

#[tauri::command]
fn set_split_ratio(app: AppHandle, state: State<'_, AppState>, ratio: f64) -> Result<f64, String> {
    let clamped = clamp_split_ratio(ratio);
    {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.split_ratio = clamped;
        save_config(&cfg)?;
    }
    sync_layout(&app);
    Ok(clamped)
}

#[tauri::command]
fn swap_split(app: AppHandle, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let (new_active, new_secondary) = {
        let mut active = state.active_service.lock().map_err(|e| e.to_string())?;
        let mut secondary = state.secondary_service.lock().map_err(|e| e.to_string())?;
        if active.is_some() && secondary.is_some() {
            let old_active = active.clone();
            *active = secondary.clone();
            *secondary = old_active;
        }
        (active.clone(), secondary.clone())
    };
    apply_visibility(&app);
    emit_split_state(&app);
    if let Some(id) = new_active {
        let _ = app.emit_to(SIDEBAR_LABEL, "service-activated", id);
    }
    Ok(new_secondary)
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }
    manager.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_memory_stats() -> MemoryStats {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = r#"
$ids = (Get-Process combox -ErrorAction SilentlyContinue).Id
$procs = Get-CimInstance Win32_Process | Where-Object {
  $_.Name -eq 'combox.exe' -or (
    $_.Name -eq 'msedgewebview2.exe' -and (
      $ids -contains $_.ParentProcessId -or $_.CommandLine -match 'combox'
    )
  )
}
$total = ($procs | Measure-Object WorkingSetSize -Sum).Sum / 1MB
$rust = ($procs | Where-Object { $_.Name -eq 'combox.exe' } | Measure-Object WorkingSetSize -Sum).Sum / 1MB
"$($procs.Count)|$([math]::Round($total,1))|$([math]::Round($rust,1))"
"#;
        if let Ok(output) = Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            let parts: Vec<&str> = text.trim().split('|').collect();
            if parts.len() == 3 {
                let count = parts[0].trim().parse::<usize>().unwrap_or(0);
                let total = parts[1].trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                let rust = parts[2].trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                return MemoryStats {
                    total_mb: total,
                    rust_mb: rust,
                    process_count: count,
                };
            }
        }
        return MemoryStats {
            total_mb: 0.0,
            rust_mb: 0.0,
            process_count: 1,
        };
    }

    #[cfg(target_os = "linux")]
    {
        let page_size = 4096.0_f64;
        let read_rss_mb = |pid: &str| -> f64 {
            let path = format!("/proc/{pid}/statm");
            if let Ok(content) = fs::read_to_string(path) {
                if let Some(rss_pages) = content.split_whitespace().nth(1) {
                    if let Ok(pages) = rss_pages.parse::<f64>() {
                        return (pages * page_size) / (1024.0 * 1024.0);
                    }
                }
            }
            0.0
        };
        let rust_mb = read_rss_mb("self");
        let mut total_mb = rust_mb;
        let mut process_count = 1usize;
        if let Ok(entries) = fs::read_dir("/proc") {
            let my_pid = std::process::id().to_string();
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name == my_pid || !name.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(comm) = fs::read_to_string(format!("/proc/{name}/comm")) {
                    let c = comm.trim();
                    if c == "WebKitWebProcess" || c == "WebKitNetworkProcess" {
                        total_mb += read_rss_mb(&name);
                        process_count += 1;
                    }
                }
            }
        }
        return MemoryStats {
            total_mb: (total_mb * 10.0).round() / 10.0,
            rust_mb: (rust_mb * 10.0).round() / 10.0,
            process_count,
        };
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        MemoryStats {
            total_mb: 0.0,
            rust_mb: 0.0,
            process_count: 1,
        }
    }
}

#[tauri::command]
fn get_split_state(state: State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.secondary_service.lock().map_err(|e| e.to_string())?.clone())
}

#[tauri::command]
async fn set_split_service(
    app: AppHandle,
    service_id: Option<String>,
) -> Result<Option<String>, String> {
    perform_set_split(&app, service_id)
}

#[tauri::command]
async fn toggle_split(app: AppHandle) -> Result<Option<String>, String> {
    perform_toggle_split(&app)
}

#[tauri::command]
async fn switch_service(app: AppHandle, service_id: String) -> Result<(), String> {
    perform_switch(&app, &service_id)
}

#[tauri::command]
fn get_workspaces(state: State<'_, AppState>) -> Vec<WorkspaceConfig> {
    state
        .config
        .lock()
        .map(|cfg| cfg.workspaces.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn get_active_workspace(state: State<'_, AppState>) -> Option<String> {
    state
        .config
        .lock()
        .ok()
        .and_then(|cfg| cfg.active_workspace.clone())
}

#[tauri::command]
fn add_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    color: Option<String>,
    short_label: Option<String>,
    icon: Option<String>,
) -> Result<WorkspaceConfig, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Workspace name cannot be empty.".into());
    }
    let color = color
        .map(|c| c.trim().to_string())
        .filter(|c| c.starts_with('#') && (c.len() == 7 || c.len() == 4))
        .unwrap_or_else(|| "#4f8cff".to_string());
    let short_label = short_label
        .map(|s| s.trim().chars().take(2).collect::<String>().to_uppercase())
        .filter(|s| !s.is_empty());
    let icon = icon
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let (ws, list) = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let id = unique_workspace_id(&name, &cfg.workspaces);
        let ws = WorkspaceConfig {
            id,
            name,
            color,
            short_label,
            icon,
        };
        cfg.workspaces.push(ws.clone());
        save_config(&cfg)?;
        (ws, cfg.workspaces.clone())
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "workspaces-updated", list);
    Ok(ws)
}

#[tauri::command]
fn set_service_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    service_id: String,
    workspace_id: Option<String>,
) -> Result<Vec<ServiceConfig>, String> {
    let next_ws = workspace_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let services = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        if let Some(ref id) = next_ws {
            if !cfg.workspaces.iter().any(|w| &w.id == id) {
                return Err(format!("Workspace '{id}' not found"));
            }
        }
        let svc = cfg
            .services
            .iter_mut()
            .find(|s| s.id == service_id)
            .ok_or_else(|| format!("Service '{service_id}' not found"))?;
        svc.workspace = next_ws;
        save_config(&cfg)?;
        cfg.services
            .iter()
            .filter(|s| s.enabled)
            .cloned()
            .collect::<Vec<_>>()
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "services-updated", services.clone());
    Ok(services)
}

#[tauri::command]
fn rename_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_id: String,
    name: String,
) -> Result<Vec<WorkspaceConfig>, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Workspace name cannot be empty.".into());
    }
    let list = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let ws = cfg
            .workspaces
            .iter_mut()
            .find(|w| w.id == workspace_id)
            .ok_or_else(|| format!("Workspace '{workspace_id}' not found"))?;
        ws.name = name;
        save_config(&cfg)?;
        cfg.workspaces.clone()
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "workspaces-updated", list.clone());
    Ok(list)
}

#[tauri::command]
fn remove_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_id: String,
) -> Result<Vec<WorkspaceConfig>, String> {
    let (workspaces, services, active_ws) = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        cfg.workspaces.retain(|w| w.id != workspace_id);
        for svc in &mut cfg.services {
            if svc.workspace.as_deref() == Some(workspace_id.as_str()) {
                svc.workspace = None;
            }
        }
        if cfg.active_workspace.as_deref() == Some(workspace_id.as_str()) {
            cfg.active_workspace = None;
        }
        save_config(&cfg)?;
        (
            cfg.workspaces.clone(),
            cfg.services
                .iter()
                .filter(|s| s.enabled)
                .cloned()
                .collect::<Vec<_>>(),
            cfg.active_workspace.clone(),
        )
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "workspaces-updated", workspaces.clone());
    let _ = app.emit_to(SIDEBAR_LABEL, "services-updated", services);
    let _ = app.emit_to(SIDEBAR_LABEL, "active-workspace-changed", active_ws);
    Ok(workspaces)
}

#[tauri::command]
fn set_active_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> Result<Option<String>, String> {
    let next = workspace_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let saved = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        if let Some(ref id) = next {
            if !cfg.workspaces.iter().any(|w| &w.id == id) {
                return Err(format!("Workspace '{id}' not found"));
            }
        }
        cfg.active_workspace = next;
        save_config(&cfg)?;
        cfg.active_workspace.clone()
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "active-workspace-changed", saved.clone());
    Ok(saved)
}

#[tauri::command]
async fn add_service(
    app: AppHandle,
    state: State<'_, AppState>,
    input: NewServiceInput,
) -> Result<ServiceConfig, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Informe um nome para o aplicativo.".into());
    }

    let (url, allowed_hosts) = normalize_url_and_hosts(&input.url, input.allowed_hosts)?;

    let short_label = input
        .short_label
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default_short_label(&name));

    let user_agent = input
        .user_agent
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let icon = input
        .icon
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let hibernate_after_minutes = input.hibernate_after_minutes.filter(|m| *m > 0);
    let notify_on_title_change = input.notify_on_title_change.unwrap_or(false);
    let muted = input.muted.unwrap_or(false);
    let hide_message_preview = input.hide_message_preview.unwrap_or(false);
    let audio_muted = input.audio_muted.unwrap_or(false);
    let show_badge = input.show_badge.unwrap_or(true);
    let open_links_inside = input.open_links_inside.unwrap_or(false);
    let requested_isolated = input.isolated_session.unwrap_or(false);
    let workspace = input
        .workspace
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let new_host = tauri::Url::parse(&url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()));

    let service = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        // Auto-isolate when adding a second account on the same domain.
        let duplicate_host = new_host.as_deref().is_some_and(|host| {
            cfg.services.iter().any(|s| {
                s.enabled
                    && tauri::Url::parse(&s.url)
                        .ok()
                        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
                        .as_deref()
                        == Some(host)
            })
        });
        let isolated_session = requested_isolated || duplicate_host;

        let id = unique_service_id(&name, &cfg.services);
        let svc = ServiceConfig {
            id,
            name,
            short_label,
            icon,
            url,
            allowed_hosts,
            user_agent,
            hibernate_after_minutes,
            notify_on_title_change,
            muted,
            hide_message_preview,
            audio_muted,
            show_badge,
            open_links_inside,
            isolated_session,
            workspace,
            zoom: 1.0,
            enabled: true,
        };
        cfg.services.push(svc.clone());
        save_config(&cfg)?;
        svc
    };

    if let Ok(mut last) = state.last_active.lock() {
        last.insert(service.id.clone(), Instant::now());
    }

    // Shrink the sidebar before adding the child WebView so WebView2 renders it immediately.
    *state.active_service.lock().map_err(|e| e.to_string())? = Some(service.id.clone());
    *state.panel_expanded.lock().map_err(|e| e.to_string())? = false;
    sync_layout(&app);

    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;
    create_service_webview(&app, &window, &service, true)?;
    apply_visibility(&app);

    Ok(service)
}

#[tauri::command]
async fn update_service(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateServiceInput,
) -> Result<ServiceConfig, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Informe um nome para o aplicativo.".into());
    }

    let (url, allowed_hosts) = normalize_url_and_hosts(&input.url, input.allowed_hosts)?;

    let short_label = input
        .short_label
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default_short_label(&name));

    let user_agent = input
        .user_agent
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let hibernate_after_minutes = input.hibernate_after_minutes.filter(|m| *m > 0);

    let (updated, needs_recreate) = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        let svc = cfg
            .services
            .iter_mut()
            .find(|s| s.id == input.id)
            .ok_or_else(|| format!("Serviço '{}' não encontrado", input.id))?;

        let recreate = svc.url != url
            || svc.user_agent != user_agent
            || svc.allowed_hosts != allowed_hosts
            || input
                .open_links_inside
                .is_some_and(|v| v != svc.open_links_inside)
            || input
                .isolated_session
                .is_some_and(|v| v != svc.isolated_session);

        svc.name = name;
        svc.short_label = short_label;
        if input.icon.is_some() {
            svc.icon = input.icon.filter(|s| !s.trim().is_empty());
        }
        svc.url = url;
        svc.allowed_hosts = allowed_hosts;
        svc.user_agent = user_agent;
        svc.hibernate_after_minutes = hibernate_after_minutes;
        if let Some(flag) = input.notify_on_title_change {
            svc.notify_on_title_change = flag;
        }
        if let Some(flag) = input.muted {
            svc.muted = flag;
        }
        if let Some(flag) = input.hide_message_preview {
            svc.hide_message_preview = flag;
        }
        if let Some(flag) = input.audio_muted {
            svc.audio_muted = flag;
        }
        if let Some(flag) = input.show_badge {
            svc.show_badge = flag;
        }
        if let Some(flag) = input.open_links_inside {
            svc.open_links_inside = flag;
        }
        if let Some(flag) = input.isolated_session {
            svc.isolated_session = flag;
        }
        if let Some(ws) = input.workspace {
            let trimmed = ws.trim();
            svc.workspace = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }

        let clone = svc.clone();
        save_config(&cfg)?;
        (clone, recreate)
    };

    if needs_recreate {
        let is_hibernated = state
            .hibernated
            .lock()
            .map(|h| h.contains(&updated.id))
            .unwrap_or(false);
        if !is_hibernated {
            if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
                if let Some(wv) = window.get_webview(&service_label(&updated.id)) {
                    let _ = wv.close();
                }
                let is_active = state
                    .active_service
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .as_deref()
                    == Some(updated.id.as_str());
                let is_panel_open = state.panel_expanded.lock().map(|g| *g).unwrap_or(false);
                create_service_webview(&app, &window, &updated, is_active && !is_panel_open)?;
            }
        }
    } else {
        #[cfg(target_os = "windows")]
        if let Some(window) = app.get_window(MAIN_WINDOW_LABEL) {
            if let Some(wv) = window.get_webview(&service_label(&updated.id)) {
                apply_webview_audio_mute(&wv, updated.audio_muted);
            }
        }
    }

    update_taskbar_and_tray(&app, total_unread(&app));
    emit_services_updated(&app);
    Ok(updated)
}

#[tauri::command]
fn move_service(
    app: AppHandle,
    state: State<'_, AppState>,
    service_id: String,
    direction: i32,
) -> Result<Vec<ServiceConfig>, String> {
    let services = {
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        if let Some(idx) = cfg.services.iter().position(|s| s.id == service_id) {
            let target = idx as isize + direction.signum() as isize;
            if target >= 0 && (target as usize) < cfg.services.len() {
                cfg.services.swap(idx, target as usize);
                save_config(&cfg)?;
            }
        }
        cfg.services
            .iter()
            .filter(|s| s.enabled)
            .cloned()
            .collect::<Vec<_>>()
    };
    let _ = app.emit_to(SIDEBAR_LABEL, "services-updated", services.clone());
    Ok(services)
}

#[tauri::command]
fn hibernate_service(app: AppHandle, service_id: String) -> Result<(), String> {
    perform_hibernate(&app, &service_id)
}

#[tauri::command]
fn remove_service(app: AppHandle, service_id: String) -> Result<Option<String>, String> {
    perform_remove(&app, &service_id)
}

#[tauri::command]
fn reload_service(app: AppHandle, service_id: String) -> Result<(), String> {
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;
    let wv = window
        .get_webview(&service_label(&service_id))
        .ok_or_else(|| "WebView do serviço não encontrada".to_string())?;
    wv.eval("window.location.reload()").map_err(|e| e.to_string())
}

#[tauri::command]
fn test_notification(app: AppHandle) -> Result<(), String> {
    send_test_notification(&app)
}

#[tauri::command]
fn show_dnd_menu(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Main window not found".to_string())?;
    let dnd = state.config.lock().map(|c| c.dnd).unwrap_or(false);
    let pt = is_pt_language(&app);

    let toggle_item = MenuItem::with_id(
        &app,
        "toggle-dnd",
        match (pt, dnd) {
            (true, true) => "Desativar Não perturbe",
            (true, false) => "Ativar Não perturbe",
            (false, true) => "Disable Do Not Disturb",
            (false, false) => "Enable Do Not Disturb",
        },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let s30 = MenuItem::with_id(
        &app,
        "dnd-30",
        if pt { "Pausar 30 min" } else { "Snooze 30 min" },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let s60 = MenuItem::with_id(
        &app,
        "dnd-60",
        if pt { "Pausar 1 hora" } else { "Snooze 1 hour" },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let s120 = MenuItem::with_id(
        &app,
        "dnd-120",
        if pt { "Pausar 2 horas" } else { "Snooze 2 hours" },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let test_item = MenuItem::with_id(
        &app,
        "test-notification",
        if pt {
            "Testar notificação"
        } else {
            "Test notification"
        },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let menu = Menu::with_items(&app, &[&toggle_item, &s30, &s60, &s120, &test_item])
        .map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
fn show_service_menu(
    app: AppHandle,
    state: State<'_, AppState>,
    service_id: String,
) -> Result<(), String> {
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;
    let is_hibernated = state
        .hibernated
        .lock()
        .map(|h| h.contains(&service_id))
        .unwrap_or(false);
    let is_muted = state
        .config
        .lock()
        .ok()
        .and_then(|cfg| {
            cfg.services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| s.muted)
        })
        .unwrap_or(false);

    let pt = is_pt_language(&app);
    let reload_item = MenuItem::with_id(
        &app,
        format!("ctx-reload:{service_id}"),
        if pt { "Recarregar" } else { "Reload" },
        !is_hibernated,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let is_audio_muted = state
        .config
        .lock()
        .ok()
        .and_then(|cfg| {
            cfg.services
                .iter()
                .find(|s| s.id == service_id)
                .map(|s| s.audio_muted)
        })
        .unwrap_or(false);

    let audio_item = MenuItem::with_id(
        &app,
        format!("ctx-audio:{service_id}"),
        match (pt, is_audio_muted) {
            (true, true) => "Ativar áudio",
            (true, false) => "Silenciar áudio",
            (false, true) => "Unmute audio",
            (false, false) => "Mute audio",
        },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let mute_item = MenuItem::with_id(
        &app,
        format!("ctx-mute:{service_id}"),
        match (pt, is_muted) {
            (true, true) => "Ativar notificações",
            (true, false) => "Silenciar notificações",
            (false, true) => "Enable notifications",
            (false, false) => "Mute notifications",
        },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let toggle_item = if is_hibernated {
        MenuItem::with_id(
            &app,
            format!("ctx-wake:{service_id}"),
            if pt { "Reativar" } else { "Wake" },
            true,
            None::<&str>,
        )
    } else {
        MenuItem::with_id(
            &app,
            format!("ctx-hibernate:{service_id}"),
            if pt { "Hibernar" } else { "Hibernate" },
            true,
            None::<&str>,
        )
    }
    .map_err(|e| e.to_string())?;

    let is_secondary = state
        .secondary_service
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .as_deref()
        == Some(service_id.as_str());
    let is_active = state
        .active_service
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .as_deref()
        == Some(service_id.as_str());

    let split_item = MenuItem::with_id(
        &app,
        format!("ctx-split:{service_id}"),
        match (pt, is_secondary) {
            (true, true) => "Fechar split",
            (true, false) => "Abrir ao lado (Split)",
            (false, true) => "Close split",
            (false, false) => "Open side by side (Split)",
        },
        !is_active,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let remove_item = MenuItem::with_id(
        &app,
        format!("ctx-remove:{service_id}"),
        if pt { "Remover" } else { "Remove" },
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;

    let menu = Menu::with_items(
        &app,
        &[
            &reload_item,
            &mute_item,
            &audio_item,
            &toggle_item,
            &split_item,
            &remove_item,
        ],
    )
    .map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = load_or_create_config();
    let initial_dnd = config.dnd;
    let first_service = config
        .services
        .iter()
        .find(|s| s.enabled)
        .map(|s| s.id.clone());
    let start_expanded = first_service.is_none();

    let mut initial_last_active = HashMap::new();
    let now = Instant::now();
    for svc in config.services.iter().filter(|s| s.enabled) {
        initial_last_active.insert(svc.id.clone(), now);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            show_main_window(app);
            for arg in args.iter().skip(1) {
                if open_deep_link(app, arg, None) {
                    break;
                }
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState {
            config: Mutex::new(config.clone()),
            active_service: Mutex::new(first_service.clone()),
            secondary_service: Mutex::new(None),
            panel_expanded: Mutex::new(start_expanded),
            unread_counts: Mutex::new(HashMap::new()),
            hibernated: Mutex::new(HashSet::new()),
            last_active: Mutex::new(initial_last_active),
            dnd_set_by_calendar: Mutex::new(false),
            dnd_until: Mutex::new(None),
            notification_history: Mutex::new(VecDeque::new()),
            notification_targets: Mutex::new(HashMap::new()),
            #[cfg(not(target_os = "windows"))]
            next_notification_id: Mutex::new(1),
        })
        .on_menu_event(|app, event| {
            handle_menu_event(app, event.id.as_ref());
        })
        .invoke_handler(tauri::generate_handler![
            get_services,
            get_workspaces,
            get_active_workspace,
            add_workspace,
            rename_workspace,
            remove_workspace,
            set_active_workspace,
            set_service_workspace,
            get_dnd,
            get_language,
            set_language,
            check_for_updates,
            get_layout,
            set_layout,
            set_dnd,
            snooze_dnd_minutes,
            toggle_mute_service,
            toggle_audio_mute_service,
            get_split_state,
            get_split_ratio,
            set_split_ratio,
            swap_split,
            set_split_service,
            toggle_split,
            set_service_zoom,
            get_autostart,
            set_autostart,
            get_calendar_settings,
            set_calendar_settings,
            get_spellcheck_settings,
            set_spellcheck_settings,
            get_vip_rules,
            set_vip_rules,
            get_notification_history,
            clear_notification_history,
            get_memory_stats,
            set_panel_mode,
            switch_service,
            add_service,
            update_service,
            move_service,
            hibernate_service,
            remove_service,
            reload_service,
            show_dnd_menu,
            show_service_menu,
            test_notification
        ])
        .setup(move |app| {
            setup_tray(app.handle(), initial_dnd)?;

            let start_minimized = std::env::args().any(|a| a == "--minimized");
            let window = WindowBuilder::new(app, MAIN_WINDOW_LABEL)
                .title("Combox")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 480.0)
                .visible(!start_minimized)
                .build()?;

            let sidebar = WebviewBuilder::new(SIDEBAR_LABEL, WebviewUrl::App("index.html".into()));
            let scale = window.scale_factor().unwrap_or(1.0);
            let inner = window.inner_size()?.to_logical::<f64>(scale);
            let initial_layout = normalize_layout(&config.layout);
            let initial_size = if start_expanded {
                LogicalSize::new(inner.width.max(1.0), inner.height.max(1.0))
            } else if initial_layout == "side" {
                LogicalSize::new(SIDEBAR_WIDTH, inner.height.max(1.0))
            } else {
                LogicalSize::new(inner.width.max(1.0), TOP_BAR_HEIGHT)
            };
            window.add_child(sidebar, LogicalPosition::new(0.0, 0.0), initial_size)?;

            for svc in config.services.iter().filter(|s| s.enabled) {
                let is_active = first_service.as_deref() == Some(svc.id.as_str());
                create_service_webview(app.handle(), &window, svc, is_active)?;
            }

            let app_for_events = app.handle().clone();
            let window_for_events = window.clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    sync_layout(&app_for_events);
                }
                WindowEvent::CloseRequested { api, .. } => {
                    // Hide to tray instead of exiting so services keep receiving messages.
                    api.prevent_close();
                    let _ = window_for_events.hide();
                }
                _ => {}
            });

            spawn_auto_hibernate_loop(app.handle().clone());
            spawn_calendar_dnd_loop(app.handle().clone());
            spawn_dnd_snooze_loop(app.handle().clone());

            let app_for_notif = app.handle().clone();
            let _ = app.notification().on_action(move |event| {
                let target_id = event.notification().and_then(|notif| {
                    app_for_notif
                        .state::<AppState>()
                        .notification_targets
                        .lock()
                        .ok()
                        .and_then(|map| map.get(&notif.id()).cloned())
                });

                let app_clone = app_for_notif.clone();
                tauri::async_runtime::spawn(async move {
                    show_main_window(&app_clone);
                    if let Some(svc_id) = target_id {
                        if perform_switch(&app_clone, &svc_id).is_ok() {
                            let _ = app_clone.emit_to(SIDEBAR_LABEL, "service-activated", svc_id);
                        }
                    }
                });
            });

            let app_for_links = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    if open_deep_link(&app_for_links, url.as_str(), None) {
                        break;
                    }
                }
            });

            for arg in std::env::args().skip(1) {
                if open_deep_link(app.handle(), &arg, None) {
                    break;
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao executar o Combox");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unread_counts_from_titles() {
        assert_eq!(parse_unread_count("(3) WhatsApp"), 3);
        assert_eq!(parse_unread_count("(99+) Telegram"), 99);
        assert_eq!(parse_unread_count("[12] Slack"), 12);
        assert_eq!(parse_unread_count("WhatsApp"), 0);
    }

    #[test]
    fn clamps_zoom_and_split_ratio() {
        assert_eq!(clamp_zoom(0.1), 0.5);
        assert_eq!(clamp_zoom(3.5), 2.0);
        assert_eq!(clamp_zoom(f64::NAN), 1.0);
        assert_eq!(clamp_split_ratio(0.1), 0.25);
        assert_eq!(clamp_split_ratio(0.9), 0.75);
        assert_eq!(clamp_split_ratio(f64::NAN), 0.5);
    }

    #[test]
    fn normalizes_language_and_layout() {
        assert_eq!(normalize_language("pt-BR"), "pt-BR");
        assert_eq!(normalize_language("es"), "es");
        assert_eq!(normalize_language("   "), "en");
        assert_eq!(normalize_language("bad/code"), "en");
        assert_eq!(normalize_layout("side"), "side");
        assert_eq!(normalize_layout("unknown"), "top");
    }

    #[test]
    fn checks_allowed_hosts_and_short_labels() {
        let hosts = vec!["whatsapp.com".to_string()];
        let allowed = tauri::Url::parse("https://web.whatsapp.com").unwrap();
        let blocked = tauri::Url::parse("https://evilwhatsapp.com").unwrap();
        assert!(is_allowed_url(&allowed, &hosts));
        assert!(!is_allowed_url(&blocked, &hosts));
        assert_eq!(default_short_label("Work Slack"), "WS");
        assert_eq!(default_short_label("   "), "AP");
    }
}
