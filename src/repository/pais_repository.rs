use sqlx::{PgPool, Row};
use crate::models::pais::{Pais, NuevoPais};

pub struct PaisRepository {
    pool: PgPool,
}



impl PaisRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Método para obtener todos los países
    pub async fn obtener_paises(&self) -> sqlx::Result<Vec<Pais>> {
        let filas = sqlx::query("SELECT id, name, id_persona FROM pais")
            .fetch_all(&self.pool)
            .await?;

        let paises = filas
            .into_iter()
            .map(|fila| Pais {
                id: fila.get("id"),
                name: fila.get("name"),
                id_persona: fila.get("id_persona"),
            })
            .collect();

        Ok(paises)
    }


    // Método para crear un nuevo país
    pub async fn crear_pais(&self, nuevo_pais: NuevoPais) -> sqlx::Result<Pais> {
        let fila = sqlx::query(
            "INSERT INTO pais (name, id_persona) VALUES ($1, $2) RETURNING id, name, id_persona",
        )
        .bind(nuevo_pais.name)
        .bind(nuevo_pais.id_persona)
        .fetch_one(&self.pool)
        .await?;

        let pais = Pais {
            id: fila.get("id"),
            name: fila.get("name"),
            id_persona: fila.get("id_persona"),
        };

        Ok(pais)
    }


    pub async fn eliminar_pais(&self, id: i32) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM pais WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn actualizar_pais(&self, id: i32, nuevo_pais: NuevoPais) -> sqlx::Result<Pais> {
        let fila = sqlx::query(
            "UPDATE pais SET name = $1, id_persona = $2 WHERE id = $3 RETURNING id, name, id_persona",
        )
        .bind(nuevo_pais.name)
        .bind(nuevo_pais.id_persona)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        let pais = Pais {
            id: fila.get("id"),
            name: fila.get("name"),
            id_persona: fila.get("id_persona"),
        };

        Ok(pais)
    }
}