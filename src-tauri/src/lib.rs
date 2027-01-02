use promptcenter_logica::{
    apartar_corrupto, carpeta_efectiva, carpetas_anidadas, copiar_plan, deshacer_copias,
    guardar_version_historial, id_seguro, listar_versiones_historial, mover_a_papelera,
    parsear_ajustes, plan_mover, restaurar_de_papelera, texto_buscable, version_esquema, Ajustes,
    VERSION_ESQUEMA,
};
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

fn version_uno() -> u32 {
    1
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Prompt {
    /// Versión del formato JSON; sin campo en ficheros antiguos = 1.
    #[serde(default = "version_uno")]
    pub version: u32,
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
    #[serde(default = "version_uno")]
    pub version: u32,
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
    #[serde(default = "version_uno")]
    pub version: u32,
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

fn carpeta_ajustes(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo localizar la carpeta de datos: {e}"))
}

fn leer_ajustes(app: &AppHandle) -> Ajustes {
    carpeta_ajustes(app)
        .ok()
        .and_then(|base| fs::read_to_string(base.join("ajustes.json")).ok())
        .map(|texto| parsear_ajustes(&texto))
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
    Ok(carpeta_efectiva(&leer_ajustes(app), &carpeta_ajustes(app)?))
}

fn carpeta(app: &AppHandle, nombre: &str) -> Result<PathBuf, String> {
    let base = base_datos(app)?;
    let dir = base.join(nombre);
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    Ok(dir)
}

fn ahora_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ahora() -> String {
    ahora_secs().to_string()
}

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn nuevo_id() -> String {
    let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
    format!("{}-{n}", ahora())
}

fn leer<T: for<'de> Deserialize<'de>>(
    app: &AppHandle,
    carpeta_nombre: &str,
    id: &str,
) -> Result<T, String> {
    id_seguro(id)?;
    let ruta = carpeta(app, carpeta_nombre)?.join(format!("{id}.json"));
    let texto =
        fs::read_to_string(&ruta).map_err(|_| format!("No se encontró el elemento {id}"))?;
    serde_json::from_str(&texto).map_err(|e| format!("Archivo dañado ({id}): {e}"))
}

fn guardar<T: Serialize>(
    app: &AppHandle,
    carpeta_nombre: &str,
    id: &str,
    valor: &T,
) -> Result<(), String> {
    id_seguro(id)?;
    let ruta = carpeta(app, carpeta_nombre)?.join(format!("{id}.json"));
    let texto = serde_json::to_string_pretty(valor).map_err(|e| e.to_string())?;
    // Escritura atómica: primero a un temporal y luego renombrar,
    // para no dejar un archivo a medias si la app se cierra guardando.
    let temporal = ruta.with_extension("json.tmp");
    fs::write(&temporal, texto).map_err(|e| format!("No se pudo guardar: {e}"))?;
    fs::rename(&temporal, &ruta).map_err(|e| format!("No se pudo guardar: {e}"))
}

/// Borrar es mover a la papelera: devuelve el token para deshacer.
fn eliminar(app: &AppHandle, carpeta_nombre: &str, id: &str) -> Result<String, String> {
    mover_a_papelera(&base_datos(app)?, carpeta_nombre, id, ahora_secs())
}

#[derive(Serialize)]
pub struct ListaResultado {
    pub elementos: Vec<Resumen>,
    /// Ficheros que no parseaban y se apartaron como .corrupto en
    /// esta pasada, para que la interfaz avise en vez de esconderlos.
    pub corruptos: usize,
}

fn listar<T, F>(app: &AppHandle, carpeta_nombre: &str, resumen: F) -> Result<ListaResultado, String>
where
    T: for<'de> Deserialize<'de>,
    F: Fn(&T) -> Resumen,
{
    let dir = carpeta(app, carpeta_nombre)?;
    let mut lista = Vec::new();
    let mut corruptos = 0;
    let entradas = fs::read_dir(&dir).map_err(|e| e.to_string())?;
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let valor = fs::read_to_string(&ruta)
            .ok()
            .and_then(|texto| serde_json::from_str::<T>(&texto).ok());
        match valor {
            Some(valor) => lista.push(resumen(&valor)),
            None => {
                if apartar_corrupto(&ruta).is_some() {
                    corruptos += 1;
                }
            }
        }
    }
    lista.sort_by(|a, b| b.modificado.cmp(&a.modificado));
    Ok(ListaResultado {
        elementos: lista,
        corruptos,
    })
}

// ---------- Comandos: prompts ----------

#[tauri::command]
fn listar_prompts(app: AppHandle) -> Result<ListaResultado, String> {
    listar::<Prompt, _>(&app, "prompts", |p| Resumen {
        id: p.id.clone(),
        nombre: p.nombre.clone(),
        modificado: p.modificado.clone(),
        tags: p.tags.clone(),
        buscable: texto_buscable(
            p.secciones
                .iter()
                .map(|s| format!("{} {}", s.titulo, s.contenido)),
        ),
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
    prompt.version = VERSION_ESQUEMA;
    prompt.modificado = ahora();
    guardar(&app, "prompts", &prompt.id.clone(), &prompt)?;
    // Historial con freno: la lógica decide si toca copia (intervalo
    // y cambio real); un fallo aquí no debe romper el guardado.
    if let Ok(texto) = serde_json::to_string_pretty(&prompt) {
        if let Ok(base) = base_datos(&app) {
            let _ = guardar_version_historial(&base, &prompt.id, &texto, ahora_secs());
        }
    }
    Ok(prompt)
}

#[tauri::command]
fn eliminar_prompt(app: AppHandle, id: String) -> Result<String, String> {
    eliminar(&app, "prompts", &id)
}

// ---------- Comandos: plantillas ----------

#[tauri::command]
fn listar_plantillas(app: AppHandle) -> Result<ListaResultado, String> {
    listar::<Plantilla, _>(&app, "plantillas", |p| Resumen {
        id: p.id.clone(),
        nombre: p.nombre.clone(),
        modificado: p.modificado.clone(),
        tags: Vec::new(),
        buscable: texto_buscable(p.huecos.iter().map(|h| match h {
            HuecoSeccion::Vacio { titulo } => titulo.clone(),
            HuecoSeccion::Fijo { titulo, contenido } => format!("{titulo} {contenido}"),
            HuecoSeccion::Biblioteca { .. } => String::new(),
        })),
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
    plantilla.version = VERSION_ESQUEMA;
    plantilla.modificado = ahora();
    guardar(&app, "plantillas", &plantilla.id.clone(), &plantilla)?;
    Ok(plantilla)
}

#[tauri::command]
fn eliminar_plantilla(app: AppHandle, id: String) -> Result<String, String> {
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
                let seccion: SeccionBiblioteca =
                    leer(&app, "secciones", seccion_id).map_err(|_| {
                        "La plantilla referencia una sección de biblioteca que ya no existe"
                            .to_string()
                    })?;
                secciones.push(Seccion {
                    titulo: seccion.titulo,
                    contenido: seccion.contenido,
                });
            }
        }
    }
    let prompt = Prompt {
        version: VERSION_ESQUEMA,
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
fn listar_secciones(app: AppHandle) -> Result<ListaResultado, String> {
    listar::<SeccionBiblioteca, _>(&app, "secciones", |s| Resumen {
        id: s.id.clone(),
        nombre: s.nombre.clone(),
        modificado: s.modificado.clone(),
        tags: Vec::new(),
        buscable: texto_buscable([format!("{} {}", s.titulo, s.contenido)]),
    })
}

#[tauri::command]
fn leer_seccion(app: AppHandle, id: String) -> Result<SeccionBiblioteca, String> {
    leer(&app, "secciones", &id)
}

#[tauri::command]
fn guardar_seccion(
    app: AppHandle,
    mut seccion: SeccionBiblioteca,
) -> Result<SeccionBiblioteca, String> {
    if seccion.id.is_empty() {
        seccion.id = nuevo_id();
    }
    seccion.version = VERSION_ESQUEMA;
    seccion.modificado = ahora();
    guardar(&app, "secciones", &seccion.id.clone(), &seccion)?;
    Ok(seccion)
}

#[tauri::command]
fn eliminar_seccion(app: AppHandle, id: String) -> Result<String, String> {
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

// ---------- Papelera, historial, exportar/importar ----------

#[derive(Serialize)]
pub struct Restaurado {
    pub carpeta: String,
    pub id: String,
}

#[tauri::command]
fn restaurar_papelera(app: AppHandle, token: String) -> Result<Restaurado, String> {
    let (carpeta, id) = restaurar_de_papelera(&base_datos(&app)?, &token)?;
    Ok(Restaurado { carpeta, id })
}

#[tauri::command]
fn listar_historial(app: AppHandle, id: String) -> Result<Vec<String>, String> {
    id_seguro(&id)?;
    Ok(listar_versiones_historial(&base_datos(&app)?, &id)
        .into_iter()
        .map(|f| f.to_string())
        .collect())
}

/// Restaura una versión anterior como contenido actual. Antes se
/// fuerza una copia del estado actual en el historial (con fecha
/// propia) para que restaurar tampoco sea irreversible.
#[tauri::command]
fn restaurar_version(app: AppHandle, id: String, fecha: String) -> Result<Prompt, String> {
    id_seguro(&id)?;
    let fecha_num: u64 = fecha.parse().map_err(|_| "Versión no válida".to_string())?;
    let base = base_datos(&app)?;
    let ruta = base
        .join("historial")
        .join(&id)
        .join(format!("{fecha_num}.json"));
    let texto = fs::read_to_string(&ruta).map_err(|_| "Esa versión ya no existe".to_string())?;
    version_esquema(&texto)?;
    let mut prompt: Prompt =
        serde_json::from_str(&texto).map_err(|e| format!("Versión dañada: {e}"))?;
    if let Ok(actual) = leer::<Prompt>(&app, "prompts", &id) {
        if let Ok(texto_actual) = serde_json::to_string_pretty(&actual) {
            let dir = base.join("historial").join(&id);
            let _ = fs::create_dir_all(&dir);
            let _ = fs::write(dir.join(format!("{}.json", ahora_secs())), texto_actual);
        }
    }
    prompt.id = id;
    prompt.version = VERSION_ESQUEMA;
    prompt.modificado = ahora();
    guardar(&app, "prompts", &prompt.id.clone(), &prompt)?;
    Ok(prompt)
}

/// Exporta el prompt abierto a un JSON elegido por el usuario.
#[tauri::command]
async fn exportar_prompt(app: AppHandle, id: String) -> Result<bool, String> {
    let prompt: Prompt = leer(&app, "prompts", &id)?;
    let nombre_fichero = format!(
        "{}.json",
        prompt
            .nombre
            .chars()
            .map(
                |c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                    c
                } else {
                    '-'
                }
            )
            .collect::<String>()
            .trim()
    );
    let destino = app
        .dialog()
        .file()
        .set_file_name(&nombre_fichero)
        .add_filter("JSON", &["json"])
        .blocking_save_file();
    let Some(destino) = destino else {
        return Ok(false);
    };
    let ruta = destino
        .into_path()
        .map_err(|e| format!("Ruta no válida: {e}"))?;
    let texto = serde_json::to_string_pretty(&prompt).map_err(|e| e.to_string())?;
    fs::write(&ruta, texto).map_err(|e| format!("No se pudo exportar: {e}"))?;
    Ok(true)
}

/// Importa un prompt desde un JSON: valida formato y versión de
/// esquema, y entra como prompt nuevo con id nuevo.
#[tauri::command]
async fn importar_prompt(app: AppHandle) -> Result<Option<Prompt>, String> {
    let origen = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file();
    let Some(origen) = origen else {
        return Ok(None);
    };
    let ruta = origen
        .into_path()
        .map_err(|e| format!("Ruta no válida: {e}"))?;
    let texto =
        fs::read_to_string(&ruta).map_err(|e| format!("No se pudo leer el fichero: {e}"))?;
    version_esquema(&texto)?;
    let mut prompt: Prompt = serde_json::from_str(&texto)
        .map_err(|e| format!("El fichero no es un prompt de PromptCenter: {e}"))?;
    prompt.id = nuevo_id();
    prompt.version = VERSION_ESQUEMA;
    prompt.modificado = ahora();
    guardar(&app, "prompts", &prompt.id.clone(), &prompt)?;
    Ok(Some(prompt))
}

// ---------- Ajustes: carpeta de datos ----------

#[derive(Serialize)]
pub struct InfoAjustes {
    pub carpeta_datos: String,
    pub carpeta_por_defecto: String,
    pub elementos: usize,
}

/// Solo prompts/plantillas/secciones: papelera e historial viajan
/// al mover la carpeta, pero no cuentan como elementos.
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
    resultado
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir la carpeta: {e}"))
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
    if carpetas_anidadas(&origen, &destino) {
        return Err(
            "La carpeta nueva no puede estar dentro de la actual ni contenerla".to_string(),
        );
    }
    fs::create_dir_all(&destino)
        .map_err(|e| format!("No se pudo crear la carpeta {}: {e}", destino.display()))?;
    let mut copiados: Vec<(PathBuf, PathBuf)> = Vec::new();
    if mover {
        // Plan completo antes de copiar y copia verificada con
        // rollback: ver promptcenter-logica.
        let plan = plan_mover(&origen, &destino)?;
        copiados = copiar_plan(&plan)?;
    }
    let mut ajustes = leer_ajustes(&app);
    ajustes.carpeta_datos = if destino == carpeta_ajustes(&app)? {
        None
    } else {
        Some(destino.display().to_string())
    };
    if let Err(e) = guardar_ajustes(&app, &ajustes) {
        deshacer_copias(&copiados);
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
        // Instancia única: la segunda apertura trae al frente la
        // ventana existente en vez de crear otro proceso escribiendo
        // en la misma carpeta.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(ventana) = app.get_webview_window("main") {
                let _ = ventana.unminimize();
                let _ = ventana.show();
                let _ = ventana.set_focus();
            }
        }))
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
            restaurar_papelera,
            listar_historial,
            restaurar_version,
            exportar_prompt,
            importar_prompt,
        ])
        .run(tauri::generate_context!())
        .expect("error al arrancar PromptCenter");
}
