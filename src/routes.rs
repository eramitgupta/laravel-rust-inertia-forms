//! The package's routes, in the web group so they share the session and the CSRF check.

use laravel::http::middleware::Throttle;
use laravel::routing::Router;

use crate::config::Config;
use crate::http::handlers::{remote_searches, step_validations};

pub(crate) fn web(route: &mut Router, config: &Config) {
    route
        .post(&path(&config.search_uri), remote_searches::store)
        .middleware(Throttle::per_minute(config.search_per_minute).bucket("inertia-forms.search"));
    route
        .post(&path(&config.wizard_uri), step_validations::store)
        .middleware(Throttle::per_minute(config.wizard_per_minute).bucket("inertia-forms.validate-step"));
}

fn path(uri: &str) -> String {
    format!("/{}", uri.trim_start_matches('/'))
}
