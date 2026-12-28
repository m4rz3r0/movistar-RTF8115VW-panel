//! Base de datos SQLite del panel.

use sqlx::{
    SqlSafeStr, SqlitePool,
    migrate::{Migration, MigrationType, Migrator},
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{borrow::Cow, path::Path, time::Duration};

/// Las migraciones de `migrations/`, incrustadas: nombre del fichero y SQL.
/// Una nueva se añade aquí (la prueba `migraciones_todas` lo comprueba).
macro_rules! migraciones {
    ($($fichero:literal),* $(,)?) => {
        const MIGRACIONES: &[(&str, &str)] =
            &[$(($fichero, include_str!(concat!("../migrations/", $fichero)))),*];
    };
}

migraciones!(
    "0001_init.sql",
    "0002_login_attempts_ms.sql",
    "0004_cambios.sql",
    "0005_cambios_base_y_deshacer.sql",
    "0006_cambios_ids_antes.sql",
    "0007_instancia.sql",
    "0008_fotos.sql",
    "0009_sesiones_reautenticacion.sql",
    "0010_cambio_pasos.sql",
    "0011_modo_vista.sql",
    "0012_reveals_ajuste.sql",
    "0013_tema.sql",
    "0014_cola_de_cambios.sql",
    "0015_causa_de_los_cortes.sql",
);

/// El migrador de las migraciones incrustadas, igual que el de
/// `sqlx::migrate!` (versión y descripción del nombre del fichero, suma
/// del SQL tal cual, `-- no-transaction`): una base ya migrada lo reconoce.
/// Sin la macro no se compilan sqlx ni SQLite otra vez para el equipo que
/// compila.
pub fn migrador() -> Migrator {
    Migrator::with_migrations(
        MIGRACIONES
            .iter()
            .map(|(fichero, sql)| {
                let (version, descripcion) = fichero
                    .trim_end_matches(".sql")
                    .split_once('_')
                    .expect("migración <versión>_<descripción>.sql");
                Migration::new(
                    version.parse().expect("versión de la migración"),
                    Cow::Owned(descripcion.replace('_', " ")),
                    MigrationType::Simple,
                    sql.into_sql_str(),
                    sql.starts_with("-- no-transaction"),
                )
            })
            .collect(),
    )
}

/// Abre (o crea) la base de datos en `path` y aplica las migraciones
/// pendientes de `migrations/`.
pub async fn open(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await?;
    // La migración 0012 (columnas `ajuste` y `cambio_id` de `reveals`) se
    // quedó sin uso cuando ver un secreto dejó de anotarse;
    // no se quita porque las bases que ya la aplicaron no arrancarían sin
    // ella (y no se toca su texto: `sqlx` comprueba su suma).
    let mut migrador = migrador();
    // Tras volver a esta versión desde una posterior, sus migraciones no
    // impiden arrancar (solo añaden: lo de aquí sigue igual).
    migrador.set_ignore_missing(true);
    migrador.run(&pool).await?;
    crate::dispositivos::servidor::crear_tabla(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada fichero de `migrations/` está en [`MIGRACIONES`], en orden.
    #[test]
    fn migraciones_todas() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let mut ficheros: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|f| f.ends_with(".sql"))
            .collect();
        ficheros.sort();
        let incrustadas: Vec<&str> = MIGRACIONES.iter().map(|(f, _)| *f).collect();
        assert_eq!(ficheros, incrustadas);
    }

    /// Lo mismo que leería `sqlx` de la carpeta (como hacía `migrate!`):
    /// versión, descripción, tipo, suma y `no_tx`. Si no, una base ya
    /// migrada no arrancaría («migration … was previously applied but has
    /// been modified»).
    #[tokio::test]
    async fn igual_que_las_de_la_carpeta() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
        let carpeta = Migrator::new(dir.as_path()).await.unwrap();
        let nuestras = migrador();
        let ver = |m: &Migrator| {
            m.iter()
                .map(|x| {
                    (
                        x.version,
                        x.description.to_string(),
                        x.migration_type,
                        x.checksum.to_vec(),
                        x.no_tx,
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(ver(&carpeta), ver(&nuestras));
        assert_eq!(ver(&nuestras).len(), MIGRACIONES.len());
    }
}
