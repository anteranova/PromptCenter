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

// ¿Pasa el elemento el filtro del buscador? Coincide por nombre, por
// etiqueta o por contenido (buscable viene en minúsculas del backend;
// el filtro también). Devuelve además la etiqueta coincidente, que
// la lista usa para resaltarla aunque quedaría oculta tras el +X.
function coincideItem(item, filtro) {
  const tags = item.tags || [];
  const tagCoincidente = filtro
    ? tags.find((tag) => tag.toLowerCase().includes(filtro)) || null
    : null;
  const coincide =
    !filtro ||
    item.nombre.toLowerCase().includes(filtro) ||
    !!tagCoincidente ||
    (item.buscable || "").includes(filtro);
  return { coincide, tagCoincidente };
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { esVersionNueva, contarTexto, coincideItem };
}
