const body = document.getElementById("servers");
const notice = document.getElementById("notice");

const cell = (text) => {
  const element = document.createElement("td");
  element.textContent = text;
  return element;
};

const connect = async (server) => {
  const response = await fetch(`/api/servers/${encodeURIComponent(server.name)}/connect`, { method: "POST" });
  if (!response.ok) {
    throw new Error(await response.text());
  }
  window.location.assign((await response.json()).url);
};

const showError = (error) => {
  notice.textContent = String(error.message ?? error);
  notice.hidden = false;
};

const render = (servers) => {
  body.replaceChildren(
    ...servers.map((server) => {
      const row = document.createElement("tr");
      const action = document.createElement("td");
      const button = document.createElement("button");
      button.textContent = server.state === "connected" ? "Reconnect" : "Connect";
      button.addEventListener("click", () => connect(server).catch(showError));
      action.append(button);
      row.append(cell(server.title), cell(server.section), cell(server.auth), cell(server.state), action);
      return row;
    }),
  );
};

const load = async () => {
  const response = await fetch("/api/servers");
  if (!response.ok) {
    throw new Error(await response.text());
  }
  render(await response.json());
};

const failure = new URLSearchParams(window.location.search).get("error");
if (failure) {
  showError(new Error(failure));
  window.history.replaceState(null, "", "/");
}

load().catch(showError);
