// Edits change the manifest in place; blanks return new objects. Loose types, like Manifest.
type Any = any;

export const addModule = (m: Any, described: Any) =>
  m.modules.push({
    id: described.id,
    version: described.version,
    parameters: described.parameters.filter((p: Any) => p.default !== null).map((p: Any) => [p.name, structuredClone(p.default)]),
  });

export const moveModule = (m: Any, index: number, by: -1 | 1) => {
  const to = index + by;
  if (to < 0 || to >= m.modules.length) return;
  [m.modules[index], m.modules[to]] = [m.modules[to], m.modules[index]];
};

export const removeModule = (m: Any, index: number) => m.modules.splice(index, 1);

// Renames the type at `index`. Starting groups follow it; when several types share the old name,
// the k-th group of that name belongs to the k-th such type (a guess: groups carry only the name).
export const renameEntityType = (m: Any, index: number, to: string) => {
  const from = m.entity_types[index].name;
  const sharing = m.entity_types.filter((t: Any) => t.name === from);
  const nth = sharing.indexOf(m.entity_types[index]);
  m.initial
    .filter((g: Any) => g.entity_type === from)
    .forEach((g: Any, k: number) => {
      if (sharing.length === 1 || k === nth) g.entity_type = to;
    });
  m.entity_types[index].name = to;
};

export const blankEntityType = (name: string) => ({ name, version: 1n, properties: [] });

export const blankProperty = (name: string) => ({
  name,
  value_type: { Integer: { min: null, max: null } },
  optional: false,
  default: { Integer: 0n },
  unit: null,
  mutable: false,
});

export const blankResource = (name: string) => ({
  name,
  unit: "unit",
  nature: "Consumable",
  storable: true,
  transformable: false,
  transferable: true,
  location_dependent: false,
});

export const blankGroup = (entity_type: string) => ({ entity_type, count: 1n, values: [], stocks: [] });

// shortcut: new properties are Integer, Float, Boolean or String; Enumeration choices have no editor yet.
const TYPES: Record<string, () => [Any, Any]> = {
  Integer: () => [{ Integer: { min: null, max: null } }, { Integer: 0n }],
  Float: () => [{ Float: { min: null, max: null } }, { Float: 0 }],
  Boolean: () => ["Boolean", { Boolean: false }],
  String: () => ["String", { String: "" }],
};
export const PROPERTY_TYPES = Object.keys(TYPES);

export const retypeProperty = (property: Any, kind: string) => {
  [property.value_type, property.default] = TYPES[kind]();
};

// "base 1", "base 2", ...: the first that no item already uses.
export const uniqueName = (items: Any[], base: string, key = "name") => {
  let n = items.length + 1;
  while (items.some((x) => x[key] === `${base} ${n}`)) n++;
  return `${base} ${n}`;
};
