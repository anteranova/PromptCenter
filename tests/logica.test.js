// Tests de la lógica pura de la interfaz: node --test tests/
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { esVersionNueva, contarTexto, coincideItem, normalizarTexto, montarPrompt, extraerVariables, sustituirVariables } = require("../src/logica.js");

test("versión nueva: mayor, igual y menor", () => {
  assert.equal(esVersionNueva("0.2.1", "0.2.2"), true);
  assert.equal(esVersionNueva("0.2.1", "0.3.0"), true);
  assert.equal(esVersionNueva("0.2.1", "1.0.0"), true);
  assert.equal(esVersionNueva("0.2.1", "0.2.1"), false);
  assert.equal(esVersionNueva("0.2.1", "0.2.0"), false);
  assert.equal(esVersionNueva("1.0.0", "0.9.9"), false);
});

test("versión nueva: comparación numérica, no de texto", () => {
  assert.equal(esVersionNueva("0.9.0", "0.10.0"), true);
  assert.equal(esVersionNueva("0.10.0", "0.9.0"), false);
});

test("versión nueva: componentes que faltan o sobran", () => {
  assert.equal(esVersionNueva("0.2", "0.2.1"), true);
  assert.equal(esVersionNueva("0.2.1", "0.2"), false);
  assert.equal(esVersionNueva("0.2.1", ""), false);
});

test("contarTexto: vacío, espacios y varias palabras", () => {
  assert.deepEqual(contarTexto(""), { caracteres: 0, palabras: 0 });
  assert.deepEqual(contarTexto("   "), { caracteres: 3, palabras: 0 });
  assert.deepEqual(contarTexto("hola mundo"), { caracteres: 10, palabras: 2 });
  assert.deepEqual(contarTexto("  una\ndos\t tres  "), {
    caracteres: 17,
    palabras: 3,
  });
});

const item = {
  nombre: "Correo comercial",
  tags: ["Ventas", "formal"],
  buscable: "contexto escribe un correo de seguimiento",
};

test("coincideItem: sin filtro pasa todo", () => {
  assert.deepEqual(coincideItem(item, ""), {
    coincide: true,
    tagCoincidente: null,
  });
});

test("coincideItem: por nombre, sin importar mayúsculas", () => {
  assert.equal(coincideItem(item, "correo").coincide, true);
  assert.equal(coincideItem(item, "comercial").coincide, true);
});

test("coincideItem: por etiqueta y la devuelve para resaltar", () => {
  const r = coincideItem(item, "ventas");
  assert.equal(r.coincide, true);
  assert.equal(r.tagCoincidente, "Ventas");
});

test("coincideItem: por contenido buscable", () => {
  assert.equal(coincideItem(item, "seguimiento").coincide, true);
});

test("coincideItem: sin coincidencia no pasa", () => {
  const r = coincideItem(item, "receta");
  assert.equal(r.coincide, false);
  assert.equal(r.tagCoincidente, null);
});

test("coincideItem: elemento sin tags ni buscable no rompe", () => {
  assert.equal(coincideItem({ nombre: "X" }, "x").coincide, true);
  assert.equal(coincideItem({ nombre: "X" }, "y").coincide, false);
});

test("normalizarTexto: acentos fuera, ñ se conserva", () => {
  assert.equal(normalizarTexto("Configuración"), "configuracion");
  assert.equal(normalizarTexto("NIÑO"), "niño");
  assert.equal(normalizarTexto("Ρύθμιση"), "ρυθμιση");
});

test("coincideItem: buscar sin acentos encuentra con acentos", () => {
  const conAcentos = { nombre: "Configuración inicial", tags: ["Revisión"], buscable: "guia de instalacion" };
  assert.equal(coincideItem(conAcentos, "configuracion").coincide, true);
  assert.equal(coincideItem(conAcentos, "revision").tagCoincidente, "Revisión");
  assert.equal(coincideItem(conAcentos, "instalación").coincide, true);
  assert.equal(coincideItem({ nombre: "Niño" }, "nino").coincide, false);
});

test("montarPrompt: cabeceras y secciones vacías fuera", () => {
  const texto = montarPrompt([
    { titulo: "Contexto", contenido: " Hola " },
    { titulo: "Vacía", contenido: "   " },
    { titulo: "Tarea", contenido: "Haz esto" },
  ]);
  assert.equal(texto, "## Contexto\n\nHola\n\n## Tarea\n\nHaz esto");
});

test("extraerVariables: únicas, en orden, con espacios", () => {
  assert.deepEqual(extraerVariables("Hola {{nombre}}, {{ nombre }} y {{ciudad}}"), ["nombre", "ciudad"]);
  assert.deepEqual(extraerVariables("sin variables"), []);
  assert.deepEqual(extraerVariables("{{}} {{ }}"), []);
});

test("sustituirVariables: sustituye y respeta las sin valor", () => {
  assert.equal(
    sustituirVariables("Hola {{nombre}} de {{ciudad}}", { nombre: "Ana" }),
    "Hola Ana de {{ciudad}}"
  );
  assert.equal(sustituirVariables("{{a}}{{a}}", { a: "x" }), "xx");
});
