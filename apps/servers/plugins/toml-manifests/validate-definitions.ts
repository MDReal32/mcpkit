import { validateDefinition } from "./validate-definition";

export const validateDefinitions = (value: unknown) => {
  if (!Array.isArray(value)) {
    throw new Error("SERVERS must be an array");
  }
  const names = new Set<string>();
  return value.map((entry, index) => {
    const definition = validateDefinition(entry, `SERVERS[${index}]`);
    if (names.has(definition.name)) {
      throw new Error(`SERVERS[${index}].name "${definition.name}" is used twice`);
    }
    names.add(definition.name);
    return definition;
  });
};
