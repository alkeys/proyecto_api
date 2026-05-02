use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/** Tabla de persona */
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Persona {
    pub id: i32,
    pub name: String,
    pub apellido: String,
}

/** Modelo para crear una persona (sin id autogenerado) */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NuevaPersona {
    pub name: String,
    pub apellido: String,
}

/** Modelo para actualizar una persona por id */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActualizarPersona {
    pub name: String,
    pub apellido: String,
}
