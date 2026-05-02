use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use crate::models::persona::{ActualizarPersona, NuevaPersona, Persona};
use crate::repository::PersonaRepository;

pub async fn obtener_personas(State(pool): State<PgPool>) -> Json<Vec<Persona>> {
    let repo = PersonaRepository::new(pool);
    match repo.obtener_personas().await {
        Ok(personas) => Json(personas),
        Err(_) => Json(vec![]),
    }
}

pub async fn crear_persona(
    State(pool): State<PgPool>,
    Json(nueva_persona): Json<NuevaPersona>,
) -> Json<Persona> {
    let repo = PersonaRepository::new(pool);
    match repo.crear_persona(nueva_persona).await {
        Ok(persona) => Json(persona),
        Err(_) => Json(Persona {
            id: 0,
            name: "Error al crear la persona".to_string(),
            apellido: String::new(),
        }),
    }
}

pub async fn eliminar_persona(State(pool): State<PgPool>, Json(id_persona): Json<i32>) -> Json<bool> {
    let repo = PersonaRepository::new(pool);
    match repo.eliminar_persona(id_persona).await {
        Ok(_) => Json(true),
        Err(_) => Json(false),
    }
}

pub async fn eliminar_persona_por_id(
    State(pool): State<PgPool>,
    Path(id_persona): Path<i32>,
) -> Json<bool> {
    let repo = PersonaRepository::new(pool);
    match repo.eliminar_persona(id_persona).await {
        Ok(_) => Json(true),
        Err(_) => Json(false),
    }
}

pub async fn actualizar_persona(
    State(pool): State<PgPool>,
    Json(persona_actualizada): Json<Persona>,
) -> Json<Persona> {
    let repo = PersonaRepository::new(pool);
    let id = persona_actualizada.id;
    let nueva_persona = NuevaPersona {
        name: persona_actualizada.name,
        apellido: persona_actualizada.apellido,
    };

    match repo.actualizar_persona(id, nueva_persona).await {
        Ok(persona) => Json(persona),
        Err(_) => Json(Persona {
            id: 0,
            name: "Error al actualizar la persona".to_string(),
            apellido: String::new(),
        }),
    }
}

pub async fn actualizar_persona_por_id(
    State(pool): State<PgPool>,
    Path(id_persona): Path<i32>,
    Json(persona_actualizada): Json<ActualizarPersona>,
) -> Json<Persona> {
    let repo = PersonaRepository::new(pool);
    let nueva_persona = NuevaPersona {
        name: persona_actualizada.name,
        apellido: persona_actualizada.apellido,
    };

    match repo.actualizar_persona(id_persona, nueva_persona).await {
        Ok(persona) => Json(persona),
        Err(_) => Json(Persona {
            id: 0,
            name: "Error al actualizar la persona".to_string(),
            apellido: String::new(),
        }),
    }
}
