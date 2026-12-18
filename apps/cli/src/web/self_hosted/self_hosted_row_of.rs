use usemcpkit_manifest::ServerDefinition;

use super::consts::CONNECTED;
use super::host_row::HostRow;
use super::product_row::ProductRow;
use super::self_hosted_row::SelfHostedRow;
use super::site_row::SiteRow;
use super::tools_of::tools_of;
use crate::web::{WebApp, WebError};

/// The self-hosted part of a server's row, or `None` when the server has no self-hosted products.
pub fn self_hosted_row_of<'a>(
    app: &WebApp,
    definition: &'a ServerDefinition,
) -> Result<Option<SelfHostedRow<'a>>, WebError> {
    let Some(products) = &definition.self_hosted else {
        return Ok(None);
    };
    let sites = app
        .store
        .self_hosted(&definition.name)?
        .into_iter()
        .map(|(name, site)| SiteRow {
            name,
            hosts: site
                .into_iter()
                .map(|(product, stored)| HostRow {
                    tools: tools_of(products, &product, &stored.version, stored.mcp),
                    product,
                    host: stored.host,
                    version: stored.version,
                    state: CONNECTED,
                })
                .collect(),
        })
        .collect();
    Ok(Some(SelfHostedRow {
        products: products
            .iter()
            .map(|product| ProductRow {
                name: &product.name,
                title: &product.title,
                token_pages: &product.token_pages,
            })
            .collect(),
        sites,
    }))
}
