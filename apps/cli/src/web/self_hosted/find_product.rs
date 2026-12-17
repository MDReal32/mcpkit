use usemcpkit_manifest::SelfHostedProduct;

use crate::web::WebError;

/// The self-hosted product with a name.
pub fn find_product<'a>(products: &'a [SelfHostedProduct], name: &str) -> Result<&'a SelfHostedProduct, WebError> {
    products
        .iter()
        .find(|product| product.name == name)
        .ok_or_else(|| WebError::BadRequest(format!("there is no self-hosted product {name}")))
}
