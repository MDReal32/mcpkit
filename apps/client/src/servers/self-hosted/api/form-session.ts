const formSessionPath = (id: string) => `/api/form-sessions/${encodeURIComponent(id)}`;

/** Tells the waiting call that the add form is still open; false once the call no longer waits for it. */
export const pingFormSession = async (id: string) => {
  const response = await fetch(`${formSessionPath(id)}/ping`, { method: "POST" });
  return response.ok;
};

/** Tells the waiting call that the add form is gone; it still arrives while the tab closes. */
export const closeFormSession = (id: string) => navigator.sendBeacon(`${formSessionPath(id)}/close`);
