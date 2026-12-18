/** The token page of a host the user typed: over HTTPS unless the host says `http://`, or null while it is empty. */
export const tokenPageUrl = (host: string, tokenPage: string) => {
  const address = host.trim().replace(/^https:\/\//, "").replace(/\/+$/, "");
  if (address === "" || address === "http:") {
    return null;
  }
  return address.startsWith("http://") ? `${address}${tokenPage}` : `https://${address}${tokenPage}`;
};
