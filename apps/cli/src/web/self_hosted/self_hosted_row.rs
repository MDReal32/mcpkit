use serde::Serialize;

use super::product_row::ProductRow;
use super::site_row::SiteRow;

/// The self-hosted part of a server row: the products a site can have and the sites the user added.
#[derive(Debug, Serialize)]
pub struct SelfHostedRow<'a> {
    pub products: Vec<ProductRow<'a>>,
    pub sites: Vec<SiteRow>,
}
