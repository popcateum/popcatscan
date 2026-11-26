use crate::api::Config;
use axum::{Router, routing::get};
mod activity;
mod approvals;
mod signatures;

pub fn router() -> Router<Config> {
    Router::new()
        .route("/api/services/approvals", get(approvals::list))
        .route("/api/services/messages", get(activity::messages))
        .route("/api/services/advanced-filter", get(activity::filter))
        .route(
            "/api/services/signatures",
            get(signatures::list).post(signatures::publish),
        )
}
