mod config;

use config::{load_or_create_config, service_data_dir, AppConfig, ServiceConfig};
use std::fs;
use std::sync::Mutex;
use tauri::{
    webview::WebviewBuilder, window::WindowBuilder, AppHandle, LogicalPosition, LogicalSize,
    Manager, State, WebviewUrl, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;

const SIDEBAR_WIDTH: f64 = 64.0;
const MAIN_WINDOW_LABEL: &str = "main";
const SIDEBAR_LABEL: &str = "sidebar";

struct AppState {
    config: AppConfig,
    active_service: Mutex<Option<String>>,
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

fn content_bounds(window: &tauri::Window) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or_default().to_logical::<f64>(scale);
    let width = (inner.width - SIDEBAR_WIDTH).max(1.0);
    let height = inner.height.max(1.0);
    (
        LogicalPosition::new(SIDEBAR_WIDTH, 0.0),
        LogicalSize::new(width, height),
    )
}

fn sync_layout(window: &tauri::Window, services: &[ServiceConfig]) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window.inner_size().unwrap_or_default().to_logical::<f64>(scale);

    if let Some(sidebar) = window.get_webview(SIDEBAR_LABEL) {
        let _ = sidebar.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = sidebar.set_size(LogicalSize::new(SIDEBAR_WIDTH, inner.height.max(1.0)));
    }

    let (pos, size) = content_bounds(window);
    for svc in services.iter().filter(|s| s.enabled) {
        if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
            let _ = wv.set_position(pos);
            let _ = wv.set_size(size);
        }
    }
}

fn create_service_webview(
    app: &AppHandle,
    window: &tauri::Window,
    service: &ServiceConfig,
    visible: bool,
) -> Result<(), String> {
    let data_dir = service_data_dir(&service.id);
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;

    let parsed_url: tauri::Url = service.url.parse().map_err(|e| format!("{e}"))?;
    let allowed_hosts = service.allowed_hosts.clone();
    let app_handle = app.clone();

    let mut builder = WebviewBuilder::new(service_label(&service.id), WebviewUrl::External(parsed_url))
        .data_directory(data_dir)
        .on_navigation(move |url| {
            let scheme = url.scheme();
            if scheme == "about" || scheme == "blob" || scheme == "data" {
                return true;
            }
            if is_allowed_url(url, &allowed_hosts) {
                return true;
            }
            let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
            false
        });

    if let Some(ua) = &service.user_agent {
        builder = builder.user_agent(ua);
    }

    let (pos, size) = content_bounds(window);
    let webview = window
        .add_child(builder, pos, size)
        .map_err(|e| e.to_string())?;

    if !visible {
        let _ = webview.hide();
    }

    Ok(())
}

#[tauri::command]
fn get_services(state: State<'_, AppState>) -> Vec<ServiceConfig> {
    state
        .config
        .services
        .iter()
        .filter(|s| s.enabled)
        .cloned()
        .collect()
}

#[tauri::command]
fn switch_service(app: AppHandle, state: State<'_, AppState>, service_id: String) -> Result<(), String> {
    let window = app
        .get_window(MAIN_WINDOW_LABEL)
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;

    let target = state
        .config
        .services
        .iter()
        .find(|s| s.id == service_id && s.enabled)
        .ok_or_else(|| format!("Serviço '{service_id}' não encontrado"))?
        .clone();

    for svc in state.config.services.iter().filter(|s| s.enabled) {
        if let Some(wv) = window.get_webview(&service_label(&svc.id)) {
            if svc.id == target.id {
                let _ = wv.show();
                let _ = wv.set_focus();
            } else {
                let _ = wv.hide();
            }
        }
    }

    if window.get_webview(&service_label(&target.id)).is_none() {
        create_service_webview(&app, &window, &target, true)?;
    }

    *state.active_service.lock().map_err(|e| e.to_string())? = Some(target.id);
    Ok(())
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = load_or_create_config();
    let first_service = config
        .services
        .iter()
        .find(|s| s.enabled)
        .map(|s| s.id.clone());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            config: config.clone(),
            active_service: Mutex::new(first_service.clone()),
        })
        .invoke_handler(tauri::generate_handler![
            get_services,
            switch_service,
            reload_service
        ])
        .setup(move |app| {
            let window = WindowBuilder::new(app, MAIN_WINDOW_LABEL)
                .title("Combox")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 480.0)
                .build()?;

            let sidebar = WebviewBuilder::new(SIDEBAR_LABEL, WebviewUrl::App("index.html".into()));
            let scale = window.scale_factor().unwrap_or(1.0);
            let inner = window.inner_size()?.to_logical::<f64>(scale);
            window.add_child(
                sidebar,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(SIDEBAR_WIDTH, inner.height.max(1.0)),
            )?;

            // Both WhatsApp and Telegram stay loaded so notifications arrive continuously.
            for svc in config.services.iter().filter(|s| s.enabled) {
                let is_active = first_service.as_deref() == Some(svc.id.as_str());
                create_service_webview(app.handle(), &window, svc, is_active)?;
            }

            let services_for_resize = config.services.clone();
            let window_for_resize = window.clone();
            window.on_window_event(move |event| {
                if matches!(event, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
                    sync_layout(&window_for_resize, &services_for_resize);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao executar o Combox");
}
