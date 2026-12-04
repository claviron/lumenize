//! Laravel integration for Claviron hosts, independent of their boot composition.
//!
//! Authentication, broadcasting, PHP configuration evaluation and console
//! execution each have their own module and registration boundary.
//! Importing this library does not register services or start a PHP application.
//! The optional `runner` feature adds a single-application serving composition.
//! `cli` supplies an independent Artisan entry and, with `runner`, launch parsing.

pub use claviron;
#[cfg(feature = "axum")]
pub use claviron::axum;
#[cfg(feature = "runner")]
pub use claviron::package;
#[cfg(all(feature = "runner", feature = "axum"))]
pub use claviron::pipeline::routing::{Routable, register_routable};
#[cfg(feature = "runner")]
pub use claviron::runtime::{FleetName, Register, WorkerCount};
#[cfg(feature = "runner")]
pub use claviron_php::PhpRunner;
#[cfg(all(feature = "runner", feature = "axum"))]
pub use claviron_runner::register_router;
#[cfg(feature = "runner")]
pub use claviron_runner::{
    AppRequest, AppResponse, Owner, register_router_with,
};
#[cfg(feature = "runner")]
pub use options::{Configuration, Options, PhpConfigParserOptions};
#[cfg(feature = "runner")]
pub use runner::Runner;

#[cfg(feature = "runner")]
pub type Error = Box<dyn std::error::Error + Send + Sync>;
#[cfg(feature = "runner")]
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(feature = "runner")]
mod application;
pub mod artisan;
#[cfg(feature = "auth")]
pub mod auth;
#[cfg(feature = "broadcast")]
pub mod broadcast;
#[cfg(feature = "cli")]
pub mod cli;
pub mod congif;
#[cfg(feature = "edge")]
pub mod edge;
#[cfg(feature = "runner")]
mod options;
#[cfg(feature = "runner")]
mod runner;
#[cfg(feature = "watch")]
mod watch;
/// Laravel on an Edge, as one feature: the PHP engines, the Laravel
/// configuration parser and, with `broadcast`, the native broadcaster and its
/// Edge routes. It starts no PHP application; the Edge's own configuration
/// names the applications it hosts.
#[cfg(feature = "edge")]
pub struct Edge;

#[cfg(feature = "edge")]
impl claviron::Feature for Edge {
    fn define(
        definition: &mut claviron::Definition<'_>
    ) -> claviron::runtime::registry::Result<()> {
        definition.feature::<claviron_php::Php>()?;
        edge::register(definition.undeclared())
    }
}

/// A binary may start from it: `lumenize::Edge::from_args(...)`.
#[cfg(feature = "edge")]
impl claviron::Role for Edge {}

#[cfg(feature = "broadcast")]
pub use broadcast::LaravelBroadcastProvider;
pub use congif::LaravelConfigProvider;
