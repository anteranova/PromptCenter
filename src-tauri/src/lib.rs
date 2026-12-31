use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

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
}

// ---------- Almacenamiento en archivos JSON ----------

fn carpeta(app: &AppHandle, nombre: &str) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo localizar la carpeta de datos: {e}"))?;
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

// ---------- Arranque ----------

pub fn run() {
    tauri::Builder::default()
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
        ])
        .run(tauri::generate_context!())
        .expect("error al arrancar PromptCenter");
}
