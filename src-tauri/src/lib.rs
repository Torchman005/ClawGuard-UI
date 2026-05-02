use serde::Serialize;
use specta::Type;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, Emitter,
};
use std::time::Duration;
use chrono::Utc;

#[derive(Serialize, Type, Clone)]
pub struct SystemStatus {
    guard_active: bool,
    alerts_count: u32,
    cpu_usage: f32,
    memory_mb: f32,
    total_file_changes: u32,
    network_blocks: u32,
}

#[derive(Serialize, Type, Clone)]
pub struct Alert {
    id: String,
    level: String,
    message: String,
    timestamp: String,
    process_name: String,
}

#[derive(Serialize, Type)]
pub struct WhitelistEntry {
    path: String,
    hash: Option<String>,
    added_at: String,
}

#[derive(Serialize, Type)]
pub struct LogEntry {
    level: String,
    timestamp: String,
    message: String,
    source: String,
}

#[derive(Serialize, Type)]
pub struct SuccessResponse {
    success: bool,
}

#[tauri::command]
#[specta::specta]
fn get_system_status() -> SystemStatus {
    SystemStatus {
        guard_active: true,
        alerts_count: 42,
        cpu_usage: 12.5,
        memory_mb: 28.3,
        total_file_changes: 1520,
        network_blocks: 42,
    }
}

#[tauri::command]
#[specta::specta]
fn get_alerts() -> Vec<Alert> {
    vec![
        Alert {
            id: "1".into(),
            level: "warning".into(),
            message: "Suspicious file modification detected".into(),
            timestamp: "2026-05-02T10:00:00Z".into(),
            process_name: "unknown.exe".into(),
        },
        Alert {
            id: "2".into(),
            level: "critical".into(),
            message: "Unauthorized registry access blocked".into(),
            timestamp: "2026-05-02T11:30:00Z".into(),
            process_name: "regedit.exe".into(),
        },
        Alert {
            id: "3".into(),
            level: "info".into(),
            message: "New device connected".into(),
            timestamp: "2026-05-02T11:45:00Z".into(),
            process_name: "system".into(),
        },
    ]
}

#[tauri::command]
#[specta::specta]
fn get_whitelist() -> Vec<WhitelistEntry> {
    vec![
        WhitelistEntry {
            path: "C:\\Windows\\notepad.exe".into(),
            hash: Some("abcd1234".into()),
            added_at: "2025-01-01".into(),
        }
    ]
}

#[tauri::command]
#[specta::specta]
fn add_whitelist(path: String, hash: Option<String>) -> Result<SuccessResponse, String> {
    println!("Added to whitelist: {} - {:?}", path, hash);
    Ok(SuccessResponse { success: true })
}

#[tauri::command]
#[specta::specta]
fn remove_whitelist(path: String) -> Result<SuccessResponse, String> {
    println!("Removed from whitelist: {}", path);
    Ok(SuccessResponse { success: true })
}

#[tauri::command]
#[specta::specta]
fn toggle_guard() -> Result<bool, String> {
    println!("Toggled guard status");
    // Return mock new status (toggled)
    Ok(false)
}

#[tauri::command]
#[specta::specta]
fn get_logs() -> Vec<LogEntry> {
    let mut logs = Vec::new();
    for i in 1..=10 {
        logs.push(LogEntry {
            level: if i % 3 == 0 { "Warning".into() } else { "Info".into() },
            timestamp: format!("2026-05-02T12:0{}:00Z", i % 10),
            message: format!("Simulated log message #{}", i),
            source: "System".into(),
        });
    }
    logs
}

#[tauri::command]
#[specta::specta]
fn clear_logs() -> Result<SuccessResponse, String> {
    println!("Logs cleared");
    Ok(SuccessResponse { success: true })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri_specta::Builder::<tauri::Wry>::new()
        .commands(tauri_specta::collect_commands![
            get_system_status,
            get_alerts,
            get_whitelist,
            add_whitelist,
            remove_whitelist,
            toggle_guard,
            get_logs,
            clear_logs
        ]);

    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default(),
            "../src/lib/bindings.ts",
        )
        .expect("Failed to export typescript bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);

            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut count = 0;
                loop {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    count += 1;
                    
                    let level = if count % 5 == 0 { "critical" } else { "warning" };
                    let alert = Alert {
                        id: format!("live-alert-{}", count),
                        level: level.into(),
                        message: format!("Suspicious behavior detected (ID: {})", count),
                        timestamp: Utc::now().to_rfc3339(),
                        process_name: "unknown.exe".into(),
                    };
                    
                    if let Err(e) = app_handle.emit("new-alert", &alert) {
                        eprintln!("Failed to emit new-alert: {}", e);
                    }
                }
            });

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
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
