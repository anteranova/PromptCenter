use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

// ---------- Modelo de datos ----------

#[derive(Serialize, Deserialize, Clone)]
pub struct Seccion {
    pub titulo: String,
    pub contenido: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Prompt {
    pub id: String,
    pub nombre: String,
    pub secciones: Vec<Seccion>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub modificado: String,
}

/// Sección reutilizable de la biblioteca: se guarda una vez
/// y varias plantillas la referencian.
#[derive(Serialize, Deserialize, Clone)]
pub struct SeccionBiblioteca {
    pub id: String,
    pub nombre: String,
    pub titulo: String,
    pub contenido: String,
    pub modificado: String,
}

/// Un hueco de plantilla: vacío (para rellenar al usarla),
/// con contenido fijo propio, o referenciando la biblioteca.
#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum HuecoSeccion {
    Vacio { titulo: String },
    Fijo { titulo: String, contenido: String },
    Biblioteca { seccion_id: String },
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Plantilla {
    pub id: String,
    pub nombre: String,
    pub huecos: Vec<HuecoSeccion>,
    pub modificado: String,
}

#[derive(Serialize)]
pub struct Resumen {
    pub id: String,
    pub nombre: String,
    pub modificado: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Texto en minúsculas para buscar también dentro del contenido.
    #[serde(default)]
    pub buscable: String,
}

// ---------- Almacenamiento en archivos JSON ----------

#[derive(Serialize, Deserialize, Default)]
struct Ajustes {
    #[serde(default)]
    carpeta_datos: Option<String>,
}

fn carpeta_ajustes(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo localizar la carpeta de datos: {e}"))
}

fn leer_ajustes(app: &AppHandle) -> Ajustes {
    carpeta_ajustes(app)
        .ok()
        .and_then(|base| fs::read_to_string(base.join("ajustes.json")).ok())
        .and_then(|texto| serde_json::from_str(&texto).ok())
        .unwrap_or_default()
}

fn guardar_ajustes(app: &AppHandle, ajustes: &Ajustes) -> Result<(), String> {
    let base = carpeta_ajustes(app)?;
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let texto = serde_json::to_string_pretty(ajustes).map_err(|e| e.to_string())?;
    // Escritura atómica, igual que los datos: un ajustes.json a medias
    // haría que la app volviera a la carpeta por defecto sin avisar.
    let ruta = base.join("ajustes.json");
    let temporal = ruta.with_extension("json.tmp");
    fs::write(&temporal, texto).map_err(|e| e.to_string())?;
    fs::rename(&temporal, &ruta).map_err(|e| e.to_string())
}

/// Carpeta donde viven prompts/plantillas/secciones: la elegida en
/// Ajustes o, por defecto, la de datos de la aplicación.
fn base_datos(app: &AppHandle) -> Result<PathBuf, String> {
    match leer_ajustes(app).carpeta_datos {
        Some(ruta) if !ruta.trim().is_empty() => Ok(PathBuf::from(ruta)),
        _ => carpeta_ajustes(app),
    }
}

fn carpeta(app: &AppHandle, nombre: &str) -> Result<PathBuf, String> {
    let base = base_datos(app)?;
    let dir = base.join(nombre);
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    Ok(dir)
}

fn ahora() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    secs.to_string()
}

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn nuevo_id() -> String {
    let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
    format!("{}-{n}", ahora())
}

fn id_seguro(id: &str) -> Result<(), String> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Identificador no válido".to_string());
    }
    Ok(())
}

fn leer<T: for<'de> Deserialize<'de>>(app: &AppHandle, carpeta_nombre: &str, id: &str) -> Result<T, String> {
    id_seguro(id)?;
    let ruta = carpeta(app, carpeta_nombre)?.join(format!("{id}.json"));
    let texto = fs::read_to_string(&ruta)
        .map_err(|_| format!("No se encontró el elemento {id}"))?;
    serde_json::from_str(&texto).map_err(|e| format!("Archivo dañado ({id}): {e}"))
}

fn guardar<T: Serialize>(app: &AppHandle, carpeta_nombre: &str, id: &str, valor: &T) -> Result<(), String> {
    id_seguro(id)?;
    let ruta = carpeta(app, carpeta_nombre)?.join(format!("{id}.json"));
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    // Escritura atómica: primero a un temporal y luego renombrar,
    // para no dejar un archivo a medias si la app se cierra guardando.
    let temporal = ruta.with_extension("json.tmp");
    fs::write(&temporal, texto).map_err(|e| format!("No se pudo guardar: {e}"))?;
    fs::rename(&temporal, &ruta).map_err(|e| format!("No se pudo guardar: {e}"))
}

fn eliminar(app: &AppHandle, carpeta_nombre: &str, id: &str) -> Result<(), String> {
    id_seguro(id)?;
    let ruta = carpeta(app, carpeta_nombre)?.join(format!("{id}.json"));
    if ruta.exists() {
        fs::remove_file(&ruta).map_err(|e| format!("No se pudo eliminar: {e}"))?;
    }
    Ok(())
}

fn listar<T, F>(app: &AppHandle, carpeta_nombre: &str, resumen: F) -> Result<Vec<Resumen>, String>
where
    T: for<'de> Deserialize<'de>,
    F: Fn(&T) -> Resumen,
{
    let dir = carpeta(app, carpeta_nombre)?;
    let mut lista = Vec::new();
    let entradas = fs::read_dir(&dir).map_err(|e| e.to_string())?;
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(texto) = fs::read_to_string(&ruta) {
            if let Ok(valor) = serde_json::from_str::<T>(&texto) {
                lista.push(resumen(&valor));
            }
        }
    }
    lista.sort_by(|a, b| b.modificado.cmp(&a.modificado));
    Ok(lista)
}

// ---------- Comandos: prompts ----------

#[tauri::command]
fn listar_prompts(app: AppHandle) -> Result<Vec<Resumen>, String> {
    listar::<Prompt, _>(&app, "prompts", |p| Resumen {
        id: p.id.clone(),
        nombre: p.nombre.clone(),
        modificado: p.modificado.clone(),
        tags: p.tags.clone(),
        buscable: p
            .secciones
            .iter()
            .map(|s| format!("{} {}", s.titulo, s.contenido))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase(),
    })
}

#[tauri::command]
fn leer_prompt(app: AppHandle, id: String) -> Result<Prompt, String> {
    leer(&app, "prompts", &id)
}

#[tauri::command]
fn guardar_prompt(app: AppHandle, mut prompt: Prompt) -> Result<Prompt, String> {
    if prompt.id.is_empty() {
        prompt.id = nuevo_id();
    }
    prompt.modificado = ahora();
    guardar(&app, "prompts", &prompt.id.clone(), &prompt)?;
    Ok(prompt)
}

#[tauri::command]
fn eliminar_prompt(app: AppHandle, id: String) -> Result<(), String> {
    eliminar(&app, "prompts", &id)
}

// ---------- Comandos: plantillas ----------

#[tauri::command]
fn listar_plantillas(app: AppHandle) -> Result<Vec<Resumen>, String> {
    listar::<Plantilla, _>(&app, "plantillas", |p| Resumen {
        id: p.id.clone(),
        nombre: p.nombre.clone(),
        modificado: p.modificado.clone(),
        tags: Vec::new(),
        buscable: p
            .huecos
            .iter()
            .map(|h| match h {
                HuecoSeccion::Vacio { titulo } => titulo.clone(),
                HuecoSeccion::Fijo { titulo, contenido } => format!("{titulo} {contenido}"),
                HuecoSeccion::Biblioteca { .. } => String::new(),
            })
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase(),
    })
}

#[tauri::command]
fn leer_plantilla(app: AppHandle, id: String) -> Result<Plantilla, String> {
    leer(&app, "plantillas", &id)
}

#[tauri::command]
fn guardar_plantilla(app: AppHandle, mut plantilla: Plantilla) -> Result<Plantilla, String> {
    if plantilla.id.is_empty() {
        plantilla.id = nuevo_id();
    }
    plantilla.modificado = ahora();
    guardar(&app, "plantillas", &plantilla.id.clone(), &plantilla)?;
    Ok(plantilla)
}

#[tauri::command]
fn eliminar_plantilla(app: AppHandle, id: String) -> Result<(), String> {
    eliminar(&app, "plantillas", &id)
}

/// Materializa una plantilla en un prompt nuevo, resolviendo las
/// referencias a la biblioteca de secciones.
#[tauri::command]
fn crear_prompt_desde_plantilla(app: AppHandle, id: String) -> Result<Prompt, String> {
    let plantilla: Plantilla = leer(&app, "plantillas", &id)?;
    let mut secciones = Vec::new();
    for hueco in &plantilla.huecos {
        match hueco {
            HuecoSeccion::Vacio { titulo } => secciones.push(Seccion {
                titulo: titulo.clone(),
                contenido: String::new(),
            }),
            HuecoSeccion::Fijo { titulo, contenido } => secciones.push(Seccion {
                titulo: titulo.clone(),
                contenido: contenido.clone(),
            }),
            HuecoSeccion::Biblioteca { seccion_id } => {
                let seccion: SeccionBiblioteca = leer(&app, "secciones", seccion_id)
                    .map_err(|_| "La plantilla referencia una sección de biblioteca que ya no existe".to_string())?;
                secciones.push(Seccion {
                    titulo: seccion.titulo,
                    contenido: seccion.contenido,
                });
            }
        }
    }
    let prompt = Prompt {
        id: nuevo_id(),
        nombre: plantilla.nombre.clone(),
        secciones,
        tags: Vec::new(),
        modificado: ahora(),
    };
    guardar(&app, "prompts", &prompt.id.clone(), &prompt)?;
    Ok(prompt)
}

// ---------- Comandos: biblioteca de secciones ----------

#[tauri::command]
fn listar_secciones(app: AppHandle) -> Result<Vec<Resumen>, String> {
    listar::<SeccionBiblioteca, _>(&app, "secciones", |s| Resumen {
        id: s.id.clone(),
        nombre: s.nombre.clone(),
        modificado: s.modificado.clone(),
        tags: Vec::new(),
        buscable: format!("{} {}", s.titulo, s.contenido).to_lowercase(),
    })
}

#[tauri::command]
fn leer_seccion(app: AppHandle, id: String) -> Result<SeccionBiblioteca, String> {
    leer(&app, "secciones", &id)
}

#[tauri::command]
fn guardar_seccion(app: AppHandle, mut seccion: SeccionBiblioteca) -> Result<SeccionBiblioteca, String> {
    if seccion.id.is_empty() {
        seccion.id = nuevo_id();
    }
    seccion.modificado = ahora();
    guardar(&app, "secciones", &seccion.id.clone(), &seccion)?;
    Ok(seccion)
}

#[tauri::command]
fn eliminar_seccion(app: AppHandle, id: String) -> Result<(), String> {
    // No borrar una sección que alguna plantilla todavía referencia.
    let dir = carpeta(&app, "plantillas")?;
    if let Ok(entradas) = fs::read_dir(&dir) {
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(texto) = fs::read_to_string(&ruta) {
                if let Ok(plantilla) = serde_json::from_str::<Plantilla>(&texto) {
                    let usada = plantilla.huecos.iter().any(|h| {
                        matches!(h, HuecoSeccion::Biblioteca { seccion_id } if seccion_id == &id)
                    });
                    if usada {
                        return Err(format!(
                            "La sección está en uso en la plantilla «{}». Quítala de ahí antes de borrarla.",
                            plantilla.nombre
                        ));
                    }
                }
            }
        }
    }
    eliminar(&app, "secciones", &id)
}

// ---------- Ajustes: carpeta de datos ----------

#[derive(Serialize)]
pub struct InfoAjustes {
    pub carpeta_datos: String,
    pub carpeta_por_defecto: String,
    pub elementos: usize,
}

fn contar_elementos(base: &PathBuf) -> usize {
    ["prompts", "plantillas", "secciones"]
        .iter()
        .map(|nombre| {
            fs::read_dir(base.join(nombre))
                .map(|entradas| {
                    entradas
                        .flatten()
                        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json"))
                        .count()
                })
                .unwrap_or(0)
        })
        .sum()
}

#[tauri::command]
fn obtener_ajustes(app: AppHandle) -> Result<InfoAjustes, String> {
    let base = base_datos(&app)?;
    Ok(InfoAjustes {
        carpeta_datos: base.display().to_string(),
        carpeta_por_defecto: carpeta_ajustes(&app)?.display().to_string(),
        elementos: contar_elementos(&base),
    })
}

#[tauri::command]
fn abrir_carpeta_datos(app: AppHandle) -> Result<(), String> {
    let base = base_datos(&app)?;
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    let resultado = std::process::Command::new("explorer").arg(&base).spawn();
    #[cfg(target_os = "macos")]
    let resultado = std::process::Command::new("open").arg(&base).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let resultado = std::process::Command::new("xdg-open").arg(&base).spawn();
    resultado.map(|_| ()).map_err(|e| format!("No se pudo abrir la carpeta: {e}"))
}

/// Abre un enlace externo en el navegador. Solo se aceptan URLs de
/// GitHub: es el único destino que la interfaz necesita (releases).
#[tauri::command]
fn abrir_enlace(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/anteranova/PromptCenter") {
        return Err("Enlace no permitido".to_string());
    }
    #[cfg(target_os = "windows")]
    let resultado = std::process::Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn();
    #[cfg(target_os = "macos")]
    let resultado = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let resultado = std::process::Command::new("xdg-open").arg(&url).spawn();
    resultado.map(|_| ()).map_err(|e| e.to_string())
}

/// Selector de carpeta del sistema; devuelve la ruta elegida o None.
#[tauri::command]
async fn elegir_carpeta(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .map(|ruta| ruta.to_string())
}

/// Cambia la carpeta de datos. Si `mover` es true, mueve los JSON
/// existentes a la carpeta nueva en dos fases: primero se copia todo
/// (si algo falla o un fichero ya existe en destino, no se toca nada y
/// la carpeta sigue siendo la de origen) y solo tras guardar el ajuste
/// se borran los originales. Ruta vacía = volver a la carpeta por
/// defecto.
#[tauri::command]
fn cambiar_carpeta_datos(app: AppHandle, ruta: String, mover: bool) -> Result<InfoAjustes, String> {
    let origen = base_datos(&app)?;
    let destino = if ruta.trim().is_empty() {
        carpeta_ajustes(&app)?
    } else {
        PathBuf::from(ruta.trim())
    };
    if destino == origen {
        return obtener_ajustes(app);
    }
    // Ni la carpeta nueva dentro de la actual ni al revés: al mover,
    // los originales que se borran al final podrían ser las copias.
    if destino.starts_with(&origen) || origen.starts_with(&destino) {
        return Err(
            "La carpeta nueva no puede estar dentro de la actual ni contenerla".to_string(),
        );
    }
    fs::create_dir_all(&destino)
        .map_err(|e| format!("No se pudo crear la carpeta {}: {e}", destino.display()))?;
    let mut copiados: Vec<(PathBuf, PathBuf)> = Vec::new();
    if mover {
        // Plan completo antes de copiar: cualquier conflicto aborta
        // sin haber movido ni borrado nada.
        let mut plan: Vec<(PathBuf, PathBuf)> = Vec::new();
        for nombre in ["prompts", "plantillas", "secciones"] {
            let dir_origen = origen.join(nombre);
            let dir_destino = destino.join(nombre);
            fs::create_dir_all(&dir_destino).map_err(|e| e.to_string())?;
            if let Ok(entradas) = fs::read_dir(&dir_origen) {
                for entrada in entradas.flatten() {
                    let ruta_origen = entrada.path();
                    if ruta_origen.extension().and_then(|x| x.to_str()) != Some("json") {
                        continue;
                    }
                    let ruta_destino = dir_destino.join(entrada.file_name());
                    if ruta_destino.exists() {
                        return Err(format!(
                            "Ya existe {} en la carpeta nueva; no se ha movido nada",
                            ruta_destino.display()
                        ));
                    }
                    plan.push((ruta_origen, ruta_destino));
                }
            }
        }
        for (ruta_origen, ruta_destino) in &plan {
            // Copiar y verificar tamaño: fs::copy devuelve los bytes
            // escritos; si no coinciden con el original, la copia no
            // es íntegra y se trata como un fallo más.
            let resultado = fs::copy(ruta_origen, ruta_destino).and_then(|bytes| {
                let esperado = fs::metadata(ruta_origen)?.len();
                if bytes == esperado {
                    Ok(bytes)
                } else {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        format!("copia incompleta: {bytes} de {esperado} bytes"),
                    ))
                }
            });
            if let Err(e) = resultado {
                // Deshacer las copias ya hechas, incluida la parcial
                // de este fichero (disco lleno a mitad de copia): la
                // carpeta vigente sigue siendo la de origen, intacta,
                // y un reintento no choca con restos en destino.
                let _ = fs::remove_file(ruta_destino);
                for (_, copia) in &copiados {
                    let _ = fs::remove_file(copia);
                }
                return Err(format!("No se pudo mover {}: {e}", ruta_origen.display()));
            }
            copiados.push((ruta_origen.clone(), ruta_destino.clone()));
        }
    }
    let mut ajustes = leer_ajustes(&app);
    ajustes.carpeta_datos = if destino == carpeta_ajustes(&app)? {
        None
    } else {
        Some(destino.display().to_string())
    };
    if let Err(e) = guardar_ajustes(&app, &ajustes) {
        for (_, copia) in &copiados {
            let _ = fs::remove_file(copia);
        }
        return Err(e);
    }
    // El ajuste ya apunta a destino; borrar los originales es lo
    // último y un fallo aquí solo deja duplicados en la carpeta vieja.
    for (ruta_origen, _) in &copiados {
        let _ = fs::remove_file(ruta_origen);
    }
    obtener_ajustes(app)
}

// ---------- Arranque ----------

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            listar_prompts,
            leer_prompt,
            guardar_prompt,
            eliminar_prompt,
            listar_plantillas,
            leer_plantilla,
            guardar_plantilla,
            eliminar_plantilla,
            crear_prompt_desde_plantilla,
            listar_secciones,
            leer_seccion,
            guardar_seccion,
            eliminar_seccion,
            obtener_ajustes,
            abrir_carpeta_datos,
            elegir_carpeta,
            cambiar_carpeta_datos,
            abrir_enlace,
        ])
        .run(tauri::generate_context!())
        .expect("error al arrancar PromptCenter");
}
