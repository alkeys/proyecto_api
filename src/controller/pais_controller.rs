use axum::{
    routing::{delete, get, post, put},
    Router,
};
use sqlx::PgPool;
use crate::service::pais_service::{
    actualizar_pais,
    actualizar_pais_por_id,
    crear_pais,
    eliminar_pais_por_id,
    obtener_paises,
};

pub fn pais_router(pool: PgPool) -> Router {
    Router::new()
        .route("/api/paises", get(obtener_paises))
        .route("/api/paises", post(crear_pais))
        .route("/api/paises/{id}", delete(eliminar_pais_por_id))
        .route("/api/paises/{id}", put(actualizar_pais_por_id))
        .route("/api/paises", put(actualizar_pais))
        .with_state(pool)
}