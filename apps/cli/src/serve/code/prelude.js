(host) => {
  const unwrap = (reply) => {
    const parsed = JSON.parse(reply);
    if ("error" in parsed) {
      throw new Error(parsed.error);
    }
    return parsed.value;
  };
  const show = (value) => (typeof value === "string" ? value : (JSON.stringify(value) ?? String(value)));
  const log = (...values) => host.log(values.map(show).join(" "));
  globalThis.codemode = Object.freeze({
    servers: async () => unwrap(host.servers()),
    tools: async (server) => unwrap(host.tools(server == null ? null : String(server))),
    call: async (id, args) => unwrap(host.call(String(id), JSON.stringify(args ?? {}))),
    addSite: async (server, site) => unwrap(host.addSite(String(server), JSON.stringify(site ?? {}))),
  });
  globalThis.console = Object.freeze({ log, info: log, warn: log, error: log, debug: log });
};
