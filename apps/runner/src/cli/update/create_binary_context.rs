use usemcpkit_binary::BinaryContext;

/// This process's target, variables, usemcpkit home and executable, with a client for the npm registry.
pub fn create_binary_context() -> Result<BinaryContext, String> {
    BinaryContext::from_process().map_err(|error| error.0)
}
