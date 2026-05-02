use axum::routing::{delete, get, post, put};
use axum::Router;
use sqlx::PgPool;
use crate::service::persona_service::{
    actualizar_persona_por_id,
    actualizar_persona,
    crear_persona,
    eliminar_persona_por_id,
    obtener_personas,
};

pub fn persona_router(pool: PgPool) -> Router {
    Router::new()
        .route("/api/personas", get(obtener_personas))
        .route("/api/personas", post(crear_persona))
        .route("/api/personas/{id}", delete(eliminar_persona_por_id))
        .route("/api/personas/{id}", put(actualizar_persona_por_id))
        .route("/api/personas", put(actualizar_persona))
        .with_state(pool)
}
