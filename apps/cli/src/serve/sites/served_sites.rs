use crate::serve::{Gateway, ServeError};
use crate::web::host_url;

use super::site_target::SiteTarget;
use super::site_tools::SiteTools;

/// Every self-hosted site the user added whose tools are served: by the host's own MCP server, or by the local program.
/// Sites whose tools come from a published OpenAPI file are left out until those tools exist.
pub fn served_sites(gateway: &Gateway) -> Result<Vec<SiteTarget<'_>>, ServeError> {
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
                let tools = match (&product.mcp_path, &product.local_program) {
                    (Some(path), _) if host.mcp => SiteTools::Mcp(host_url(&host.host, path)),
                    (_, Some(program)) if product.uses_openapi(&host.version) != Some(true) => {
                        SiteTools::Local(program)
                    }
                    _ => continue,
                };
                found.push(SiteTarget {
                    name: format!("{}/{site}", product.name),
                    definition,
                    product,
                    host: host.clone(),
                    tools,
                });
            }
        }
    }
    Ok(found)
}
