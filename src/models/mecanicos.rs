use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use rust_decimal::Decimal;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Mecanico {
    pub id_mecanico: i32,
    pub nombre: String,
    pub cargo: Option<String>,
    pub salario: Option<Decimal>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NuevoMecanico {
    pub nombre: String,
    pub cargo: Option<String>,
    pub salario: Option<Decimal>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ActualizarMecanico {
    pub id_mecanico: i32,
    pub nombre: String,
    pub cargo: Option<String>,
    pub salario: Option<Decimal>,
}