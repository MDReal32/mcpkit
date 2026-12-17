import type { SelfHostedProduct } from "./self-hosted-product";
import type { SelfHostedSite } from "./self-hosted-site";

export interface SelfHosted {
  products: SelfHostedProduct[];
  sites: SelfHostedSite[];
}
