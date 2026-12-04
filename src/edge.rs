//! Laravel integration for applications that own a Claviron Edge.

use claviron::runtime::{AppState, Register, registry};
use claviron::{Definition, Feature, Role};

/// Laravel support for an existing Edge. Its configuration names the
/// applications that run on the PHP engines.
pub struct Laravel;

impl Feature for Laravel {
    fn define(definition: &mut Definition<'_>) -> registry::Result<()> {
        definition.feature::<claviron_php::Php>()?;
        register(definition.undeclared())
    }
}

/// Start an Edge with Laravel support.
pub struct Edge;

impl Role for Edge {
    type Features = Laravel;
}

/// Install the Laravel config parser and, with `broadcast`, the native
/// broadcaster and its Edge routes. Call during bootstrap after Edge has
/// registered its host registry. This does not start a PHP application.
///
/// A host with its own broadcast catalog can register it before this call.
/// The auth event relay remains available through `crate::auth::register`.
pub fn register(state: &AppState) -> registry::Result<()> {
    #[cfg(feature = "broadcast")]
    {
        claviron_broadcast::edge::register(state)?;
        crate::LaravelBroadcastProvider::register(state)?;
    }
    crate::LaravelConfigProvider::register(state)
}
