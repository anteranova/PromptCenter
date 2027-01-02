//! Lógica pura de PromptCenter, separada de Tauri para poder
//! testearla sin ventana ni librerías gráficas: ajustes, el traslado
//! de la carpeta de datos y utilidades de texto e identificadores.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Subcarpetas de datos dentro de la carpeta elegida.
pub const CARPETAS_DATOS: [&str; 3] = ["prompts", "plantillas", "secciones"];

/// Papelera e historial también son datos del usuario: al mover la
/// carpeta de datos viajan con el resto (aunque no cuentan como
/// elementos en Ajustes).
pub const CARPETAS_AUXILIARES: [&str; 2] = ["papelera", "historial"];

/// Versión actual del formato JSON de prompts/plantillas/secciones.
/// Los ficheros sin campo `version` son la 1 implícita; al guardar se
/// escribe siempre la actual, que es la migración.
pub const VERSION_ESQUEMA: u32 = 2;

/// Versión de esquema declarada en un JSON: sin campo, 1; si declara
/// una mayor que la que esta versión de la app entiende, error claro
/// en vez de leerlo a medias.
pub fn version_esquema(texto: &str) -> Result<u32, String> {
    let valor: serde_json::Value =
        serde_json::from_str(texto).map_err(|e| format!("JSON no válido: {e}"))?;
    let version = valor.get("version").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
    if version > VERSION_ESQUEMA {
        return Err(format!(
            "El fichero usa la versión {version} del formato y esta versión de PromptCenter entiende hasta la {VERSION_ESQUEMA}. Actualiza la aplicación."
        ));
    }
    Ok(version)
}

// ---------- Ajustes ----------

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Ajustes {
    #[serde(default)]
    pub carpeta_datos: Option<String>,
}

/// Parsea ajustes.json; cualquier problema devuelve los ajustes por
/// defecto, igual que hacía la app: nunca impedir el arranque.
pub fn parsear_ajustes(texto: &str) -> Ajustes {
    serde_json::from_str(texto).unwrap_or_default()
}

/// Carpeta donde viven los datos: la elegida en Ajustes si hay una
/// válida, o la de datos de la aplicación por defecto.
pub fn carpeta_efectiva(ajustes: &Ajustes, por_defecto: &Path) -> PathBuf {
    match &ajustes.carpeta_datos {
        Some(ruta) if !ruta.trim().is_empty() => PathBuf::from(ruta),
        _ => por_defecto.to_path_buf(),
    }
}

// ---------- Mover la carpeta de datos ----------

/// Ni la carpeta nueva dentro de la actual ni al revés: al mover, los
/// originales que se borran al final podrían ser las copias.
pub fn carpetas_anidadas(origen: &Path, destino: &Path) -> bool {
    destino.starts_with(origen) || origen.starts_with(destino)
}

/// Plan completo de copia antes de copiar nada: pares
/// (origen, destino) de todos los JSON. Si un fichero ya existe en
/// destino, error sin haber movido ni borrado nada.
pub fn plan_mover(origen: &Path, destino: &Path) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let mut plan: Vec<(PathBuf, PathBuf)> = Vec::new();
    for nombre in CARPETAS_DATOS.iter().chain(CARPETAS_AUXILIARES.iter()) {
        let dir_origen = origen.join(nombre);
        let dir_destino = destino.join(nombre);
        fs::create_dir_all(&dir_destino).map_err(|e| e.to_string())?;
        recoger_json(&dir_origen, &dir_destino, &mut plan)?;
    }
    Ok(plan)
}

/// Recoge los JSON de una carpeta y sus subcarpetas (el historial
/// guarda una subcarpeta por prompt), conservando la ruta relativa.
/// Conflicto en destino: error sin haber movido nada.
fn recoger_json(
    dir_origen: &Path,
    dir_destino: &Path,
    plan: &mut Vec<(PathBuf, PathBuf)>,
) -> Result<(), String> {
    let entradas = match fs::read_dir(dir_origen) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entrada in entradas.flatten() {
        let ruta_origen = entrada.path();
        if ruta_origen.is_dir() {
            let sub_destino = dir_destino.join(entrada.file_name());
            fs::create_dir_all(&sub_destino).map_err(|e| e.to_string())?;
            recoger_json(&ruta_origen, &sub_destino, plan)?;
        } else if ruta_origen.extension().and_then(|x| x.to_str()) == Some("json") {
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
    Ok(())
}

/// Copia todo el plan verificando el tamaño de cada copia contra su
/// original. Si algo falla (disco lleno incluido), deshace las copias
/// ya hechas y la parcial del fichero que falló: el origen queda
/// intacto y un reintento no choca con restos en destino.
pub fn copiar_plan(plan: &[(PathBuf, PathBuf)]) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let mut copiados: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (ruta_origen, ruta_destino) in plan {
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
            let _ = fs::remove_file(ruta_destino);
            deshacer_copias(&copiados);
            return Err(format!("No se pudo mover {}: {e}", ruta_origen.display()));
        }
        copiados.push((ruta_origen.clone(), ruta_destino.clone()));
    }
    Ok(copiados)
}

/// Borra las copias hechas en destino (rollback). Nunca toca origen.
pub fn deshacer_copias(copiados: &[(PathBuf, PathBuf)]) {
    for (_, copia) in copiados {
        let _ = fs::remove_file(copia);
    }
}

// ---------- Utilidades ----------

/// Minúsculas y sin acentos, para que «configuracion» encuentre
/// «configuración». Cubre el latín habitual y los tonos griegos; la
/// ñ se conserva, porque en español es otra letra.
pub fn normalizar_texto(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
            'ñ' => 'ñ',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
            'ý' | 'ÿ' => 'y',
            'ά' => 'α',
            'έ' => 'ε',
            'ή' => 'η',
            'ί' | 'ϊ' | 'ΐ' => 'ι',
            'ό' => 'ο',
            'ύ' | 'ϋ' | 'ΰ' => 'υ',
            'ώ' => 'ω',
            otro => otro,
        })
        .collect()
}

/// Texto normalizado para buscar también dentro del contenido.
pub fn texto_buscable(partes: impl IntoIterator<Item = String>) -> String {
    normalizar_texto(&partes.into_iter().collect::<Vec<_>>().join(" "))
}

/// Los ids vienen de la interfaz y acaban en rutas de fichero: solo
/// alfanuméricos, guion y guion bajo, nada de separadores ni puntos.
pub fn id_seguro(id: &str) -> Result<(), String> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Identificador no válido".to_string());
    }
    Ok(())
}

// ---------- Papelera ----------

/// Mueve un elemento a `papelera/` en vez de borrarlo. El nombre
/// guarda tipo, fecha e id (`prompts-1735689600-1735680000-0.json`)
/// para poder restaurarlo y para recuperarlo a mano. Devuelve el
/// nombre en papelera, que es el token para deshacer.
pub fn mover_a_papelera(
    base: &Path,
    carpeta: &str,
    id: &str,
    ahora: u64,
) -> Result<String, String> {
    id_seguro(id)?;
    if !CARPETAS_DATOS.contains(&carpeta) {
        return Err("Carpeta no válida".to_string());
    }
    let origen = base.join(carpeta).join(format!("{id}.json"));
    if !origen.exists() {
        return Ok(String::new());
    }
    let papelera = base.join("papelera");
    fs::create_dir_all(&papelera).map_err(|e| e.to_string())?;
    let mut nombre = format!("{carpeta}-{ahora}-{id}.json");
    let mut destino = papelera.join(&nombre);
    let mut n = 1;
    while destino.exists() {
        nombre = format!("{carpeta}-{ahora}-{id}-{n}.json");
        destino = papelera.join(&nombre);
        n += 1;
    }
    fs::rename(&origen, &destino).map_err(|e| format!("No se pudo eliminar: {e}"))?;
    Ok(nombre)
}

/// Deshace un borrado: devuelve el fichero de la papelera a su
/// carpeta con su id original. Si ya existe uno con ese id, error
/// sin tocar nada.
pub fn restaurar_de_papelera(base: &Path, nombre: &str) -> Result<(String, String), String> {
    if nombre.contains('/') || nombre.contains('\\') || !nombre.ends_with(".json") {
        return Err("Elemento de papelera no válido".to_string());
    }
    let sin_ext = nombre.trim_end_matches(".json");
    let mut partes = sin_ext.splitn(3, '-');
    let carpeta = partes.next().unwrap_or("");
    let _fecha = partes.next().ok_or("Elemento de papelera no válido")?;
    let resto = partes.next().ok_or("Elemento de papelera no válido")?;
    if !CARPETAS_DATOS.contains(&carpeta) {
        return Err("Elemento de papelera no válido".to_string());
    }
    // El id puede llevar un sufijo -N anti-colisión al final; el id
    // real es el que declara el propio JSON.
    let origen = base.join("papelera").join(nombre);
    let texto = fs::read_to_string(&origen)
        .map_err(|_| "Ese elemento ya no está en la papelera".to_string())?;
    let valor: serde_json::Value =
        serde_json::from_str(&texto).map_err(|e| format!("Archivo dañado: {e}"))?;
    let id = valor
        .get("id")
        .and_then(|v| v.as_str())
        .filter(|id| !id.is_empty())
        .unwrap_or(resto)
        .to_string();
    id_seguro(&id)?;
    let destino = base.join(carpeta).join(format!("{id}.json"));
    if destino.exists() {
        return Err("Ya existe un elemento con ese identificador".to_string());
    }
    fs::create_dir_all(base.join(carpeta)).map_err(|e| e.to_string())?;
    fs::rename(&origen, &destino).map_err(|e| e.to_string())?;
    Ok((carpeta.to_string(), id))
}

// ---------- JSON corrupto ----------

/// Aparta un fichero que no parsea renombrándolo a `.corrupto`
/// (con sufijo si ya había otro), para que no desaparezca en
/// silencio ni bloquee la lista. Devuelve la ruta apartada.
pub fn apartar_corrupto(ruta: &Path) -> Option<PathBuf> {
    let mut destino = ruta.with_extension("json.corrupto");
    let mut n = 1;
    while destino.exists() {
        destino = ruta.with_extension(format!("json.corrupto-{n}"));
        n += 1;
    }
    fs::rename(ruta, &destino).ok().map(|_| destino)
}

// ---------- Historial de versiones ----------

/// Máximo de versiones guardadas por prompt y segundos mínimos
/// entre versiones: el autoguardado no debe disparar el tamaño.
pub const HISTORIAL_MAX: usize = 20;
pub const HISTORIAL_INTERVALO_SECS: u64 = 60;

/// Guarda una copia fechada del prompt en `historial/<id>/` si ha
/// pasado el intervalo desde la última y el contenido difiere de
/// ella; poda a las últimas HISTORIAL_MAX. Devuelve si guardó.
pub fn guardar_version_historial(
    base: &Path,
    id: &str,
    contenido: &str,
    ahora: u64,
) -> Result<bool, String> {
    id_seguro(id)?;
    let dir = base.join("historial").join(id);
    let versiones = listar_versiones_historial(base, id);
    if let Some(ultima) = versiones.first() {
        if ahora.saturating_sub(*ultima) < HISTORIAL_INTERVALO_SECS {
            return Ok(false);
        }
        let anterior = fs::read_to_string(dir.join(format!("{ultima}.json"))).unwrap_or_default();
        if mismo_contenido_prompt(&anterior, contenido) {
            return Ok(false);
        }
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(format!("{ahora}.json")), contenido).map_err(|e| e.to_string())?;
    let mut todas = listar_versiones_historial(base, id);
    while todas.len() > HISTORIAL_MAX {
        let vieja = todas.pop().unwrap();
        let _ = fs::remove_file(dir.join(format!("{vieja}.json")));
    }
    Ok(true)
}

/// Fechas (segundos) de las versiones de un prompt, recientes primero.
pub fn listar_versiones_historial(base: &Path, id: &str) -> Vec<u64> {
    if id_seguro(id).is_err() {
        return Vec::new();
    }
    let dir = base.join("historial").join(id);
    let mut fechas: Vec<u64> = fs::read_dir(&dir)
        .map(|entradas| {
            entradas
                .flatten()
                .filter_map(|e| {
                    e.path()
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .and_then(|s| s.parse::<u64>().ok())
                })
                .collect()
        })
        .unwrap_or_default();
    fechas.sort_unstable_by(|a, b| b.cmp(a));
    fechas
}

/// ¿Dos JSON de prompt tienen el mismo contenido útil? Ignora
/// `modificado` y `version`, que cambian en cada guardado.
pub fn mismo_contenido_prompt(a: &str, b: &str) -> bool {
    fn limpiar(texto: &str) -> Option<serde_json::Value> {
        let mut valor: serde_json::Value = serde_json::from_str(texto).ok()?;
        if let Some(obj) = valor.as_object_mut() {
            obj.remove("modificado");
            obj.remove("version");
        }
        Some(valor)
    }
    match (limpiar(a), limpiar(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    /// Carpeta temporal única por test, sin dependencias.
    fn temporal(nombre: &str) -> PathBuf {
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "promptcenter-test-{}-{nombre}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn escribir(ruta: &Path, contenido: &str) {
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, contenido).unwrap();
    }

    #[test]
    fn ajustes_validos_se_parsean() {
        let a = parsear_ajustes(r#"{"carpeta_datos":"D:\\Mis prompts"}"#);
        assert_eq!(a.carpeta_datos.as_deref(), Some("D:\\Mis prompts"));
    }

    #[test]
    fn ajustes_rotos_o_vacios_dan_defecto() {
        assert_eq!(parsear_ajustes("no es json"), Ajustes::default());
        assert_eq!(parsear_ajustes("{}"), Ajustes::default());
        assert_eq!(parsear_ajustes(""), Ajustes::default());
    }

    #[test]
    fn carpeta_efectiva_usa_la_elegida_o_la_defecto() {
        let defecto = Path::new("/datos/app");
        let con = Ajustes {
            carpeta_datos: Some("/datos/mios".into()),
        };
        assert_eq!(
            carpeta_efectiva(&con, defecto),
            PathBuf::from("/datos/mios")
        );
        let vacia = Ajustes {
            carpeta_datos: Some("   ".into()),
        };
        assert_eq!(carpeta_efectiva(&vacia, defecto), defecto);
        assert_eq!(carpeta_efectiva(&Ajustes::default(), defecto), defecto);
    }

    #[test]
    fn carpetas_anidadas_en_ambos_sentidos() {
        let a = Path::new("/datos");
        assert!(carpetas_anidadas(a, Path::new("/datos/nueva")));
        assert!(carpetas_anidadas(Path::new("/datos/nueva"), a));
        assert!(carpetas_anidadas(a, a));
        assert!(!carpetas_anidadas(a, Path::new("/otros")));
        // Prefijo de texto que no es carpeta padre: no cuenta.
        assert!(!carpetas_anidadas(a, Path::new("/datos2")));
    }

    #[test]
    fn plan_recoge_solo_json_de_las_tres_carpetas() {
        let origen = temporal("plan-origen");
        let destino = temporal("plan-destino");
        escribir(&origen.join("prompts/uno.json"), "{}");
        escribir(&origen.join("plantillas/dos.json"), "{}");
        escribir(&origen.join("secciones/tres.json"), "{}");
        escribir(&origen.join("prompts/notas.txt"), "ignorar");
        escribir(&origen.join("ajustes.json"), "{}");
        let plan = plan_mover(&origen, &destino).unwrap();
        assert_eq!(plan.len(), 3);
        assert!(plan
            .iter()
            .all(|(o, d)| o.extension().unwrap() == "json" && d.starts_with(&destino)));
    }

    #[test]
    fn plan_con_conflicto_aborta_sin_tocar_nada() {
        let origen = temporal("conflicto-origen");
        let destino = temporal("conflicto-destino");
        escribir(&origen.join("prompts/uno.json"), "original");
        escribir(&destino.join("prompts/uno.json"), "ya estaba");
        let error = plan_mover(&origen, &destino).unwrap_err();
        assert!(error.contains("no se ha movido nada"));
        assert_eq!(
            fs::read_to_string(origen.join("prompts/uno.json")).unwrap(),
            "original"
        );
        assert_eq!(
            fs::read_to_string(destino.join("prompts/uno.json")).unwrap(),
            "ya estaba"
        );
    }

    #[test]
    fn copiar_plan_copia_integro_y_no_borra_origen() {
        let origen = temporal("copia-origen");
        let destino = temporal("copia-destino");
        escribir(&origen.join("prompts/uno.json"), "{\"nombre\":\"Ünïcödé\"}");
        escribir(&origen.join("secciones/dos.json"), "{}");
        let plan = plan_mover(&origen, &destino).unwrap();
        let copiados = copiar_plan(&plan).unwrap();
        assert_eq!(copiados.len(), 2);
        for (o, d) in &copiados {
            assert_eq!(fs::read(o).unwrap(), fs::read(d).unwrap());
            assert!(o.exists(), "el origen no se borra al copiar");
        }
    }

    #[test]
    fn copiar_plan_con_fallo_desahace_y_deja_origen_intacto() {
        let origen = temporal("fallo-origen");
        let destino = temporal("fallo-destino");
        escribir(&origen.join("prompts/bueno.json"), "{}");
        // Segundo destino imposible: su carpeta padre es un fichero.
        escribir(&destino.join("bloqueo"), "soy un fichero");
        let plan = vec![
            (
                origen.join("prompts/bueno.json"),
                destino.join("prompts/bueno.json"),
            ),
            (
                origen.join("prompts/bueno.json"),
                destino.join("bloqueo/malo.json"),
            ),
        ];
        fs::create_dir_all(destino.join("prompts")).unwrap();
        assert!(copiar_plan(&plan).is_err());
        assert!(!destino.join("prompts/bueno.json").exists(), "rollback");
        assert!(origen.join("prompts/bueno.json").exists(), "origen intacto");
    }

    #[test]
    fn deshacer_copias_solo_borra_destino() {
        let origen = temporal("deshacer-origen");
        let destino = temporal("deshacer-destino");
        escribir(&origen.join("prompts/uno.json"), "{}");
        let plan = plan_mover(&origen, &destino).unwrap();
        let copiados = copiar_plan(&plan).unwrap();
        deshacer_copias(&copiados);
        assert!(!destino.join("prompts/uno.json").exists());
        assert!(origen.join("prompts/uno.json").exists());
    }

    #[test]
    fn texto_buscable_une_y_pasa_a_minusculas() {
        let t = texto_buscable(["Título".to_string(), "CONTENIDO Ü".to_string()]);
        assert_eq!(t, "titulo contenido u");
        assert_eq!(texto_buscable(Vec::<String>::new()), "");
    }

    #[test]
    fn id_seguro_rechaza_rutas() {
        assert!(id_seguro("abc-123_X").is_ok());
        for malo in ["", "../fuera", "a/b", "a\\b", "a.json", "con espacio", "ñ"] {
            assert!(id_seguro(malo).is_err(), "{malo}");
        }
    }
    #[test]
    fn normalizar_quita_acentos_y_conserva_la_ene() {
        assert_eq!(normalizar_texto("Configuración"), "configuracion");
        assert_eq!(normalizar_texto("NIÑO ÜMLÄUT"), "niño umlaut");
        assert_eq!(normalizar_texto("Ρύθμιση"), "ρυθμιση");
    }

    #[test]
    fn version_esquema_sin_campo_es_uno_y_futura_es_error() {
        assert_eq!(version_esquema("{}").unwrap(), 1);
        assert_eq!(version_esquema(r#"{"version":2}"#).unwrap(), 2);
        assert!(version_esquema(r#"{"version":99}"#).is_err());
        assert!(version_esquema("no json").is_err());
    }

    #[test]
    fn papelera_mueve_y_restaura_con_su_id() {
        let base = temporal("papelera");
        escribir(
            &base.join("prompts/123-0.json"),
            r#"{"id":"123-0","nombre":"Hola"}"#,
        );
        let token = mover_a_papelera(&base, "prompts", "123-0", 999).unwrap();
        assert_eq!(token, "prompts-999-123-0.json");
        assert!(!base.join("prompts/123-0.json").exists());
        assert!(base.join("papelera").join(&token).exists());
        let (carpeta, id) = restaurar_de_papelera(&base, &token).unwrap();
        assert_eq!((carpeta.as_str(), id.as_str()), ("prompts", "123-0"));
        assert!(base.join("prompts/123-0.json").exists());
    }

    #[test]
    fn papelera_no_sobrescribe_y_rechaza_rutas() {
        let base = temporal("papelera-conflicto");
        escribir(&base.join("prompts/1-0.json"), r#"{"id":"1-0"}"#);
        let token = mover_a_papelera(&base, "prompts", "1-0", 10).unwrap();
        escribir(
            &base.join("prompts/1-0.json"),
            r#"{"id":"1-0","nuevo":true}"#,
        );
        assert!(restaurar_de_papelera(&base, &token).is_err());
        assert!(base.join("papelera").join(&token).exists());
        assert!(restaurar_de_papelera(&base, "../fuera.json").is_err());
        assert!(mover_a_papelera(&base, "otra", "1-0", 10).is_err());
    }

    #[test]
    fn apartar_corrupto_renombra_sin_perder() {
        let base = temporal("corrupto");
        let ruta = base.join("prompts/malo.json");
        escribir(&ruta, "{roto");
        let apartado = apartar_corrupto(&ruta).unwrap();
        assert!(!ruta.exists());
        assert_eq!(fs::read_to_string(&apartado).unwrap(), "{roto");
        // Segundo corrupto con el mismo nombre: sufijo, no sobrescribe.
        escribir(&ruta, "{roto2");
        let apartado2 = apartar_corrupto(&ruta).unwrap();
        assert_ne!(apartado, apartado2);
        assert_eq!(fs::read_to_string(&apartado).unwrap(), "{roto");
    }

    #[test]
    fn historial_respeta_intervalo_contenido_y_limite() {
        let base = temporal("historial");
        let v1 = r#"{"id":"1-0","nombre":"A","modificado":"100"}"#;
        assert!(guardar_version_historial(&base, "1-0", v1, 1000).unwrap());
        // Dentro del intervalo no guarda aunque cambie.
        let v2 = r#"{"id":"1-0","nombre":"B","modificado":"101"}"#;
        assert!(!guardar_version_historial(&base, "1-0", v2, 1030).unwrap());
        // Pasado el intervalo, mismo contenido útil no guarda.
        let v1b = r#"{"id":"1-0","nombre":"A","modificado":"200","version":2}"#;
        assert!(!guardar_version_historial(&base, "1-0", v1b, 2000).unwrap());
        // Cambio real pasado el intervalo sí.
        assert!(guardar_version_historial(&base, "1-0", v2, 2100).unwrap());
        assert_eq!(listar_versiones_historial(&base, "1-0"), vec![2100, 1000]);
        // Límite: nunca más de HISTORIAL_MAX.
        for i in 0..30u64 {
            let contenido = format!(r#"{{"id":"1-0","nombre":"N{i}"}}"#);
            guardar_version_historial(&base, "1-0", &contenido, 3000 + i * 61).unwrap();
        }
        assert_eq!(
            listar_versiones_historial(&base, "1-0").len(),
            HISTORIAL_MAX
        );
    }

    #[test]
    fn plan_incluye_papelera_e_historial_anidado() {
        let origen = temporal("plan-aux-origen");
        let destino = temporal("plan-aux-destino");
        escribir(&origen.join("prompts/uno.json"), "{}");
        escribir(&origen.join("papelera/prompts-9-uno.json"), "{}");
        escribir(&origen.join("historial/uno/100.json"), "{}");
        let plan = plan_mover(&origen, &destino).unwrap();
        assert_eq!(plan.len(), 3);
        assert!(plan
            .iter()
            .any(|(_, d)| d.ends_with("historial/uno/100.json")));
        assert!(plan
            .iter()
            .any(|(_, d)| d.ends_with("papelera/prompts-9-uno.json")));
    }
}
