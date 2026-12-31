# PromptCenter

Organizador de prompts de escritorio para Windows. En lugar de guardar
prompts como bloques de texto sueltos en notas y chats, PromptCenter los
construye **por secciones**: Contexto, Tarea, Límites, Formato de
salida, Criterio de hecho… cada una en su tarjeta, reordenable
arrastrando, y al terminar copias el prompt completo listo para pegar
en cualquier IA.

## Por qué existe

Las herramientas que había organizaban prompts por categorías
(PromptsWallet) o componían con snippets dentro de un producto cerrado
con límites en su versión gratuita (Prompttu). Ninguna, siendo abierta
y local, componía prompts por secciones con plantillas de estructura y
una biblioteca de secciones reutilizables. PromptCenter es esa
herramienta, pensada para el uso diario de quien dirige agentes de IA:
el contexto se escribe una vez, los límites habituales viven en la
biblioteca y cada tarea nueva parte de una plantilla en lugar de una
página en blanco.

Es un proyecto de [dsco.es](https://dsco.es).

## Cómo se usa

La ventana tiene tres zonas: barra de menú clásica arriba, lista a la
izquierda y editor a la derecha.

- **Prompts**: crea un prompt, añade las secciones que necesites,
  escribe dentro de cada una y reordénalas arrastrando desde el asa.
  El botón de copiar (arriba a la derecha, con tooltip) monta el
  prompt completo como texto con los títulos de sección y lo deja en
  el portapapeles. Todo se guarda automáticamente al escribir.
- **Plantillas**: una plantilla guarda solo la **estructura** de
  secciones. Cada hueco puede ir vacío (para rellenar al usarla), con
  contenido fijo que llega ya escrito, o referenciando una sección de
  la biblioteca. Desde un prompt, el botón «Usar como plantilla» crea
  la plantilla decidiendo sección a sección qué contenido se conserva.
  Desde una plantilla, un clic crea un prompt nuevo con ella.
- **Biblioteca de secciones**: secciones reutilizables con nombre
  propio —tus límites habituales, tu bloque de skills, tu «sin que
  modifiques nada»—. Se guardan una vez y varias plantillas las
  referencian: si editas la sección, el cambio se refleja en todas las
  plantillas que la usan.

Atajos: `Ctrl+N` crea un elemento nuevo en la vista actual,
`Ctrl+Mayús+C` copia el prompt abierto.

La interfaz está traducida a español, inglés, alemán, italiano,
portugués, griego y noruego; se cambia desde el menú **Idioma** de la
barra superior y la elección se recuerda.

## Dónde guarda los datos

Todo es local y offline: sin cuentas, sin nube, sin telemetría. Cada
prompt, plantilla y sección de biblioteca es un archivo JSON en la
carpeta de datos de la aplicación (`prompts/`, `plantillas/` y
`secciones/`), así que puedes copiarlos, respaldarlos o versionarlos
en Git. El frontend nunca toca el disco: el backend en Rust expone los
comandos de listar, leer, guardar y eliminar para las tres entidades.

## Descargar

Cada compilación en GitHub Actions genera dos artefactos para Windows:

- **PromptCenter-portable**: el `.exe` portable, sin instalar nada.
- **PromptCenter-instalador**: instalador NSIS para el usuario actual.

Los encuentras en la pestaña *Actions* del repositorio, en la última
ejecución de «Compilar para Windows».

## Compilar desde el código

Requisitos: [Rust](https://rustup.rs), [Node.js](https://nodejs.org)
y, en Windows, las herramientas de compilación de C++ de Visual Studio
con el SDK de Windows (lo que pide Tauri). Los iconos se generan con
Python y Pillow.

```powershell
pip install Pillow
python scripts/generar-iconos.py
npm install
npx tauri build
```

El ejecutable portable queda en
`src-tauri/target/release/promptcenter.exe` y el instalador en
`src-tauri/target/release/bundle/nsis/`.

Para desarrollar con recarga en caliente:

```powershell
npx tauri dev
```

La interfaz es HTML, CSS y JavaScript sin framework ni paso de
compilación (`src/`); el backend es Rust con Tauri 2
(`src-tauri/src/lib.rs`).

## Licencia

MIT.
