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
  return new Date(n * 1000).toLocaleString(localeActual(), {
    day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit",
  });
}

function avisarCorruptos(resultado) {
  if (resultado && resultado.corruptos > 0) {
    estado(t("corruptos_aviso", { n: resultado.corruptos }));
  }
}

async function cargarBiblioteca() {
  const resultado = await invoke("listar_secciones");
  biblioteca = resultado.elementos;
  avisarCorruptos(resultado);
}

async function cargarLista() {
  const resultado = await invoke(COMANDOS[vista].listar);
  lista = resultado.elementos;
  pintarLista();
  avisarCorruptos(resultado);
}

function resaltar(texto, filtroCrudo) {
  const filtro = (filtroCrudo || "").toLowerCase();
  const fragmento = document.createDocumentFragment();
  if (!filtro) {
    fragmento.appendChild(document.createTextNode(texto));
    return fragmento;
  }
  const minusculas = texto.toLowerCase();
  let desde = 0;
  let indice = minusculas.indexOf(filtro, desde);
  while (indice !== -1) {
    if (indice > desde) fragmento.appendChild(document.createTextNode(texto.slice(desde, indice)));
    const marca = document.createElement("mark");
    marca.textContent = texto.slice(indice, indice + filtro.length);
    fragmento.appendChild(marca);
    desde = indice + filtro.length;
    indice = minusculas.indexOf(filtro, desde);
  }
  if (desde < texto.length) fragmento.appendChild(document.createTextNode(texto.slice(desde)));
  return fragmento;
}

function pintarLista() {
  const filtro = $("#buscador").value.trim();
  const ul = $("#lista");
  ul.innerHTML = "";
  for (const item of lista) {
    const tags = item.tags || [];
    const { coincide, tagCoincidente } = coincideItem(item, filtro);
    if (!coincide) continue;
    const li = document.createElement("li");
    if (abierto && abierto.tipo === vista && abierto.datos.id === item.id) li.className = "activo";
    const nombre = document.createElement("span");
    nombre.appendChild(resaltar(item.nombre || t("sin_nombre"), filtro));
    li.appendChild(nombre);
    if (tags.length) {
      // Si la coincidencia está en un tag que quedaría oculto tras el
      // +X, ese tag pasa a ser el primero para que se vea resaltado.
      let ordenados = tags;
      if (tagCoincidente && tags.indexOf(tagCoincidente) >= 3) {
        ordenados = [tagCoincidente, ...tags.filter((tag) => tag !== tagCoincidente)];
      }
      const contenedorTags = document.createElement("span");
      contenedorTags.className = "tags";
      for (const tag of ordenados.slice(0, 3)) {
        const chip = document.createElement("span");
        chip.className = "tag";
        chip.appendChild(resaltar(tag, filtro));
        contenedorTags.appendChild(chip);
      }
      if (ordenados.length > 3) {
        const mas = document.createElement("span");
        mas.className = "tag mas";
        mas.textContent = `+${ordenados.length - 3}`;
        mas.title = tags.join(", ");
        contenedorTags.appendChild(mas);
      }
      li.appendChild(contenedorTags);
    }
    const fecha = document.createElement("span");
    fecha.className = "fecha";
    fecha.textContent = fechaLegible(item.modificado);
    li.appendChild(fecha);
    li.onclick = () => abrir(vista, item.id);
    ul.appendChild(li);
  }
  $("#estado-derecha").textContent = t("elementos", { n: lista.length });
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
      id: "", nombre: t("nuevo_prompt"), modificado: "", tags: [],
      secciones: [
        { titulo: t("def_contexto"), contenido: "" },
        { titulo: t("def_tarea"), contenido: "" },
        { titulo: t("def_limites"), contenido: "" },
        { titulo: t("def_formato"), contenido: "" },
        { titulo: t("def_criterio"), contenido: "" },
      ],
    };
  }
  if (tipo === "plantillas") {
    return {
      id: "", nombre: t("nueva_plantilla"), modificado: "",
      huecos: [
        { tipo: "vacio", titulo: t("def_contexto") },
        { tipo: "vacio", titulo: t("def_tarea") },
        { tipo: "vacio", titulo: t("def_limites") },
      ],
    };
  }
  return { id: "", nombre: t("seccion_nueva"), titulo: t("def_limites"), contenido: "", modificado: "" };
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
  estado(t("editando"));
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
    estado(t("guardado"));
    if (abierto.tipo === "secciones") await cargarBiblioteca();
    if (abierto.tipo === vista) await cargarLista();
  } catch (e) {
    estado(t("error_guardar", { e }));
  }
}

function subtitulo() {
  if (!abierto) return "";
  const fecha = abierto.datos.modificado ? ` · ${t("ultima_edicion", { fecha: fechaLegible(abierto.datos.modificado) })}` : "";
  if (abierto.tipo === "prompts") return `${t("subtitulo_prompt", { n: abierto.datos.secciones.length })}${fecha}`;
  if (abierto.tipo === "plantillas") return `${t("subtitulo_plantilla", { n: abierto.datos.huecos.length })}${fecha}`;
  return `${t("subtitulo_seccion")}${fecha}`;
}

function pintarEditor() {
  const hay = !!abierto;
  $("#vacio").hidden = hay;
  $("#contenido").hidden = !hay;
  if (!hay) return;

  $("#nombre").value = abierto.datos.nombre;
  $("#subtitulo").textContent = subtitulo();
  const esPrompt = abierto.tipo === "prompts";
  const esPlantilla = abierto.tipo === "plantillas";
  $("#btn-anadir").disabled = !(esPrompt || esPlantilla);
  $("#btn-anadir-biblioteca").disabled = !(esPrompt || esPlantilla);
  $("#btn-etiquetas").disabled = !esPrompt;
  $("#btn-duplicar").disabled = false;
  $("#btn-borrar").disabled = false;
  $("#btn-plantilla").disabled = !esPrompt;
  $("#btn-copiar").disabled = !(esPrompt || esPlantilla);
  $("#btn-vista-previa").disabled = !esPrompt;
  $("#btn-historial").disabled = !esPrompt;
  $("#btn-copiar").title = esPlantilla ? t("crear_y_copiar") : t("copiar_prompt");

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
  asa.title = t("arrastrar");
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

function contadorTexto(texto) {
  return t("contador", contarTexto(texto));
}

function anadirContador(cuerpo, area) {
  const contador = document.createElement("div");
  contador.className = "contador";
  contador.textContent = contadorTexto(area.value);
  area.addEventListener("input", () => {
    contador.textContent = contadorTexto(area.value);
  });
  cuerpo.appendChild(contador);
}

function tarjetaSeccion({ titulo, contenido, alCambiarTitulo, alCambiarContenido, alBorrar, indice, alMover }) {
  const { tarjeta, cuerpo } = tarjetaBase(indice, alMover);
  const cabecera = document.createElement("div");
  cabecera.className = "seccion-cabecera";
  const inputTitulo = document.createElement("input");
  inputTitulo.className = "seccion-titulo";
  inputTitulo.value = titulo;
  inputTitulo.placeholder = t("titulo_seccion");
  inputTitulo.oninput = () => alCambiarTitulo(inputTitulo.value);
  cabecera.appendChild(inputTitulo);
  if (alBorrar) {
    const borrar = document.createElement("button");
    borrar.className = "seccion-borrar";
    borrar.textContent = "✕";
    borrar.title = t("eliminar_seccion");
    borrar.onclick = alBorrar;
    cabecera.appendChild(borrar);
  }
  cuerpo.appendChild(cabecera);
  const area = document.createElement("textarea");
  area.value = contenido;
  area.placeholder = t("escribir_contenido");
  area.oninput = () => alCambiarContenido(area.value);
  cuerpo.appendChild(area);
  anadirContador(cuerpo, area);
  return tarjeta;
}

function tarjetaHueco(hueco, i) {
  const { tarjeta, cuerpo } = tarjetaBase(i, (desde, hasta) => mover(abierto.datos.huecos, desde, hasta));
  const cabecera = document.createElement("div");
  cabecera.className = "seccion-cabecera";

  const inputTitulo = document.createElement("input");
  inputTitulo.className = "seccion-titulo";
  inputTitulo.placeholder = t("titulo_seccion");
  if (hueco.tipo !== "biblioteca") {
    inputTitulo.value = hueco.titulo;
    inputTitulo.oninput = () => { hueco.titulo = inputTitulo.value; programarGuardado(); };
  } else {
    const ref = biblioteca.find((b) => b.id === hueco.seccion_id);
    inputTitulo.value = ref ? ref.nombre : t("seccion_eliminada");
    inputTitulo.disabled = true;
  }
  cabecera.appendChild(inputTitulo);

  const selector = document.createElement("select");
  selector.className = "seccion-tipo";
  selector.title = t("tipo_hueco");
  for (const [valor, texto] of [["vacio", t("hueco_vacio")], ["fijo", t("hueco_fijo")], ["biblioteca", t("hueco_biblioteca")]]) {
    const op = document.createElement("option");
    op.value = valor;
    op.textContent = texto;
    selector.appendChild(op);
  }
  selector.value = hueco.tipo;
  selector.onchange = () => {
    const tituloActual = hueco.titulo || t("seccion_nueva");
    if (selector.value === "vacio") abierto.datos.huecos[i] = { tipo: "vacio", titulo: tituloActual };
    else if (selector.value === "fijo") abierto.datos.huecos[i] = { tipo: "fijo", titulo: tituloActual, contenido: hueco.contenido || "" };
    else {
      if (!biblioteca.length) {
        estado(t("biblioteca_vacia"));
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
    selectorSeccion.title = t("seccion_de_biblioteca");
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
  borrar.title = t("eliminar_hueco");
  borrar.onclick = () => { abierto.datos.huecos.splice(i, 1); pintarEditor(); programarGuardado(); };
  cabecera.appendChild(borrar);
  cuerpo.appendChild(cabecera);

  const area = document.createElement("textarea");
  if (hueco.tipo === "fijo") {
    area.value = hueco.contenido;
    area.placeholder = t("contenido_fijo_placeholder");
    area.oninput = () => { hueco.contenido = area.value; programarGuardado(); };
  } else if (hueco.tipo === "vacio") {
    area.value = "";
    area.disabled = true;
    area.placeholder = t("hueco_vacio_placeholder");
  } else {
    area.value = "";
    area.disabled = true;
    area.placeholder = t("hueco_biblioteca_placeholder");
  }
  cuerpo.appendChild(area);
  if (hueco.tipo === "fijo") anadirContador(cuerpo, area);
  return tarjeta;
}

// ---------- Acciones ----------

function textoPrompt(prompt) {
  return montarPrompt(prompt.secciones);
}

// Copia el texto; si tiene variables {{nombre}} pide antes sus
// valores en un modal y cancelar no copia nada.
async function copiarTexto(texto, mensajeOk) {
  const variables = extraerVariables(texto);
  if (!variables.length) {
    await navigator.clipboard.writeText(texto);
    estado(mensajeOk);
    return;
  }
  const valores = {};
  mostrarModal(t("variables_titulo"), (cuerpo) => {
    const intro = document.createElement("p");
    intro.textContent = t("variables_intro");
    cuerpo.appendChild(intro);
    variables.forEach((variable, i) => {
      const fila = document.createElement("div");
      fila.className = "variable-fila";
      const etiqueta = document.createElement("label");
      etiqueta.textContent = `{{${variable}}}`;
      const input = document.createElement("input");
      input.type = "text";
      input.id = `modal-variable-${i}`;
      fila.append(etiqueta, input);
      cuerpo.appendChild(fila);
    });
    setTimeout(() => {
      const primero = $("#modal-variable-0");
      if (primero) primero.focus();
    }, 0);
  }, async () => {
    variables.forEach((variable, i) => {
      valores[variable] = $(`#modal-variable-${i}`).value;
    });
    await navigator.clipboard.writeText(sustituirVariables(texto, valores));
    estado(mensajeOk);
  });
}

async function copiarAbierto() {
  if (!abierto) return;
  if (abierto.tipo === "plantillas") {
    await crearDesdePlantilla(true);
    return;
  }
  if (abierto.tipo !== "prompts") return;
  await copiarTexto(textoPrompt(abierto.datos), t("copiado"));
}

function vistaPrevia() {
  if (!abierto || abierto.tipo !== "prompts") {
    estado(t("abre_prompt"));
    return;
  }
  const texto = textoPrompt(abierto.datos);
  mostrarModal(t("vista_previa_titulo"), (cuerpo) => {
    const pre = document.createElement("pre");
    pre.className = "vista-previa";
    // Exactamente lo que se copiaría, con las variables marcadas.
    let desde = 0;
    for (const m of texto.matchAll(/\{\{\s*[^{}]+?\s*\}\}/g)) {
      pre.appendChild(document.createTextNode(texto.slice(desde, m.index)));
      const marca = document.createElement("mark");
      marca.textContent = m[0];
      pre.appendChild(marca);
      desde = m.index + m[0].length;
    }
    pre.appendChild(document.createTextNode(texto.slice(desde)));
    cuerpo.appendChild(pre);
  }, async () => {});
}

async function exportarAbierto() {
  if (!abierto || abierto.tipo !== "prompts") {
    estado(t("abre_prompt"));
    return;
  }
  try {
    await guardarAbierto();
    if (await invoke("exportar_prompt", { id: abierto.datos.id })) {
      estado(t("exportado"));
    }
  } catch (e) {
    estado(String(e));
  }
}

async function importarPrompt() {
  try {
    const prompt = await invoke("importar_prompt");
    if (!prompt) return;
    vista = "prompts";
    actualizarPestanas();
    abierto = { tipo: "prompts", datos: prompt };
    await cargarLista();
    pintarEditor();
    estado(t("importado"));
  } catch (e) {
    estado(String(e));
  }
}

async function historialAbierto() {
  if (!abierto || abierto.tipo !== "prompts") {
    estado(t("abre_prompt"));
    return;
  }
  const id = abierto.datos.id;
  const versiones = await invoke("listar_historial", { id });
  mostrarModal(t("historial_titulo"), (cuerpo) => {
    if (!versiones.length) {
      const p = document.createElement("p");
      p.textContent = t("historial_vacio");
      cuerpo.appendChild(p);
      return;
    }
    const listaVersiones = document.createElement("div");
    listaVersiones.className = "historial-lista";
    for (const fecha of versiones) {
      const fila = document.createElement("div");
      fila.className = "historial-fila";
      const cuando = document.createElement("span");
      cuando.textContent = fechaLegible(fecha);
      const boton = document.createElement("button");
      boton.type = "button";
      boton.textContent = t("restaurar");
      boton.onclick = async () => {
        $("#modal-fondo").hidden = true;
        try {
          clearTimeout(temporizadorGuardado);
          const restaurado = await invoke("restaurar_version", { id, fecha });
          abierto = { tipo: "prompts", datos: restaurado };
          await cargarLista();
          pintarEditor();
          estado(t("version_restaurada"));
        } catch (e) {
          estado(String(e));
        }
      };
      fila.append(cuando, boton);
      listaVersiones.appendChild(fila);
    }
    cuerpo.appendChild(listaVersiones);
  }, async () => {});
}

async function crearDesdePlantilla(copiarDespues) {
  if (!abierto || abierto.tipo !== "plantillas") {
    estado(t("abre_plantilla"));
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
    await copiarTexto(textoPrompt(prompt), t("creado_y_copiado"));
  } else {
    estado(t("creado_desde_plantilla"));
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
    estado(t("abre_prompt"));
    return;
  }
  const prompt = abierto.datos;
  const guardarContenido = prompt.secciones.map(() => true);
  mostrarModal(t("usar_como_plantilla_corto"), (cuerpo) => {
    const intro = document.createElement("p");
    intro.textContent = t("plantilla_intro");
    cuerpo.appendChild(intro);
    const etiqueta = document.createElement("label");
    etiqueta.textContent = t("nombre_plantilla");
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
      fila.appendChild(document.createTextNode(t("guardar_contenido_de", { titulo: seccion.titulo })));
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
    estado(t("plantilla_creada"));
  });
}

function anadirDesdeBiblioteca() {
  if (!abierto) return;
  if (!biblioteca.length) {
    estado(t("biblioteca_vacia"));
    return;
  }
  mostrarModal(t("anadir_desde_biblioteca_titulo"), (cuerpo) => {
    const etiqueta = document.createElement("label");
    etiqueta.textContent = t("seccion_reutilizable");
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
  mostrarModal(t("eliminar"), (cuerpo) => {
    const p = document.createElement("p");
    p.textContent = t("confirmar_eliminar", { nombre });
    cuerpo.appendChild(p);
  }, async () => {
    try {
      clearTimeout(temporizadorGuardado);
      const tipo = abierto.tipo;
      const token = await invoke(COMANDOS[tipo].eliminar, { id: abierto.datos.id });
      if (tipo === "secciones") await cargarBiblioteca();
      abierto = null;
      pintarEditor();
      await cargarLista();
      estado(t("eliminado_papelera"));
      if (token) ofrecerDeshacer(token, tipo);
    } catch (e) {
      estado(String(e));
    }
  });
}

let temporizadorDeshacer = null;

// Botón Deshacer en la barra de estado durante unos segundos; si no
// se pulsa, el elemento queda en la papelera recuperable a mano.
function ofrecerDeshacer(token, tipo) {
  const hueco = $("#estado-accion");
  hueco.innerHTML = "";
  const boton = document.createElement("button");
  boton.type = "button";
  boton.textContent = t("deshacer");
  boton.onclick = async () => {
    clearTimeout(temporizadorDeshacer);
    hueco.innerHTML = "";
    try {
      const restaurado = await invoke("restaurar_papelera", { token });
      vista = tipo;
      actualizarPestanas();
      if (tipo === "secciones") await cargarBiblioteca();
      await cargarLista();
      await abrir(tipo, restaurado.id);
      estado(t("restaurado"));
    } catch (e) {
      estado(String(e));
    }
  };
  hueco.appendChild(boton);
  clearTimeout(temporizadorDeshacer);
  temporizadorDeshacer = setTimeout(() => { hueco.innerHTML = ""; }, 10000);
}

function acercaDe() {
  mostrarModal(t("acerca_de"), (cuerpo) => {
    const p = document.createElement("p");
    p.textContent = t("acerca_texto");
    cuerpo.appendChild(p);
  }, async () => {});
}


async function duplicarAbierto() {
  if (!abierto) return;
  await guardarAbierto();
  const copia = JSON.parse(JSON.stringify(abierto.datos));
  copia.id = "";
  copia.nombre = t("copia_de", { nombre: abierto.datos.nombre });
  const guardada = await invoke(COMANDOS[abierto.tipo].guardar, {
    [claveDatos(abierto.tipo)]: copia,
  });
  abierto = { tipo: abierto.tipo, datos: guardada };
  if (abierto.tipo === "secciones") await cargarBiblioteca();
  vista = abierto.tipo;
  actualizarPestanas();
  await cargarLista();
  pintarEditor();
  estado(t("duplicado"));
}

function editarEtiquetas() {
  if (!abierto || abierto.tipo !== "prompts") return;
  let etiquetas = [...(abierto.datos.tags || [])];
  mostrarModal(t("editar_etiquetas"), (cuerpo) => {
    const intro = document.createElement("p");
    intro.textContent = t("etiquetas_ayuda");
    cuerpo.appendChild(intro);

    const fila = document.createElement("div");
    fila.className = "etiquetas-fila";
    const input = document.createElement("input");
    input.type = "text";
    input.id = "modal-etiqueta-nueva";
    const boton = document.createElement("button");
    boton.type = "button";
    boton.textContent = t("anadir");
    fila.append(input, boton);
    cuerpo.appendChild(fila);

    const listaTags = document.createElement("div");
    listaTags.className = "etiquetas-lista";
    cuerpo.appendChild(listaTags);

    const papelera = document.createElement("div");
    papelera.className = "papelera";
    papelera.hidden = true;
    papelera.innerHTML =
      '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2m3 0-1 13a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1L6 7"/></svg>';
    const textoPapelera = document.createElement("span");
    textoPapelera.textContent = t("arrastrar_papelera");
    papelera.appendChild(textoPapelera);
    cuerpo.appendChild(papelera);

    let arrastrada = null;

    function pintarTags() {
      listaTags.innerHTML = "";
      etiquetas.forEach((tag, indice) => {
        const chip = document.createElement("span");
        chip.className = "tag editable";
        chip.textContent = tag;
        chip.draggable = true;
        chip.onclick = () => {
          listaTags.querySelectorAll(".tag").forEach((c) => c.classList.remove("seleccionada"));
          chip.classList.add("seleccionada");
          papelera.hidden = false;
        };
        chip.ondragstart = (e) => {
          arrastrada = indice;
          chip.classList.add("arrastrando");
          papelera.hidden = false;
          e.dataTransfer.effectAllowed = "move";
          e.dataTransfer.setData("text/plain", tag);
        };
        chip.ondragend = () => {
          arrastrada = null;
          papelera.classList.remove("encima");
          pintarTags();
        };
        chip.ondragover = (e) => {
          if (arrastrada === null || arrastrada === indice) return;
          e.preventDefault();
          const rect = chip.getBoundingClientRect();
          const despues = e.clientX > rect.left + rect.width / 2;
          const destino = despues ? indice + 1 : indice;
          const [movida] = etiquetas.splice(arrastrada, 1);
          const ajuste = arrastrada < destino ? destino - 1 : destino;
          etiquetas.splice(ajuste, 0, movida);
          arrastrada = ajuste;
          pintarTags();
          const chips = listaTags.querySelectorAll(".tag");
          if (chips[ajuste]) chips[ajuste].classList.add("arrastrando");
        };
        listaTags.appendChild(chip);
      });
    }

    papelera.ondragover = (e) => {
      if (arrastrada === null) return;
      e.preventDefault();
      papelera.classList.add("encima");
    };
    papelera.ondragleave = () => papelera.classList.remove("encima");
    papelera.ondrop = (e) => {
      e.preventDefault();
      if (arrastrada !== null) etiquetas.splice(arrastrada, 1);
      arrastrada = null;
      papelera.classList.remove("encima");
      papelera.hidden = true;
      pintarTags();
    };

    function anadir() {
      const valor = input.value.trim();
      if (valor && !etiquetas.includes(valor)) {
        etiquetas.push(valor);
        pintarTags();
      }
      input.value = "";
      input.focus();
    }
    boton.onclick = anadir;
    input.onkeydown = (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        anadir();
      }
    };

    pintarTags();
    setTimeout(() => input.focus(), 0);
  }, async () => {
    abierto.datos.tags = etiquetas;
    await guardarAbierto();
  });
}

async function abrirCarpetaDatos() {
  try {
    await invoke("abrir_carpeta_datos");
  } catch (e) {
    estado(String(e));
  }
}

async function ajustesCarpeta() {
  const info = await invoke("obtener_ajustes");
  let rutaElegida = null;
  mostrarModal(t("ajustes_carpeta_titulo"), (cuerpo) => {
    const intro = document.createElement("p");
    intro.textContent = t("ajustes_carpeta_intro");
    cuerpo.appendChild(intro);
    const actual = document.createElement("p");
    actual.className = "ruta-actual";
    actual.textContent = info.carpeta_datos;
    cuerpo.appendChild(actual);
    const fila = document.createElement("div");
    fila.className = "etiquetas-fila";
    const botonElegir = document.createElement("button");
    botonElegir.type = "button";
    botonElegir.textContent = t("elegir_carpeta");
    const botonDefecto = document.createElement("button");
    botonDefecto.type = "button";
    botonDefecto.textContent = t("carpeta_por_defecto");
    botonDefecto.disabled = info.carpeta_datos === info.carpeta_por_defecto;
    fila.append(botonElegir, botonDefecto);
    cuerpo.appendChild(fila);
    const elegida = document.createElement("p");
    elegida.className = "ruta-actual";
    cuerpo.appendChild(elegida);
    const filaMover = document.createElement("label");
    filaMover.className = "fila-check";
    const checkMover = document.createElement("input");
    checkMover.type = "checkbox";
    checkMover.id = "modal-mover-datos";
    checkMover.checked = info.elementos > 0;
    checkMover.disabled = info.elementos === 0;
    filaMover.appendChild(checkMover);
    filaMover.appendChild(document.createTextNode(
      info.elementos > 0
        ? t("mover_datos", { n: info.elementos })
        : t("mover_datos_vacio")
    ));
    cuerpo.appendChild(filaMover);
    botonElegir.onclick = async () => {
      const ruta = await invoke("elegir_carpeta");
      if (ruta) {
        rutaElegida = ruta;
        elegida.textContent = ruta;
      }
    };
    botonDefecto.onclick = () => {
      rutaElegida = "";
      elegida.textContent = info.carpeta_por_defecto;
    };
  }, async () => {
    if (rutaElegida === null) return;
    try {
      // Vaciar el autoguardado pendiente en la carpeta de origen
      // antes de cambiar, para que no escriba después en la nueva.
      clearTimeout(temporizadorGuardado);
      await guardarAbierto();
      const mover = $("#modal-mover-datos").checked;
      await invoke("cambiar_carpeta_datos", { ruta: rutaElegida, mover });
      abierto = null;
      pintarEditor();
      await cargarBiblioteca();
      await cargarLista();
      if (lista.length) await abrir(vista, lista[0].id);
      estado(t("carpeta_cambiada"));
    } catch (e) {
      estado(String(e));
    }
  });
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
  if (abierto.tipo === "prompts") abierto.datos.secciones.push({ titulo: t("seccion_nueva"), contenido: "" });
  else if (abierto.tipo === "plantillas") abierto.datos.huecos.push({ tipo: "vacio", titulo: t("seccion_nueva") });
  pintarEditor();
  programarGuardado();
};
$("#btn-anadir-biblioteca").onclick = anadirDesdeBiblioteca;
$("#btn-etiquetas").onclick = editarEtiquetas;
$("#btn-duplicar").onclick = duplicarAbierto;
$("#btn-borrar").onclick = eliminarAbierto;
$("#btn-vista-previa").onclick = vistaPrevia;
$("#btn-historial").onclick = historialAbierto;

document.querySelectorAll(".menu-item").forEach((item) => {
  item.addEventListener("click", (e) => {
    // El clic puede caer en la etiqueta (span) del menú, no solo en el
    // contenedor; solo se ignora si cae dentro del desplegable.
    if (e.target.closest(".menu-drop")) return;
    const yaAbierto = item.classList.contains("abierto");
    document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
    if (!yaAbierto) item.classList.add("abierto");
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
  "abrir-carpeta": abrirCarpetaDatos,
  "exportar": exportarAbierto,
  "importar": importarPrompt,
  "vista-previa": vistaPrevia,
  "historial": historialAbierto,
  "ajustes-carpeta": ajustesCarpeta,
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


// ---------- Idioma ----------

function aplicarIdioma() {
  document.documentElement.lang = idiomaActual;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  $("#buscador").placeholder = t("buscar");
  $("#nuevo").textContent = t("nuevo");
  $("#btn-anadir").title = t("anadir_seccion");
  $("#btn-anadir").setAttribute("aria-label", t("anadir_seccion"));
  $("#btn-anadir-biblioteca").title = t("anadir_desde_biblioteca_titulo");
  $("#btn-anadir-biblioteca").setAttribute("aria-label", t("anadir_desde_biblioteca_titulo"));
  $("#btn-etiquetas").title = t("etiquetas");
  $("#btn-etiquetas").setAttribute("aria-label", t("etiquetas"));
  $("#btn-duplicar").title = t("duplicar");
  $("#btn-duplicar").setAttribute("aria-label", t("duplicar"));
  $("#btn-borrar").title = t("borrar");
  $("#btn-borrar").setAttribute("aria-label", t("borrar"));
  $("#btn-plantilla").title = t("usar_como_plantilla_corto");
  $("#btn-plantilla").setAttribute("aria-label", t("usar_como_plantilla_corto"));
  $("#btn-vista-previa").title = t("vista_previa");
  $("#btn-vista-previa").setAttribute("aria-label", t("vista_previa"));
  $("#btn-historial").title = t("historial");
  $("#btn-historial").setAttribute("aria-label", t("historial"));
  $("#btn-copiar").title = abierto && abierto.tipo === "plantillas" ? t("crear_y_copiar") : t("copiar_prompt");
  $("#btn-copiar").setAttribute("aria-label", t("copiar_prompt"));
  document.querySelectorAll("#menu-idiomas button").forEach((b) => {
    b.textContent = (b.dataset.idioma === idiomaActual ? "✓ " : "") +
      IDIOMAS.find((i) => i.codigo === b.dataset.idioma).nombre;
  });
  pintarLista();
  pintarEditor();
}

function construirMenuIdiomas() {
  const menu = $("#menu-idiomas");
  for (const idioma of IDIOMAS) {
    const boton = document.createElement("button");
    boton.dataset.idioma = idioma.codigo;
    boton.textContent = idioma.nombre;
    boton.onclick = () => {
      idiomaActual = idioma.codigo;
      localStorage.setItem("promptcenter-idioma", idiomaActual);
      document.querySelectorAll(".menu-item").forEach((m) => m.classList.remove("abierto"));
      aplicarIdioma();
    };
    menu.appendChild(boton);
  }
}

// Aviso de nueva versión: una sola petición a la API pública de
// GitHub al arrancar. Sin internet o si falla, silencio total: la
// app es local y esto nunca debe estorbar. No se envía ningún dato.
async function comprobarActualizacion() {
  try {
    const actual = await window.__TAURI__.app.getVersion();
    const respuesta = await fetch(
      "https://api.github.com/repos/anteranova/PromptCenter/releases/latest",
      { headers: { Accept: "application/vnd.github+json" } }
    );
    if (!respuesta.ok) return;
    const datos = await respuesta.json();
    const ultima = String(datos.tag_name || "").replace(/^v/, "");
    if (!esVersionNueva(actual, ultima) || !datos.html_url) return;
    const derecha = $("#estado-derecha");
    const boton = document.createElement("button");
    boton.type = "button";
    boton.className = "boton-actualizacion";
    boton.textContent = t("nueva_version", { version: ultima });
    boton.onclick = () => invoke("abrir_enlace", { url: datos.html_url });
    derecha.replaceChildren(boton);
  } catch {
    // Sin conexión: nada que avisar.
  }
}

(async () => {
  construirMenuIdiomas();
  aplicarIdioma();
  await cargarBiblioteca();
  await cargarLista();
  if (lista.length) await abrir("prompts", lista[0].id);
  comprobarActualizacion();
})();
