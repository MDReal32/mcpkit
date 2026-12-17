export const failureOf = async (response: Response) => new Error(await response.text());
