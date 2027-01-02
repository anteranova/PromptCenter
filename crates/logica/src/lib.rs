//! Lógica pura de PromptCenter, separada de Tauri para poder
//! testearla sin ventana ni librerías gráficas: ajustes, el traslado
//! de la carpeta de datos y utilidades de texto e identificadores.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Subcarpetas de datos dentro de la carpeta elegida.
pub const CARPETAS_DATOS: [&str; 3] = ["prompts", "plantillas", "secciones"];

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
    for nombre in CARPETAS_DATOS {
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
    Ok(plan)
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

/// Texto en minúsculas para buscar también dentro del contenido.
pub fn texto_buscable(partes: impl IntoIterator<Item = String>) -> String {
    partes
        .into_iter()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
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
        assert_eq!(t, "título contenido ü");
        assert_eq!(texto_buscable(Vec::<String>::new()), "");
    }

    #[test]
    fn id_seguro_rechaza_rutas() {
        assert!(id_seguro("abc-123_X").is_ok());
        for malo in ["", "../fuera", "a/b", "a\\b", "a.json", "con espacio", "ñ"] {
            assert!(id_seguro(malo).is_err(), "{malo}");
        }
    }
}
