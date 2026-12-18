import type { TokenPage } from "./token-page";

export interface SelfHostedProduct {
  name: string;
  title: string;
  tokenPages: TokenPage[];
}
