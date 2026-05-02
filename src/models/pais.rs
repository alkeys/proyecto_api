use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/** Tabla de pais asociada a una persona */
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Pais {
    pub id: i32,
    pub name: String,
    pub id_persona: i32,
}

/** Modelo para crear un pais (sin id autogenerado) */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NuevoPais {
    pub name: String,
    pub id_persona: i32,
}

/** Modelo para actualizar un pais por id */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActualizarPais {
    pub name: String,
    pub id_persona: i32,
}