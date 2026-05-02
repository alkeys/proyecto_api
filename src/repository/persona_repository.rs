use sqlx::{PgPool, Row};
use crate::models::persona::{NuevaPersona, Persona};

pub struct PersonaRepository {
    pool: PgPool,
}

impl PersonaRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn obtener_personas(&self) -> sqlx::Result<Vec<Persona>> {
        let filas = sqlx::query("SELECT id, name, apellido FROM persona")
            .fetch_all(&self.pool)
            .await?;

        let personas = filas
            .into_iter()
            .map(|fila| Persona {
                id: fila.get("id"),
                name: fila.get("name"),
                apellido: fila.get("apellido"),
            })
            .collect();

        Ok(personas)
    }

    pub async fn crear_persona(&self, nueva_persona: NuevaPersona) -> sqlx::Result<Persona> {
        let fila = sqlx::query(
            "INSERT INTO persona (name, apellido) VALUES ($1, $2) RETURNING id, name, apellido",
        )
        .bind(nueva_persona.name)
        .bind(nueva_persona.apellido)
        .fetch_one(&self.pool)
        .await?;

        Ok(Persona {
            id: fila.get("id"),
            name: fila.get("name"),
            apellido: fila.get("apellido"),
        })
    }

    pub async fn eliminar_persona(&self, id: i32) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM persona WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn actualizar_persona(&self, id: i32, nueva_persona: NuevaPersona) -> sqlx::Result<Persona> {
        let fila = sqlx::query(
            "UPDATE persona SET name = $1, apellido = $2 WHERE id = $3 RETURNING id, name, apellido",
        )
        .bind(nueva_persona.name)
        .bind(nueva_persona.apellido)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(Persona {
            id: fila.get("id"),
            name: fila.get("name"),
            apellido: fila.get("apellido"),
        })
    }
}
