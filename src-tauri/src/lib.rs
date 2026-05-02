use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

#[derive(Serialize)]
pub struct SystemStatus {
    guard_active: bool,
    alerts_count: u32,
    cpu_usage: f32,
    memory_mb: u32,
    total_file_changes: u32,
    network_blocks: u32,
}

#[derive(Serialize)]
pub struct Alert {
    id: String,
    level: String,
    message: String,
    timestamp: String,
}

#[derive(Serialize)]
pub struct WhitelistEntry {
    path: String,
    hash: Option<String>,
    added_at: String,
}

#[derive(Serialize)]
pub struct LogEntry {
    level: String,
    timestamp: String,
    message: String,
    source: String,
}

#[tauri::command]
fn get_system_status() -> SystemStatus {
    SystemStatus {
        guard_active: true,
        alerts_count: 3,
        cpu_usage: 15.2,
        memory_mb: 2048,
        total_file_changes: 1520,
        network_blocks: 42,
    }
}

#[tauri::command]
fn get_alerts() -> Vec<Alert> {
    vec![
        Alert {
            id: "1".into(),
            level: "warning".into(),
            message: "Suspicious file modification detected".into(),
            timestamp: "2026-05-02T10:00:00Z".into(),
        },
        Alert {
            id: "2".into(),
            level: "critical".into(),
            message: "Unauthorized registry access blocked".into(),
            timestamp: "2026-05-02T11:30:00Z".into(),
        },
    ]
}

#[tauri::command]
fn get_whitelist() -> Vec<WhitelistEntry> {
    vec![
        WhitelistEntry {
            path: "C:\\Program Files\\SafeApp\\app.exe".into(),
            hash: Some("a1b2c3d4e5f6".into()),
            added_at: "2026-05-01T08:00:00Z".into(),
        }
    ]
}

#[tauri::command]
fn add_whitelist(path: String, hash: Option<String>) -> Result<String, String> {
    println!("Added to whitelist: {} - {:?}", path, hash);
    Ok("Success".into())
}

#[tauri::command]
fn remove_whitelist(path: String) -> Result<String, String> {
    println!("Removed from whitelist: {}", path);
    Ok("Success".into())
}

#[tauri::command]
fn toggle_guard() -> Result<bool, String> {
    println!("Toggled guard status");
    // Return mock new status
    Ok(true)
}

#[tauri::command]
fn get_logs() -> Vec<LogEntry> {
    vec![
        LogEntry {
            level: "Info".into(),
            timestamp: "2026-05-02T12:00:00Z".into(),
            message: "System initialized successfully.".into(),
            source: "System".into(),
        },
        LogEntry {
            level: "Warning".into(),
            timestamp: "2026-05-02T12:05:00Z".into(),
            message: "Blocked unknown process execution.".into(),
            source: "unknown.exe".into(),
        },
    ]
}

#[tauri::command]
fn clear_logs() -> Result<(), String> {
    println!("Logs cleared");
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let quit_i = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Open Window", true, None::<&str>)?;
            let alerts_i = MenuItem::with_id(app, "alerts", "Recent Alerts: 3", false, None::<&str>)?;
            let menu = Menu::with_items(app, &[&alerts_i, &show_i, &quit_i])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } => {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            get_alerts,
            get_whitelist,
            add_whitelist,
            remove_whitelist,
            toggle_guard,
            get_logs,
            clear_logs
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
