// Lógica pura de la interfaz, sin DOM: se carga antes que main.js en
// la app y se testea con node a secas (tests/logica.test.js).

// ¿Es `ultima` una versión mayor que `actual`? Comparación numérica
// por componentes: 0.10.0 > 0.9.0, y 1.0.0 no avisa contra 0.9.9.
function esVersionNueva(actual, ultima) {
  const partes = (v) => String(v).split(".").map((n) => parseInt(n, 10) || 0);
  const [a, b] = [partes(actual), partes(ultima)];
  return b.some(
    (n, i) => n > (a[i] || 0) && b.slice(0, i).every((m, j) => m === (a[j] || 0))
  );
}

// Caracteres y palabras para el contador bajo cada sección.
function contarTexto(texto) {
  return {
    caracteres: texto.length,
    palabras: texto.trim() ? texto.trim().split(/\s+/).length : 0,
  };
}

// Minúsculas y sin acentos: «configuracion» encuentra
// «configuración». La ñ se conserva (es otra letra).
function normalizarTexto(texto) {
  return String(texto)
    .toLowerCase()
    .replace(/ñ/g, "\u0001")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/\u0001/g, "ñ");
}

// ¿Pasa el elemento el filtro del buscador? Coincide por nombre, por
// etiqueta o por contenido, sin importar mayúsculas ni acentos.
// Devuelve además la etiqueta coincidente, que la lista usa para
// resaltarla aunque quedaría oculta tras el +X.
function coincideItem(item, filtroCrudo) {
  const filtro = normalizarTexto(filtroCrudo || "");
  const tags = item.tags || [];
  const tagCoincidente = filtro
    ? tags.find((tag) => normalizarTexto(tag).includes(filtro)) || null
    : null;
  const coincide =
    !filtro ||
    normalizarTexto(item.nombre).includes(filtro) ||
    !!tagCoincidente ||
    normalizarTexto(item.buscable || "").includes(filtro);
  return { coincide, tagCoincidente };
}

// El prompt montado tal como se copia: una cabecera por sección con
// contenido, saltando las vacías.
function montarPrompt(secciones) {
  return secciones
    .filter((s) => s.contenido.trim() !== "")
    .map((s) => `## ${s.titulo}\n\n${s.contenido.trim()}`)
    .join("\n\n");
}

// Variables {{nombre}} de un texto, únicas y en orden de aparición.
function extraerVariables(texto) {
  const vistas = new Set();
  const variables = [];
  for (const coincidencia of String(texto).matchAll(/\{\{\s*([^{}]+?)\s*\}\}/g)) {
    const nombre = coincidencia[1].trim();
    if (nombre && !vistas.has(nombre)) {
      vistas.add(nombre);
      variables.push(nombre);
    }
  }
  return variables;
}

// Sustituye {{nombre}} por los valores dados; las variables sin
// valor quedan tal cual.
function sustituirVariables(texto, valores) {
  return String(texto).replace(/\{\{\s*([^{}]+?)\s*\}\}/g, (todo, nombre) => {
    const clave = nombre.trim();
    return Object.prototype.hasOwnProperty.call(valores, clave)
      ? valores[clave]
      : todo;
  });
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { esVersionNueva, contarTexto, coincideItem, normalizarTexto, montarPrompt, extraerVariables, sustituirVariables };
}
