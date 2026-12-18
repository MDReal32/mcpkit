use crate::serve::{Gateway, ServeError};

use super::site_target::SiteTarget;

/// Every self-hosted site the user added whose version runs the local program. Sites on a version with a published
/// OpenAPI file are left out until those tools exist.
pub fn local_sites(gateway: &Gateway) -> Result<Vec<SiteTarget<'_>>, ServeError> {
    let mut found = Vec::new();
    for definition in &gateway.web.definitions {
        let Some(products) = &definition.self_hosted else {
            continue;
        };
        for (site, hosts) in gateway.web.store.self_hosted(&definition.name)? {
            for product in products {
                let Some(host) = hosts.get(&product.name) else {
                    continue;
                };
                if product.uses_openapi(&host.version) == Some(true) {
                    continue;
                }
                found.push(SiteTarget {
                    name: format!("{}/{site}", product.name),
                    definition,
                    product,
                    host: host.clone(),
                });
            }
        }
    }
    Ok(found)
}
