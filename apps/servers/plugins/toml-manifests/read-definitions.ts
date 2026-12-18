import type { ServerDefinition } from "@usemcpkit/bindings";

export const readDefinitions = (value: unknown) => {
  if (!Array.isArray(value)) {
    throw new Error("SERVERS must be an array");
  }
  const definitions: ServerDefinition[] = value;
  const names = new Set<string>();
  for (const [index, definition] of definitions.entries()) {
    if (names.has(definition.name)) {
      throw new Error(`SERVERS[${index}].name "${definition.name}" is used twice`);
    }
    names.add(definition.name);
  }
  return definitions;
};
