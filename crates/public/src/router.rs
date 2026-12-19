use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::post;
use ostrakon_web::{require_origin, security_headers};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::PublicState;
use crate::site::{account, appeals, billing, discord, keys, search, session, usage};
use crate::v1::{feed, lookup, stream, submit};

/// JSON bodies are small; image uploads get room for a 10 MB file and its form.
const JSON_LIMIT: usize = 256 * 1024;
const UPLOAD_LIMIT: usize = ostrakon_hashing::MAX_BYTES + 64 * 1024;

#[derive(OpenApi)]
#[openapi(info(title = "OstrakonDB", description = "Confirmed Discord scam domains, links and images."), modifiers(&KeyAuth))]
struct Doc;

struct KeyAuth;

impl Modify for KeyAuth {
    fn modify(&self, doc: &mut utoipa::openapi::OpenApi) {
        let scheme = SecurityScheme::Http(
            HttpBuilder::new().scheme(HttpAuthScheme::Bearer).bearer_format("ost_live_...").build(),
        );
        doc.components.get_or_insert_with(Default::default).add_security_scheme("key", scheme);
    }
}

fn api() -> OpenApiRouter<PublicState> {
    OpenApiRouter::with_openapi(Doc::openapi())
        .routes(routes!(lookup::domain))
        .routes(routes!(lookup::url))
        .routes(routes!(lookup::image))
        .routes(routes!(lookup::batch))
        .routes(routes!(feed::manifest))
        .routes(routes!(feed::changes))
        .routes(routes!(feed::snapshot))
        .routes(routes!(feed::keys))
        .routes(routes!(stream::stream))
        .routes(routes!(submit::submit))
        .routes(routes!(submit::sighting))
        .merge(OpenApiRouter::new().routes(routes!(submit::submit_image)).layer(DefaultBodyLimit::max(UPLOAD_LIMIT)))
}

fn site() -> OpenApiRouter<PublicState> {
    OpenApiRouter::new()
        .routes(routes!(session::known))
        .routes(routes!(session::register))
        .routes(routes!(session::login))
        .routes(routes!(session::logout))
        .routes(routes!(session::confirm))
        .routes(routes!(session::resend))
        .routes(routes!(session::forgot))
        .routes(routes!(session::reset))
        .routes(routes!(account::me))
        .routes(routes!(account::change_password))
        .routes(routes!(account::delete))
        .routes(routes!(keys::list, keys::create))
        .routes(routes!(keys::revoke))
        .routes(routes!(usage::usage))
        .routes(routes!(usage::feed))
        .routes(routes!(usage::submissions))
        .routes(routes!(search::search))
        .routes(routes!(search::image))
        .routes(routes!(search::stats))
        .routes(routes!(appeals::status))
        .routes(routes!(appeals::check_dns))
        .routes(routes!(appeals::mine))
        .routes(routes!(discord::start))
        .routes(routes!(discord::callback))
        .routes(routes!(discord::unlink))
        .routes(routes!(billing::checkout))
        .routes(routes!(billing::portal))
        .merge(OpenApiRouter::new().routes(routes!(appeals::create)).layer(DefaultBodyLimit::max(UPLOAD_LIMIT)))
}

/// The keyed routes, the cookie routes, and one document for both.
fn parts() -> (Router<PublicState>, Router<PublicState>, utoipa::openapi::OpenApi) {
    let (api, mut doc) = api().split_for_parts();
    let (site, site_doc) = site().split_for_parts();
    doc.merge(site_doc);
    (api, site, doc)
}

/// Every route with its layers. Cookie routes only accept state-changing requests from the site's
/// origin; `/v1` uses keys and Polar signs its webhook, so neither needs that check.
pub fn router(state: PublicState) -> Router {
    let (api, site, _) = parts();
    let site = site.layer(axum::middleware::from_fn_with_state(state.clone(), require_origin::<PublicState>));
    let webhook = Router::new().route("/polar/webhook", post(billing::webhook));
    security_headers(api.merge(site).merge(webhook).layer(DefaultBodyLimit::max(JSON_LIMIT)).with_state(state))
}

/// The `OpenAPI` document, for generating the client.
#[must_use]
pub fn openapi() -> utoipa::openapi::OpenApi {
    let mut doc = parts().2;
    ostrakon_web::qualify_operation_ids(&mut doc);
    doc
}
