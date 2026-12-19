use axum::Router;
use axum::extract::DefaultBodyLimit;
use ostrakon_web::{require_origin, security_headers};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::StaffState;
use crate::routes::{appeals, audit, auth, entries, hosts, review, submitters};

#[derive(OpenApi)]
#[openapi(
    info(title = "OstrakonDB staff", description = "The review console's API."),
    components(schemas(hosts::List))
)]
struct Doc;

fn parts() -> (Router<StaffState>, utoipa::openapi::OpenApi) {
    OpenApiRouter::with_openapi(Doc::openapi())
        .routes(routes!(auth::login))
        .routes(routes!(auth::me))
        .routes(routes!(auth::setup))
        .routes(routes!(auth::verify))
        .routes(routes!(auth::logout))
        .routes(routes!(review::overview))
        .routes(routes!(review::queue))
        .routes(routes!(review::claim))
        .routes(routes!(review::image))
        .routes(routes!(review::decide))
        .routes(routes!(appeals::list))
        .routes(routes!(appeals::image))
        .routes(routes!(appeals::decide))
        .routes(routes!(entries::find))
        .routes(routes!(entries::revoke))
        .routes(routes!(entries::partner))
        .routes(routes!(submitters::list))
        .routes(routes!(submitters::approve))
        .routes(routes!(audit::page))
        .routes(routes!(hosts::list, hosts::add))
        .routes(routes!(hosts::remove))
        .split_for_parts()
}

/// Every route accepts state-changing requests only from the console's own origin.
pub fn router(state: StaffState) -> Router {
    let (routes, _) = parts();
    let routes = routes.layer(axum::middleware::from_fn_with_state(state.clone(), require_origin::<StaffState>));
    security_headers(routes.layer(DefaultBodyLimit::max(64 * 1024)).with_state(state))
}

#[must_use]
pub fn openapi() -> utoipa::openapi::OpenApi {
    let mut doc = parts().1;
    ostrakon_web::qualify_operation_ids(&mut doc);
    doc
}
