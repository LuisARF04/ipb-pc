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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![guardar_archivo])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
