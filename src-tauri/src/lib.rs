use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// Abre el cuadro "Guardar como" de Windows y escribe el archivo (Excel o PDF)
/// en la carpeta que elija el usuario. Devuelve la ruta, o nada si canceló.
#[tauri::command]
async fn guardar_archivo(
    app: tauri::AppHandle,
    nombre: String,
    datos: Vec<u8>,
) -> Result<Option<String>, String> {
    let ext = nombre.rsplit('.').next().unwrap_or("").to_lowercase();
    let mut dialogo = app.dialog().file().set_file_name(&nombre);
    if ext == "xlsx" {
        dialogo = dialogo.add_filter("Excel", &["xlsx"]);
    } else if ext == "pdf" {
        dialogo = dialogo.add_filter("PDF", &["pdf"]);
    }
    match dialogo.blocking_save_file() {
        Some(ruta) => {
            let ruta = ruta.into_path().map_err(|e| e.to_string())?;
            std::fs::write(&ruta, datos).map_err(|e| e.to_string())?;
            Ok(Some(ruta.to_string_lossy().to_string()))
        }
        None => Ok(None),
    }
}

/* ---------- copias de seguridad en Documentos\Tienda\Copias de seguridad ---------- */
const COPIAS_POR_TIENDA: usize = 30;

#[derive(serde::Serialize)]
struct Copia {
    nombre: String,
    fecha: u64,
    tam: u64,
}

fn carpeta_copias(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let d = app
        .path()
        .document_dir()
        .map_err(|e| e.to_string())?
        .join("Tienda")
        .join("Copias de seguridad");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// Solo nombres simples de archivo .json, para no salir de la carpeta
fn nombre_ok(n: &str) -> bool {
    !n.is_empty()
        && n.ends_with(".json")
        && !n.contains(['/', '\\', ':'])
        && !n.contains("..")
}

fn copias_de(d: &std::path::Path, tienda: &str) -> Vec<Copia> {
    let marca = format!("-{}-", tienda);
    let mut v: Vec<Copia> = std::fs::read_dir(d)
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let nombre = e.file_name().to_string_lossy().to_string();
                    if !nombre.ends_with(".json") || !nombre.contains(&marca) {
                        return None;
                    }
                    let m = e.metadata().ok()?;
                    let fecha = m
                        .modified()
                        .ok()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()?
                        .as_millis() as u64;
                    Some(Copia { nombre, fecha, tam: m.len() })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.fecha.cmp(&a.fecha));
    v
}

/// Guarda una copia y borra las más viejas de esa tienda (se quedan las últimas 30)
#[tauri::command]
fn guardar_copia(app: tauri::AppHandle, tienda: String, nombre: String, contenido: String) -> Result<String, String> {
    if !nombre_ok(&nombre) || tienda.is_empty() || !tienda.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("nombre de copia no válido".into());
    }
    let d = carpeta_copias(&app)?;
    let ruta = d.join(&nombre);
    std::fs::write(&ruta, contenido).map_err(|e| e.to_string())?;
    for c in copias_de(&d, &tienda).iter().skip(COPIAS_POR_TIENDA) {
        let _ = std::fs::remove_file(d.join(&c.nombre));
    }
    Ok(ruta.to_string_lossy().to_string())
}

#[tauri::command]
fn listar_copias(app: tauri::AppHandle, tienda: String) -> Result<Vec<Copia>, String> {
    let d = carpeta_copias(&app)?;
    Ok(copias_de(&d, &tienda))
}

#[tauri::command]
fn leer_copia(app: tauri::AppHandle, nombre: String) -> Result<String, String> {
    if !nombre_ok(&nombre) {
        return Err("nombre de copia no válido".into());
    }
    std::fs::read_to_string(carpeta_copias(&app)?.join(nombre)).map_err(|e| e.to_string())
}

#[tauri::command]
fn abrir_carpeta_copias(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let d = carpeta_copias(&app)?;
    app.opener()
        .open_path(d.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Vuelve a mostrar la ventana (desde el icono junto al reloj o al abrir el programa otra vez)
fn mostrar(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // si ya está abierto (aunque sea junto al reloj), no se abre otro: se muestra el que hay
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| mostrar(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let abrir = MenuItem::with_id(app, "abrir", "Abrir Tienda", true, None::<&str>)?;
            let salir = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&abrir, &salir])?;
            let mut tray = TrayIconBuilder::with_id("principal")
                .tooltip("Tienda")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "abrir" => mostrar(app),
                    "salir" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        mostrar(tray.app_handle());
                    }
                });
            if let Some(icono) = app.default_window_icon() {
                tray = tray.icon(icono.clone());
            }
            tray.build(app)?;
            // la ventana arranca oculta y la página la muestra cuando ya está dibujada
            // (así no se ve un destello blanco); por si algo falla, se muestra igual a los 4 s
            let h0 = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(4));
                if let Some(w) = h0.get_webview_window("main") {
                    if !w.is_visible().unwrap_or(true) {
                        let _ = w.show();
                    }
                }
            });
            // cada 20 s avisa a la página que sincronice, aunque la ventana esté oculta
            let h = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(20));
                let _ = h.emit("tick", ());
            });
            Ok(())
        })
        // la X no cierra el programa: lo deja junto al reloj para seguir avisando de las ventas
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
                let _ = w.emit("oculta", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            guardar_archivo,
            guardar_copia,
            listar_copias,
            leer_copia,
            abrir_carpeta_copias
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
