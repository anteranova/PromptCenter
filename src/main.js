const invoke = window.__TAURI__.core.invoke;

const $ = (sel) => document.querySelector(sel);

let vista = "prompts"; // prompts | plantillas | secciones
let lista = [];
let abierto = null; // { tipo, datos }
let biblioteca = []; // resúmenes de secciones de biblioteca
let temporizadorGuardado = null;

const COMANDOS = {
  prompts: { listar: "listar_prompts", leer: "leer_prompt", guardar: "guardar_prompt", eliminar: "eliminar_prompt" },
  plantillas: { listar: "listar_plantillas", leer: "leer_plantilla", guardar: "guardar_plantilla", eliminar: "eliminar_plantilla" },
  secciones: { listar: "listar_secciones", leer: "leer_seccion", guardar: "guardar_seccion", eliminar: "eliminar_seccion" },
};

function estado(texto) {
  $("#estado-texto").textContent = texto;
}

function fechaLegible(segundos) {
  const n = Number(segundos);
  if (!n) return "";
  return new Date(n * 1000).toLocaleString("es-ES", {
    day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit",
  });
}

async function cargarBiblioteca() {
  biblioteca = await invoke("listar_secciones");
}

async function cargarLista() {
  lista = await invoke(COMANDOS[vista].listar);
  pintarLista();
}

function pintarLista() {
  const filtro = $("#buscador").value.trim().toLowerCase();
  const ul = $("#lista");
  ul.innerHTML = "";
  for (const item of lista) {
    if (filtro && !item.nombre.toLowerCase().includes(filtro)) continue;
    const li = document.createElement("li");
    if (abierto && abierto.tipo === vista && abierto.datos.id === item.id) li.className = "activo";
    li.textContent = item.nombre || "(sin nombre)";
    const fecha = document.createElement("span");
    fecha.className = "fecha";
    fecha.textContent = fechaLegible(item.modificado);
    li.appendChild(fecha);
    li.onclick = () => abrir(vista, item.id);
    ul.appendChild(li);
  }
  $("#estado-derecha").textContent = `${lista.length} elementos`;
}

async function abrir(tipo, id) {
  const datos = await invoke(COMANDOS[tipo].leer, { id });
  abierto = { tipo, datos };
  pintarEditor();
  pintarLista();
}

function nuevoDatos(tipo) {
  if (tipo === "prompts") {
    return {
      id: "", nombre: "Nuevo prompt", modificado: "",
      secciones: [
        { titulo: "Contexto", contenido: "" },
        { titulo: "Tarea", contenido: "" },
        { titulo: "Límites", contenido: "" },
        { titulo: "Formato de salida", contenido: "" },
        { titulo: "Criterio de hecho", contenido: "" },
      ],
    };
  }
  if (tipo === "plantillas") {
    return {
      id: "", nombre: "Nueva plantilla", modificado: "",
      huecos: [
        { tipo: "vacio", titulo: "Contexto" },
        { tipo: "vacio", titulo: "Tarea" },
        { tipo: "vacio", titulo: "Límites" },
      ],
    };
  }
  return { id: "", nombre: "Nueva sección", titulo: "Límites", contenido: "", modificado: "" };
}

async function crearNuevo(tipo) {
  vista = tipo;
  actualizarPestanas();
  const datos = await invoke(COMANDOS[tipo].guardar, { [claveDatos(tipo)]: nuevoDatos(tipo) });
  abierto = { tipo, datos };
  if (tipo === "secciones") await cargarBiblioteca();
  await cargarLista();
  pintarEditor();
  $("#nombre").select();
}

function claveDatos(tipo) {
  return { prompts: "prompt", plantillas: "plantilla", secciones: "seccion" }[tipo];
}

function programarGuardado() {
  estado("Editando…");
  clearTimeout(temporizadorGuardado);
  temporizadorGuardado = setTimeout(guardarAbierto, 600);
}

async function guardarAbierto() {
  if (!abierto) return;
  try {
    const guardado = await invoke(COMANDOS[abierto.tipo].guardar, {
      [claveDatos(abierto.tipo)]: abierto.datos,
    });
    abierto.datos.id = guardado.id;
    abierto.datos.modificado = guardado.modificado;
    estado("Guardado automáticamente");
    if (abierto.tipo === "secciones") await cargarBiblioteca();
    if (abierto.tipo === vista) await cargarLista();
  } catch (e) {
    estado(`Error al guardar: ${e}`);
  }
}

function subtitulo() {
  if (!abierto) return "";
  const fecha = abierto.datos.modificado ? ` · Última edición: ${fechaLegible(abierto.datos.modificado)}` : "";
  if (abierto.tipo === "prompts") return `Prompt · ${abierto.datos.secciones.length} secciones${fecha}`;
  if (abierto.tipo === "plantillas") return `Plantilla · ${abierto.datos.huecos.length} huecos${fecha}`;
  return `Sección de biblioteca${fecha}`;
}

function pintarEditor() {
  const hay = !!abierto;
  $("#vacio").hidden = hay;
  $("#contenido").hidden = !hay;
  if (!hay) return;

  $("#nombre").value = abierto.datos.nombre;
  $("#subtitulo").textContent = subtitulo();
  $("#btn-plantilla").style.display = abierto.tipo === "prompts" ? "" : "none";
  $("#btn-copiar").style.display = abierto.tipo === "secciones" ? "none" : "";
  $("#btn-copiar").title = abierto.tipo === "plantillas" ? "Crear prompt desde esta plantilla y copiarlo" : "Copiar prompt";
  $("#anadir").style.display = abierto.tipo === "secciones" ? "none" : "";

  const contenedor = $("#secciones");
  contenedor.innerHTML = "";

  if (abierto.tipo === "prompts") {
    abierto.datos.secciones.forEach((seccion, i) => {
      contenedor.appendChild(tarjetaSeccion({
        titulo: seccion.titulo,
        contenido: seccion.contenido,
        alCambiarTitulo: (v) => { seccion.titulo = v; programarGuardado(); },
        alCambiarContenido: (v) => { seccion.contenido = v; programarGuardado(); },
        alBorrar: () => { abierto.datos.secciones.splice(i, 1); pintarEditor(); programarGuardado(); },
        indice: i,
        alMover: (desde, hasta) => mover(abierto.datos.secciones, desde, hasta),
      }));
    });
  } else if (abierto.tipo === "plantillas") {
    abierto.datos.huecos.forEach((hueco, i) => {
      contenedor.appendChild(tarjetaHueco(hueco, i));
    });
  } else {
    const s = abierto.datos;
    contenedor.appendChild(tarjetaSeccion({
      titulo: s.titulo,
      contenido: s.contenido,
      alCambiarTitulo: (v) => { s.titulo = v; programarGuardado(); },
      alCambiarContenido: (v) => { s.contenido = v; programarGuardado(); },
      alBorrar: null,
      indice: 0,
      alMover: null,
    }));
  }
}

function mover(arr, desde, hasta) {
  const [item] = arr.splice(desde, 1);
  arr.splice(hasta, 0, item);
  pintarEditor();
  programarGuardado();
}

function tarjetaBase(indice, alMover) {
  const tarjeta = document.createElement("section");
  tarjeta.className = "seccion";
  const asa = document.createElement("div");
  asa.className = "asa";
  asa.textContent = "⠿";
  asa.title = "Arrastra para reordenar";
  tarjeta.appendChild(asa);
  const cuerpo = document.createElement("div");
  cuerpo.className = "seccion-cuerpo";
  tarjeta.appendChild(cuerpo);

  if (alMover) {
    asa.draggable = true;
    asa.addEventListener("dragstart", (e) => {
      e.dataTransfer.setData("text/plain", String(indice));
      tarjeta.classList.add("arrastrando");
    });
    asa.addEventListener("dragend", () => tarjeta.classList.remove("arrastrando"));
    tarjeta.addEventListener("dragover", (e) => { e.preventDefault(); tarjeta.classList.add("destino"); });
    tarjeta.addEventListener("dragleave", () => tarjeta.classList.remove("destino"));
    tarjeta.addEventListener("drop", (e) => {
      e.preventDefault();
      tarjeta.classList.remove("destino");
      const desde = Number(e.dataTransfer.getData("text/plain"));
      if (!Number.isNaN(desde) && desde !== indice) alMover(desde, indice);
    });
  }
  return { tarjeta, cuerpo };
}

function tarjetaSeccion({ titulo, contenido, alCambiarTitulo, alCambiarContenido, alBorrar, indice, alMover }) {
  const { tarjeta, cuerpo } = tarjetaBase(indice, alMover);
  const cabecera = document.createElement("div");
  cabecera.className = "seccion-cabecera";
  const inputTitulo = document.createElement("input");
  inputTitulo.className = "seccion-titulo";
  inputTitulo.value = titulo;
  inputTitulo.placeholder = "Título de la sección";
  inputTitulo.oninput = () => alCambiarTitulo(inputTitulo.value);
  cabecera.appendChild(inputTitulo);
  if (alBorrar) {
    const borrar = document.createElement("button");
    borrar.className = "seccion-borrar";
    borrar.textContent = "✕";
    borrar.title = "Eliminar sección";
    borrar.onclick = alBorrar;
    cabecera.appendChild(borrar);
  }
  cuerpo.appendChild(cabecera);
  const area = document.createElement("textarea");
  area.value = contenido;
  area.placeholder = "Escribe aquí el contenido de la sección…";
  area.oninput = () => alCambiarContenido(area.value);
  cuerpo.appendChild(area);
  return tarjeta;
}

function tarjetaHueco(hueco, i) {
  const { tarjeta, cuerpo } = tarjetaBase(i, (desde, hasta) => mover(abierto.datos.huecos, desde, hasta));
  const cabecera = document.createElement("div");
  cabecera.className = "seccion-cabecera";

  const inputTitulo = document.createElement("input");
  inputTitulo.className = "seccion-titulo";
  inputTitulo.placeholder = "Título de la sección";
  if (hueco.tipo !== "biblioteca") {
    inputTitulo.value = hueco.titulo;
    inputTitulo.oninput = () => { hueco.titulo = inputTitulo.value; programarGuardado(); };
  } else {
    const ref = biblioteca.find((b) => b.id === hueco.seccion_id);
    inputTitulo.value = ref ? ref.nombre : "(sección eliminada)";
    inputTitulo.disabled = true;
  }
  cabecera.appendChild(inputTitulo);

  const selector = document.createElement("select");
  selector.className = "seccion-tipo";
  selector.title = "Tipo de hueco";
  for (const [valor, texto] of [["vacio", "Vacío"], ["fijo", "Contenido fijo"], ["biblioteca", "De la biblioteca"]]) {
    const op = document.createElement("option");
    op.value = valor;
    op.textContent = texto;
    selector.appendChild(op);
  }
  selector.value = hueco.tipo;
  selector.onchange = () => {
    const tituloActual = hueco.titulo || "Sección";
    if (selector.value === "vacio") abierto.datos.huecos[i] = { tipo: "vacio", titulo: tituloActual };
    else if (selector.value === "fijo") abierto.datos.huecos[i] = { tipo: "fijo", titulo: tituloActual, contenido: hueco.contenido || "" };
    else {
      if (!biblioteca.length) {
        estado("La biblioteca está vacía: crea primero una sección reutilizable");
        selector.value = hueco.tipo;
        return;
      }
      abierto.datos.huecos[i] = { tipo: "biblioteca", seccion_id: biblioteca[0].id };
    }
    pintarEditor();
    programarGuardado();
  };
  cabecera.appendChild(selector);

  if (hueco.tipo === "biblioteca") {
    const selectorSeccion = document.createElement("select");
    selectorSeccion.className = "seccion-tipo";
    selectorSeccion.title = "Sección de la biblioteca";
    for (const b of biblioteca) {
      const op = document.createElement("option");
      op.value = b.id;
      op.textContent = b.nombre;
      selectorSeccion.appendChild(op);
    }
    selectorSeccion.value = hueco.seccion_id;
    selectorSeccion.onchange = () => { hueco.seccion_id = selectorSeccion.value; pintarEditor(); programarGuardado(); };
    cabecera.appendChild(selectorSeccion);
  }

  const borrar = document.createElement("button");
  borrar.className = "seccion-borrar";
  borrar.textContent = "✕";
  borrar.title = "Eliminar hueco";
  borrar.onclick = () => { abierto.datos.huecos.splice(i, 1); pintarEditor(); programarGuardado(); };
  cabecera.appendChild(borrar);
  cuerpo.appendChild(cabecera);

  const area = document.createElement("textarea");
  if (hueco.tipo === "fijo") {
    area.value = hueco.contenido;
    area.placeholder = "Contenido que llegará ya escrito al usar la plantilla…";
    area.oninput = () => { hueco.contenido = area.value; programarGuardado(); };
  } else if (hueco.tipo === "vacio") {
    area.value = "";
    area.disabled = true;
    area.placeholder = "Hueco vacío: se rellenará al crear un prompt desde la plantilla.";
  } else {
    area.value = "";
    area.disabled = true;
    area.placeholder = "El contenido viene de la biblioteca de secciones.";
  }
  cuerpo.appendChild(area);
  return tarjeta;
}

// ---------- Acciones ----------

function textoPrompt(prompt) {
  return prompt.secciones
    .filter((s) => s.contenido.trim() !== "")
    .map((s) => `## ${s.titulo}\n\n${s.contenido.trim()}`)
    .join("\n\n");
}

async function copiarAbierto() {
  if (!abierto) return;
  if (abierto.tipo === "plantillas") {
    await crearDesdePlantilla(true);
    return;
  }
  if (abierto.tipo !== "prompts") return;
  await navigator.clipboard.writeText(textoPrompt(abierto.datos));
  estado("Prompt copiado al portapapeles");
}

async function crearDesdePlantilla(copiarDespues) {
  if (!abierto || abierto.tipo !== "plantillas") {
    estado("Abre primero una plantilla");
    return;
  }
  await guardarAbierto();
  const prompt = await invoke("crear_prompt_desde_plantilla", { id: abierto.datos.id });
  vista = "prompts";
  actualizarPestanas();
  abierto = { tipo: "prompts", datos: prompt };
  await cargarLista();
  pintarEditor();
  if (copiarDespues) {
    await navigator.clipboard.writeText(textoPrompt(prompt));
    estado("Prompt creado desde la plantilla y copiado");
  } else {
    estado("Prompt creado desde la plantilla");
  }
}

function mostrarModal(titulo, construirCuerpo, alAceptar) {
  $("#modal-titulo").textContent = titulo;
  const cuerpo = $("#modal-cuerpo");
  cuerpo.innerHTML = "";
  construirCuerpo(cuerpo);
  $("#modal-fondo").hidden = false;
  $("#modal-cancelar").onclick = () => { $("#modal-fondo").hidden = true; };
  $("#modal-aceptar").onclick = async () => {
    $("#modal-fondo").hidden = true;
    await alAceptar();
  };
}

function usarComoPlantilla() {
  if (!abierto || abierto.tipo !== "prompts") {
    estado("Abre primero un prompt");
    return;
  }
  const prompt = abierto.datos;
  const guardarContenido = prompt.secciones.map(() => true);
  mostrarModal("Usar como plantilla", (cuerpo) => {
    const intro = document.createElement("p");
    intro.textContent = "La plantilla guardará la estructura de secciones. Marca cuáles conservan su contenido como fijo; el resto quedará vacío para rellenar.";
    cuerpo.appendChild(intro);
    const etiqueta = document.createElement("label");
    etiqueta.textContent = "Nombre de la plantilla";
    cuerpo.appendChild(etiqueta);
    const input = document.createElement("input");
    input.type = "text";
    input.id = "modal-nombre-plantilla";
    input.value = prompt.nombre;
    cuerpo.appendChild(input);
    prompt.secciones.forEach((seccion, i) => {
      const fila = document.createElement("label");
      fila.className = "fila-check";
      const check = document.createElement("input");
      check.type = "checkbox";
      check.checked = guardarContenido[i];
      check.onchange = () => { guardarContenido[i] = check.checked; };
      fila.appendChild(check);
      fila.appendChild(document.createTextNode(`Guardar el contenido de «${seccion.titulo}» como fijo`));
      cuerpo.appendChild(fila);
    });
  }, async () => {
    const nombre = $("#modal-nombre-plantilla").value.trim() || prompt.nombre;
    const plantilla = {
      id: "",
      nombre,
      modificado: "",
      huecos: prompt.secciones.map((seccion, i) =>
        guardarContenido[i] && seccion.contenido.trim() !== ""
          ? { tipo: "fijo", titulo: seccion.titulo, contenido: seccion.contenido }
          : { tipo: "vacio", titulo: seccion.titulo }
      ),
    };
    const guardada = await invoke("guardar_plantilla", { plantilla });
    vista = "plantillas";
    actualizarPestanas();
    abierto = { tipo: "plantillas", datos: guardada };
    await cargarLista();
    pintarEditor();
    estado("Plantilla creada desde el prompt");
  });
}

function anadirDesdeBiblioteca() {
  if (!abierto) return;
  if (!biblioteca.length) {
    estado("La biblioteca está vacía: crea primero una sección reutilizable");
    return;
  }
  mostrarModal("Añadir desde la biblioteca", (cuerpo) => {
    const etiqueta = document.createElement("label");
    etiqueta.textContent = "Sección reutilizable";
    cuerpo.appendChild(etiqueta);
    const selector = document.createElement("select");
    selector.id = "modal-seccion-biblioteca";
    for (const b of biblioteca) {
      const op = document.createElement("option");
      op.value = b.id;
      op.textContent = b.nombre;
      selector.appendChild(op);
    }
    cuerpo.appendChild(selector);
  }, async () => {
    const id = $("#modal-seccion-biblioteca").value;
    if (abierto.tipo === "plantillas") {
      abierto.datos.huecos.push({ tipo: "biblioteca", seccion_id: id });
      pintarEditor();
      programarGuardado();
    } else if (abierto.tipo === "prompts") {
      const seccion = await invoke("leer_seccion", { id });
      abierto.datos.secciones.push({ titulo: seccion.titulo, contenido: seccion.contenido });
      pintarEditor();
      programarGuardado();
    }
  });
}

async function eliminarAbierto() {
  if (!abierto) return;
  const nombre = abierto.datos.nombre;
  mostrarModal("Eliminar", (cuerpo) => {
    const p = document.createElement("p");
    p.textContent = `¿Eliminar «${nombre}»? Esta acción no se puede deshacer.`;
    cuerpo.appendChild(p);
  }, async () => {
    try {
      await invoke(COMANDOS[abierto.tipo].eliminar, { id: abierto.datos.id });
      if (abierto.tipo === "secciones") await cargarBiblioteca();
      abierto = null;
      pintarEditor();
      await cargarLista();
      estado("Eliminado");
    } catch (e) {
      estado(String(e));
    }
  });
}

function acercaDe() {
  mostrarModal("Acerca de PromptCenter", (cuerpo) => {
    const p = document.createElement("p");
    p.textContent = "PromptCenter organiza tus prompts por secciones, con plantillas de estructura y una biblioteca de secciones reutilizables. Todo se guarda en archivos JSON en tu equipo, sin cuentas ni nube. Proyecto de dsco.es.";
    cuerpo.appendChild(p);
  }, async () => {});
}

// ---------- Menú y eventos ----------

function actualizarPestanas() {
  document.querySelectorAll("#pestanas button").forEach((b) => {
    b.classList.toggle("activa", b.dataset.vista === vista);
  });
}

async function cambiarVista(nueva) {
  vista = nueva;
  actualizarPestanas();
  await cargarLista();
}

document.querySelectorAll("#pestanas button").forEach((b) => {
  b.onclick = () => cambiarVista(b.dataset.vista);
});

$("#buscador").oninput = pintarLista;
$("#nuevo").onclick = () => crearNuevo(vista);
$("#nombre").oninput = () => {
  if (!abierto) return;
  abierto.datos.nombre = $("#nombre").value;
  programarGuardado();
};
$("#btn-copiar").onclick = copiarAbierto;
$("#btn-plantilla").onclick = usarComoPlantilla;
$("#btn-anadir").onclick = () => {
  if (!abierto) return;
  if (abierto.tipo === "prompts") abierto.datos.secciones.push({ titulo: "Nueva sección", contenido: "" });
  else if (abierto.tipo === "plantillas") abierto.datos.huecos.push({ tipo: "vacio", titulo: "Nueva sección" });
  pintarEditor();
  programarGuardado();
};
$("#btn-anadir-biblioteca").onclick = anadirDesdeBiblioteca;

document.querySelectorAll(".menu-item").forEach((item) => {
  item.addEventListener("click", (e) => {
    const yaAbierto = item.classList.contains("abierto");
    document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
    if (!yaAbierto && e.target === item) item.classList.add("abierto");
  });
  item.addEventListener("mouseenter", () => {
    if (document.querySelector(".menu-item.abierto")) {
      document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
      item.classList.add("abierto");
    }
  });
});

document.addEventListener("click", (e) => {
  if (!e.target.closest(".menu-item")) {
    document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
  }
});

const ACCIONES = {
  "nuevo-prompt": () => crearNuevo("prompts"),
  "nueva-plantilla": () => crearNuevo("plantillas"),
  "nueva-seccion": () => crearNuevo("secciones"),
  "eliminar": eliminarAbierto,
  "copiar": copiarAbierto,
  "anadir-seccion": () => $("#btn-anadir").click(),
  "ver-prompts": () => cambiarVista("prompts"),
  "ver-plantillas": () => cambiarVista("plantillas"),
  "ver-secciones": () => cambiarVista("secciones"),
  "usar-como-plantilla": usarComoPlantilla,
  "crear-desde-plantilla": () => crearDesdePlantilla(false),
  "acerca": acercaDe,
};

document.querySelectorAll("[data-accion]").forEach((boton) => {
  boton.onclick = () => {
    document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
    ACCIONES[boton.dataset.accion]();
  };
});

document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "n") {
    e.preventDefault();
    crearNuevo(vista);
  }
  if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "c") {
    e.preventDefault();
    copiarAbierto();
  }
});

(async () => {
  await cargarBiblioteca();
  await cargarLista();
  if (lista.length) await abrir("prompts", lista[0].id);
})();
