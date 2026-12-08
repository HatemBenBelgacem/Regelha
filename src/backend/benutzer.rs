//! Benutzerverwaltung: Konten anlegen, Rolle und Status ändern, Passwort zurücksetzen, löschen.
//! Alles ausser `AendereEigenesPasswort` ist nur für Administratoren erlaubt.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(feature = "ssr")]
use crate::backend::auth::{
    pruefe_benutzername, pruefe_passwort, require_admin, require_current_user,
    store::USERS_MEMORY,
};

/// Ein Benutzerkonto, wie es die Benutzerverwaltung anzeigt (ohne Passwort-Hash).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Benutzer {
    pub id: Uuid,
    pub benutzername: String,
    pub ist_admin: bool,
    pub aktiv: bool,
}

#[cfg(feature = "ssr")]
fn lock_fehler<T>(_: T) -> ServerFnError {
    ServerFnError::new("Speicher-Lock fehlgeschlagen")
}

#[cfg(feature = "ssr")]
fn nicht_gefunden() -> ServerFnError {
    ServerFnError::new("Benutzer nicht gefunden.")
}

#[server(
    GetBenutzerListe,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "get_benutzer_liste"
)]
pub async fn get_benutzer_liste() -> Result<Vec<Benutzer>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::{PgPool, Row};

        require_admin().await?;

        if let Some(pool) = use_context::<PgPool>() {
            let rows = sqlx::query(
                "SELECT id, benutzername, ist_admin, aktiv FROM benutzer ORDER BY LOWER(benutzername) ASC",
            )
            .fetch_all(&pool)
            .await
            .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?;

            return Ok(rows
                .into_iter()
                .map(|r| Benutzer {
                    id: r.get("id"),
                    benutzername: r.get("benutzername"),
                    ist_admin: r.get("ist_admin"),
                    aktiv: r.get("aktiv"),
                })
                .collect());
        }

        let guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        let mut liste: Vec<Benutzer> = guard
            .iter()
            .map(|u| Benutzer {
                id: u.id,
                benutzername: u.benutzername.clone(),
                ist_admin: u.ist_admin,
                aktiv: u.aktiv,
            })
            .collect();
        liste.sort_by_key(|b| b.benutzername.to_lowercase());
        Ok(liste)
    }
}

#[server(
    AddBenutzer,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "add_benutzer"
)]
pub async fn add_benutzer(
    benutzername: String,
    passwort: String,
    ist_admin: bool,
) -> Result<Benutzer, ServerFnError> {
    let benutzername = benutzername.trim().to_string();
    pruefe_benutzername(&benutzername)?;
    pruefe_passwort(&passwort)?;

    #[cfg(feature = "ssr")]
    {
        use sqlx::PgPool;

        require_admin().await?;

        let neu = Benutzer {
            id: Uuid::new_v4(),
            benutzername,
            ist_admin,
            aktiv: true,
        };
        let hash = crate::backend::auth::run_blocking_hash(passwort).await?;

        if let Some(pool) = use_context::<PgPool>() {
            let res = sqlx::query(
                "INSERT INTO benutzer (id, benutzername, passwort_hash, ist_admin, aktiv) VALUES ($1, $2, $3, $4, TRUE)",
            )
            .bind(neu.id)
            .bind(&neu.benutzername)
            .bind(&hash)
            .bind(neu.ist_admin)
            .execute(&pool)
            .await;

            return match res {
                Ok(_) => Ok(neu),
                Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(
                    ServerFnError::new("Dieser Benutzername ist bereits vergeben."),
                ),
                Err(e) => Err(ServerFnError::new(format!("DB-Fehler (benutzer): {e}"))),
            };
        }

        let mut guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        if guard.iter().any(|u| u.benutzername == neu.benutzername) {
            return Err(ServerFnError::new(
                "Dieser Benutzername ist bereits vergeben.",
            ));
        }
        guard.push(crate::backend::auth::store::StoredUser {
            id: neu.id,
            benutzername: neu.benutzername.clone(),
            passwort_hash: hash,
            ist_admin: neu.ist_admin,
            aktiv: true,
        });
        Ok(neu)
    }
}

/// Ändert Rolle (Administrator) und Status (aktiv) eines Kontos.
/// Das eigene Konto kann man sich nicht selbst entziehen – so bleibt immer ein aktiver Administrator.
#[server(
    UpdateBenutzer,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "update_benutzer"
)]
pub async fn update_benutzer(id: Uuid, ist_admin: bool, aktiv: bool) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::PgPool;

        let admin = require_admin().await?;
        if admin.id == id && (!ist_admin || !aktiv) {
            return Err(ServerFnError::new(
                "Du kannst dir die Administratorrechte nicht selbst entziehen oder dein eigenes Konto deaktivieren.",
            ));
        }

        if let Some(pool) = use_context::<PgPool>() {
            let res = sqlx::query("UPDATE benutzer SET ist_admin = $1, aktiv = $2 WHERE id = $3")
                .bind(ist_admin)
                .bind(aktiv)
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?;
            if res.rows_affected() == 0 {
                return Err(nicht_gefunden());
            }
            return Ok(());
        }

        let mut guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        let user = guard.iter_mut().find(|u| u.id == id).ok_or_else(nicht_gefunden)?;
        user.ist_admin = ist_admin;
        user.aktiv = aktiv;
        Ok(())
    }
}

/// Setzt das Passwort eines Kontos neu (z.B. wenn es vergessen wurde).
#[server(
    SetzeBenutzerPasswort,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "setze_benutzer_passwort"
)]
pub async fn setze_benutzer_passwort(id: Uuid, passwort: String) -> Result<(), ServerFnError> {
    pruefe_passwort(&passwort)?;

    #[cfg(feature = "ssr")]
    {
        use sqlx::PgPool;

        require_admin().await?;
        let hash = crate::backend::auth::run_blocking_hash(passwort).await?;

        if let Some(pool) = use_context::<PgPool>() {
            let res = sqlx::query("UPDATE benutzer SET passwort_hash = $1 WHERE id = $2")
                .bind(&hash)
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?;
            if res.rows_affected() == 0 {
                return Err(nicht_gefunden());
            }
            return Ok(());
        }

        let mut guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        let user = guard.iter_mut().find(|u| u.id == id).ok_or_else(nicht_gefunden)?;
        user.passwort_hash = hash;
        Ok(())
    }
}

/// Löscht ein Konto. In der Datenbank werden alle Daten des Kontos mitgelöscht (ON DELETE CASCADE).
#[server(
    DeleteBenutzer,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "delete_benutzer"
)]
pub async fn delete_benutzer(id: Uuid) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::PgPool;

        let admin = require_admin().await?;
        if admin.id == id {
            return Err(ServerFnError::new(
                "Du kannst dein eigenes Konto nicht löschen.",
            ));
        }

        if let Some(pool) = use_context::<PgPool>() {
            let res = sqlx::query("DELETE FROM benutzer WHERE id = $1")
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?;
            if res.rows_affected() == 0 {
                return Err(nicht_gefunden());
            }
            return Ok(());
        }

        let mut guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        let vorher = guard.len();
        guard.retain(|u| u.id != id);
        if guard.len() == vorher {
            return Err(nicht_gefunden());
        }
        Ok(())
    }
}

/// Jeder angemeldete Benutzer kann sein eigenes Passwort ändern (altes Passwort nötig).
#[server(
    AendereEigenesPasswort,
    "/api",
    input = leptos::server_fn::codec::Json,
    endpoint = "aendere_eigenes_passwort"
)]
pub async fn aendere_eigenes_passwort(
    altes_passwort: String,
    neues_passwort: String,
) -> Result<(), ServerFnError> {
    pruefe_passwort(&neues_passwort)?;

    #[cfg(feature = "ssr")]
    {
        use crate::backend::auth::{run_blocking_hash, run_blocking_verify};
        use sqlx::PgPool;

        let user = require_current_user().await?;

        let gespeichert: String = if let Some(pool) = use_context::<PgPool>() {
            sqlx::query_scalar("SELECT passwort_hash FROM benutzer WHERE id = $1")
                .bind(user.id)
                .fetch_optional(&pool)
                .await
                .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?
                .ok_or_else(nicht_gefunden)?
        } else {
            let guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
            guard
                .iter()
                .find(|u| u.id == user.id)
                .map(|u| u.passwort_hash.clone())
                .ok_or_else(nicht_gefunden)?
        };

        if !run_blocking_verify(user.benutzername.clone(), altes_passwort, gespeichert.clone())
            .await?
        {
            return Err(ServerFnError::new("Das bisherige Passwort ist falsch."));
        }

        let hash = run_blocking_hash(neues_passwort).await?;

        // Nur übernehmen, wenn der Hash inzwischen nicht geändert wurde
        if let Some(pool) = use_context::<PgPool>() {
            let res = sqlx::query(
                "UPDATE benutzer SET passwort_hash = $1 WHERE id = $2 AND passwort_hash = $3",
            )
            .bind(&hash)
            .bind(user.id)
            .bind(&gespeichert)
            .execute(&pool)
            .await
            .map_err(|e| ServerFnError::new(format!("DB-Fehler (benutzer): {e}")))?;
            if res.rows_affected() == 0 {
                return Err(ServerFnError::new(
                    "Das Passwort wurde inzwischen geändert. Bitte erneut versuchen.",
                ));
            }
            return Ok(());
        }

        let mut guard = USERS_MEMORY.lock().map_err(lock_fehler)?;
        match guard
            .iter_mut()
            .find(|u| u.id == user.id && u.passwort_hash == gespeichert)
        {
            Some(u) => {
                u.passwort_hash = hash;
                Ok(())
            }
            None => Err(ServerFnError::new(
                "Das Passwort wurde inzwischen geändert. Bitte erneut versuchen.",
            )),
        }
    }
}
