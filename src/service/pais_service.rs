use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use crate::models::pais::{ActualizarPais, NuevoPais, Pais};
use crate::repository::PaisRepository;


pub async fn obtener_paises(State(pool): State<PgPool>) -> Json<Vec<crate::models::pais::Pais>> {
    let repo = PaisRepository::new(pool);
    match repo.obtener_paises().await {
        Ok(paises) => Json(paises),
        Err(_) => Json(vec![]),
    }
}

pub async fn crear_pais(State(pool): State<PgPool>,Json(nuevo_pais): Json<NuevoPais>,
) -> Json<crate::models::pais::Pais> {
    let repo = PaisRepository::new(pool);
    match repo.crear_pais(nuevo_pais).await {
        Ok(pais) => Json(pais),
        Err(_) => Json(Pais {
            id: 0,
            name: "Error al crear el pais".to_string(),
            id_persona: 0,
        }),
    }
}

pub async fn eliminar_pais(State(pool): State<PgPool>, Json(id_pais): Json<i32>) -> Json<bool> {
    let repo = PaisRepository::new(pool);
    match repo.eliminar_pais(id_pais).await {
        Ok(_) => Json(true),
        Err(_) => Json(false),
    }
}

pub async fn eliminar_pais_por_id(
    State(pool): State<PgPool>,
    Path(id_pais): Path<i32>,
) -> Json<bool> {
    let repo = PaisRepository::new(pool);
    match repo.eliminar_pais(id_pais).await {
        Ok(_) => Json(true),
        Err(_) => Json(false),
    }
}

pub async fn actualizar_pais(State(pool): State<PgPool>, Json(pais_actualizado): Json<crate::models::pais::Pais>) -> Json<crate::models::pais::Pais> {
    let repo = PaisRepository::new(pool);
    let id = pais_actualizado.id;
    let nuevo_pais = NuevoPais {
        name: pais_actualizado.name,
        id_persona: pais_actualizado.id_persona,
    };

    match repo.actualizar_pais(id, nuevo_pais).await {
        Ok(pais) => Json(pais),
        Err(_) => Json(Pais {
            id: 0,
            name: "Error al actualizar el pais".to_string(),
            id_persona: 0,
        }),
    }
}

pub async fn actualizar_pais_por_id(
    State(pool): State<PgPool>,
    Path(id_pais): Path<i32>,
    Json(pais_actualizado): Json<ActualizarPais>,
) -> Json<crate::models::pais::Pais> {
    let repo = PaisRepository::new(pool);
    let nuevo_pais = NuevoPais {
        name: pais_actualizado.name,
        id_persona: pais_actualizado.id_persona,
    };

    match repo.actualizar_pais(id_pais, nuevo_pais).await {
        Ok(pais) => Json(pais),
        Err(_) => Json(Pais {
            id: 0,
            name: "Error al actualizar el pais".to_string(),
            id_persona: 0,
        }),
    }
}



