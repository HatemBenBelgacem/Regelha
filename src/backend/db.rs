use leptos::logging::log;
use sqlx::{migrate::MigrateDatabase, postgres::PgPoolOptions, PgPool, Postgres};

pub async fn init_db_pool() -> Option<PgPool> {
    if let Ok(database_url) = std::env::var("DATABASE_URL") {
        match Postgres::database_exists(&database_url).await {
            Ok(false) => {
                log!("Datenbank existiert noch nicht – erstelle Datenbank automatisch...");
                if let Err(err) = Postgres::create_database(&database_url).await {
                    log!("Warnung: Datenbank konnte nicht automatisch angelegt werden ({err}).");
                } else {
                    log!("Datenbank erfolgreich angelegt.");
                }
            }
            Ok(true) => {}
            Err(err) => {
                log!("Warnung: Prüfung der Datenbank fehlgeschlagen ({err}).");
            }
        }

        match PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
        {
            Ok(pool) => {
                if let Err(err) = run_schema_init(&pool).await {
                    log!("Warnung: Tabellen konnten nicht initialisiert werden: {err}");
                } else {
                    log!("PostgreSQL-Verbindung und Tabellen (benutzer, buchungen, fixkosten, kategorien, aufgaben, kontakte, schulden, schuldenpositionen, chat, rel_benutzer_chat, nachricht) bereit.");
                }
                Some(pool)
            }
            Err(err) => {
                log!("Warnung: Konnte keine Verbindung zu PostgreSQL herstellen ({err}). Nutze In-Memory-Speicher.");
                None
            }
        }
    } else {
        log!("Hinweis: Keine DATABASE_URL gesetzt. Server nutzt In-Memory-Speicher.");
        None
    }
}

async fn run_schema_init(pool: &PgPool) -> Result<(), sqlx::Error> {
    // 1. Tabelle `benutzer` zuerst erstellen (1-Seite der N:1-Relation)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS benutzer (
            id UUID PRIMARY KEY,
            benutzername TEXT UNIQUE NOT NULL,
            passwort_hash TEXT NOT NULL
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Benutzerverwaltung: Rolle (Administrator) und Status (aktiv/deaktiviert), rückwärtskompatibel ergänzt
    sqlx::query(
        r#"
        ALTER TABLE benutzer
            ADD COLUMN IF NOT EXISTS ist_admin BOOLEAN NOT NULL DEFAULT FALSE,
            ADD COLUMN IF NOT EXISTS aktiv BOOLEAN NOT NULL DEFAULT TRUE;
        "#,
    )
    .execute(pool)
    .await?;

    // Admin-Konto "admin". Ist ADMIN_PASSWORD gesetzt, gilt es als maßgeblich und wird bei jedem Start übernommen.
    // Ohne ADMIN_PASSWORD wird das Konto nur angelegt, wenn es fehlt. Bestehende Passwörter bleiben unverändert.
    let default_admin_id = crate::backend::auth::default_admin_uuid();
    if let Some(passwort) = crate::backend::auth::admin_passwort_aus_env() {
        let hash = crate::backend::auth::hash_password(&passwort);
        sqlx::query(
            r#"
            INSERT INTO benutzer (id, benutzername, passwort_hash)
            VALUES ($1, $2, $3)
            ON CONFLICT (benutzername) DO UPDATE SET passwort_hash = EXCLUDED.passwort_hash;
            "#,
        )
        .bind(default_admin_id)
        .bind("admin")
        .bind(hash)
        .execute(pool)
        .await?;
    } else if let Some(passwort) = crate::backend::auth::dev_standardpasswort("admin") {
        let hash = crate::backend::auth::hash_password(passwort);
        sqlx::query(
            r#"
            INSERT INTO benutzer (id, benutzername, passwort_hash)
            VALUES ($1, $2, $3)
            ON CONFLICT (benutzername) DO NOTHING;
            "#,
        )
        .bind(default_admin_id)
        .bind("admin")
        .bind(hash)
        .execute(pool)
        .await?;
    } else {
        log!("Warnung: ADMIN_PASSWORD ist nicht gesetzt. Das Konto \"admin\" wird nicht angelegt oder geändert.");
    }

    // Gibt es keinen aktiven Administrator (z.B. nach dem Update), wird das Konto "admin" Administrator.
    sqlx::query(
        r#"
        UPDATE benutzer SET ist_admin = TRUE, aktiv = TRUE
        WHERE benutzername = 'admin'
          AND NOT EXISTS (SELECT 1 FROM benutzer WHERE ist_admin AND aktiv);
        "#,
    )
    .execute(pool)
    .await?;

    // Beispiel-Chatteilnehmer nur in der Entwicklung anlegen, falls sie fehlen
    for (uid_u128, uname) in [
        (0x00000000_0000_4000_8000_000000000002u128, "anna"),
        (0x00000000_0000_4000_8000_000000000003u128, "lukas"),
    ] {
        let Some(passwort) = crate::backend::auth::dev_standardpasswort(uname) else {
            continue;
        };
        let uid = uuid::Uuid::from_u128(uid_u128);
        let uhash = crate::backend::auth::hash_password(passwort);
        sqlx::query(
            r#"
            INSERT INTO benutzer (id, benutzername, passwort_hash)
            VALUES ($1, $2, $3)
            ON CONFLICT (benutzername) DO NOTHING;
            "#,
        )
        .bind(uid)
        .bind(uname)
        .bind(uhash)
        .execute(pool)
        .await?;
    }

    // ID des "admin"-Benutzers für die Migration bestehender Datensätze. Fehlt das Konto, bleibt die Migration leer.
    let admin_id: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT id FROM benutzer WHERE benutzername = 'admin'")
            .fetch_optional(pool)
            .await?;

    // 2. Tabelle `buchungen` mit N:1-Fremdschlüssel `benutzer_id` zur Tabelle `benutzer`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS buchungen (
            id UUID PRIMARY KEY,
            buchungstext TEXT NOT NULL,
            betrag DOUBLE PRECISION NOT NULL,
            art TEXT NOT NULL,
            erstellt_am DATE NOT NULL DEFAULT CURRENT_DATE,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        ALTER TABLE buchungen
        ADD COLUMN IF NOT EXISTS erstellt_am DATE NOT NULL DEFAULT CURRENT_DATE;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        ALTER TABLE buchungen
        ADD COLUMN IF NOT EXISTS benutzer_id UUID REFERENCES benutzer(id) ON DELETE CASCADE;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("UPDATE buchungen SET benutzer_id = $1 WHERE benutzer_id IS NULL;")
        .bind(admin_id)
        .execute(pool)
        .await?;

    sqlx::query("ALTER TABLE buchungen ALTER COLUMN benutzer_id SET NOT NULL;")
        .execute(pool)
        .await?;

    // 3. Tabelle `fixkosten` mit N:1-Fremdschlüssel `benutzer_id` zur Tabelle `benutzer`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS fixkosten (
            id UUID PRIMARY KEY,
            buchungstext TEXT NOT NULL,
            betrag DOUBLE PRECISION NOT NULL,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        ALTER TABLE fixkosten
        ADD COLUMN IF NOT EXISTS benutzer_id UUID REFERENCES benutzer(id) ON DELETE CASCADE;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("UPDATE fixkosten SET benutzer_id = $1 WHERE benutzer_id IS NULL;")
        .bind(admin_id)
        .execute(pool)
        .await?;

    sqlx::query("ALTER TABLE fixkosten ALTER COLUMN benutzer_id SET NOT NULL;")
        .execute(pool)
        .await?;

    // Erweiterung Fixkosten: Beginndatum, Kündigungsfrist (Monate), Zahlungsperiode und Status
    for statement in [
        // Bestehende Einträge erhalten ein frühes Beginndatum, damit sie in vergangenen Monaten weiter zählen
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS beginndatum DATE;",
        "UPDATE fixkosten SET beginndatum = DATE '2000-01-01' WHERE beginndatum IS NULL;",
        "ALTER TABLE fixkosten ALTER COLUMN beginndatum SET DEFAULT CURRENT_DATE;",
        "ALTER TABLE fixkosten ALTER COLUMN beginndatum SET NOT NULL;",
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS kuendigungsfrist_monate INTEGER NOT NULL DEFAULT 0;",
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS zahlungsperiode TEXT NOT NULL DEFAULT 'Monatlich';",
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS status TEXT NOT NULL DEFAULT 'Aktiv';",
    ] {
        sqlx::query(statement).execute(pool).await?;
    }

    // 3b. Tabelle `kategorien` (Felder: name) mit N:1-Relation zur Tabelle `benutzer`.
    // Kategorien werden in den Einstellungen verwaltet und ordnen Fixkosten und Fixeinnahmen zu.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS kategorien (
            id UUID PRIMARY KEY,
            name TEXT NOT NULL,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Pro Benutzer gibt es jeden Namen nur einmal (Groß- und Kleinschreibung egal)
    sqlx::query(
        "CREATE UNIQUE INDEX IF NOT EXISTS kategorien_benutzer_name_uidx ON kategorien (benutzer_id, LOWER(name));",
    )
    .execute(pool)
    .await?;

    // Fixkosten erhalten eine Art (Ausgabe = Fixkosten, Einnahme = Fixeinnahme) und optional eine Kategorie.
    // Bestehende Einträge werden zu Ausgaben ohne Kategorie. ON DELETE RESTRICT: Eine verwendete Kategorie kann nicht gelöscht werden.
    for statement in [
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS art TEXT NOT NULL DEFAULT 'Ausgabe';",
        "ALTER TABLE fixkosten ADD COLUMN IF NOT EXISTS kategorie_id UUID REFERENCES kategorien(id) ON DELETE RESTRICT;",
        "CREATE INDEX IF NOT EXISTS fixkosten_kategorie_id_idx ON fixkosten (kategorie_id);",
    ] {
        sqlx::query(statement).execute(pool).await?;
    }

    // 4. Tabelle `aufgaben` (Felder: beschreibung, datum, erledigt) mit N:1-Relation zur Tabelle `benutzer`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS aufgaben (
            id UUID PRIMARY KEY,
            beschreibung TEXT NOT NULL,
            datum DATE NOT NULL DEFAULT CURRENT_DATE,
            erledigt BOOLEAN NOT NULL DEFAULT FALSE,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        ALTER TABLE aufgaben
        ADD COLUMN IF NOT EXISTS erledigt BOOLEAN NOT NULL DEFAULT FALSE;
        "#,
    )
    .execute(pool)
    .await?;

    // 5. Tabelle `chat`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS chat (
            id UUID PRIMARY KEY,
            name TEXT NOT NULL,
            ist_gruppe BOOLEAN NOT NULL DEFAULT FALSE,
            erstellt_am TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 6. Tabelle `rel_benutzer_chat` (M:N-Beziehung zwischen `benutzer` und `chat`)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rel_benutzer_chat (
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE,
            chat_id UUID NOT NULL REFERENCES chat(id) ON DELETE CASCADE,
            beitritt_am TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            PRIMARY KEY (benutzer_id, chat_id)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 7. Tabelle `nachricht` (Benutzer - Nachricht 1:N, Chat - Nachricht 1:N)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS nachricht (
            id UUID PRIMARY KEY,
            chat_id UUID NOT NULL REFERENCES chat(id) ON DELETE CASCADE,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE,
            inhalt TEXT NOT NULL DEFAULT '',
            anhang_name TEXT,
            anhang_typ TEXT,
            anhang_daten TEXT,
            erstellt_am TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 8. Tabelle `chat_lesestand` (zuletzt gelesene Nachricht je Benutzer und Chat, für Ungelesen-Zähler)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS chat_lesestand (
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE,
            chat_id UUID NOT NULL REFERENCES chat(id) ON DELETE CASCADE,
            letzte_nachricht_id UUID,
            PRIMARY KEY (benutzer_id, chat_id)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 9. Tabelle `push_abo` (Geräte für Push-Benachrichtigungen, je ein Eintrag pro Browser-Abo)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS push_abo (
            endpoint TEXT PRIMARY KEY,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE,
            p256dh TEXT NOT NULL,
            auth TEXT NOT NULL,
            erstellt_am TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 10. Tabelle `kontakte` (Felder: vorname, nachname) mit N:1-Relation zur Tabelle `benutzer`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS kontakte (
            id UUID PRIMARY KEY,
            vorname TEXT NOT NULL,
            nachname TEXT NOT NULL DEFAULT '',
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 11. Tabelle `schulden` (Felder: datum, grund, betrag) mit N:1-Relation zur Tabelle `benutzer`
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS schulden (
            id UUID PRIMARY KEY,
            datum DATE NOT NULL DEFAULT CURRENT_DATE,
            grund TEXT NOT NULL,
            betrag DOUBLE PRECISION NOT NULL,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Beziehung Kontakt - Schulden (1:N): Jede Schuld gehört zu einem Kontakt.
    // Die Spalte ist nullable, damit bestehende Zeilen erhalten bleiben. Die App verlangt den Kontakt beim Speichern.
    // ON DELETE RESTRICT: Ein Kontakt mit Schulden kann nicht gelöscht werden.
    sqlx::query(
        r#"
        ALTER TABLE schulden
        ADD COLUMN IF NOT EXISTS kontakt_id UUID REFERENCES kontakte(id) ON DELETE RESTRICT;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS schulden_kontakt_id_idx ON schulden (kontakt_id);")
        .execute(pool)
        .await?;

    // 11b. Tabelle `schuldenpositionen` (Felder: datum, betrag) mit N:1-Relation zu `schulden`:
    // Eine Schuld hat viele Positionen. Wird die Schuld gelöscht, verschwinden auch ihre Positionen.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS schuldenpositionen (
            id UUID PRIMARY KEY,
            schuld_id UUID NOT NULL REFERENCES schulden(id) ON DELETE CASCADE,
            datum DATE NOT NULL DEFAULT CURRENT_DATE,
            betrag DOUBLE PRECISION NOT NULL,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS schuldenpositionen_schuld_id_idx ON schuldenpositionen (schuld_id);")
        .execute(pool)
        .await?;

    // Migration: Die Tabelle `schulden` enthält jetzt nur noch den Kontakt.
    // Die alten Spalten (datum, grund, betrag) bleiben als Altdaten erhalten, sind aber nicht mehr Pflicht.
    // Bestehende Beträge werden einmalig als Schuldenposition übernommen (gleiche Id wie die alte Schuld)
    // und danach in `schulden.betrag` geleert, damit die Migration nicht erneut läuft.
    sqlx::query(
        r#"
        DO $$
        BEGIN
            ALTER TABLE schulden ALTER COLUMN datum DROP NOT NULL;
            ALTER TABLE schulden ALTER COLUMN grund DROP NOT NULL;
            ALTER TABLE schulden ALTER COLUMN betrag DROP NOT NULL;

            INSERT INTO schuldenpositionen (id, schuld_id, datum, betrag, benutzer_id)
            SELECT id, id, COALESCE(datum, CURRENT_DATE), betrag, benutzer_id
            FROM schulden
            WHERE betrag IS NOT NULL
            ON CONFLICT (id) DO NOTHING;

            UPDATE schulden SET betrag = NULL WHERE betrag IS NOT NULL;
        END $$;
        "#,
    )
    .execute(pool)
    .await?;

    // Pro Kontakt gibt es nur noch eine Schuld. Mehrere alte Schulden desselben Kontakts werden
    // zusammengeführt: Ihre Positionen wandern zur ältesten Schuld, die übrigen Schulden entfallen.
    sqlx::query(
        r#"
        WITH haupt AS (
            SELECT id,
                   FIRST_VALUE(id) OVER (PARTITION BY benutzer_id, kontakt_id ORDER BY datum NULLS LAST, id) AS haupt_id
            FROM schulden
            WHERE kontakt_id IS NOT NULL
        )
        UPDATE schuldenpositionen p
        SET schuld_id = h.haupt_id
        FROM haupt h
        WHERE p.schuld_id = h.id AND h.id <> h.haupt_id;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        WITH haupt AS (
            SELECT id,
                   FIRST_VALUE(id) OVER (PARTITION BY benutzer_id, kontakt_id ORDER BY datum NULLS LAST, id) AS haupt_id
            FROM schulden
            WHERE kontakt_id IS NOT NULL
        )
        DELETE FROM schulden s
        USING haupt h
        WHERE s.id = h.id AND h.id <> h.haupt_id;
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE UNIQUE INDEX IF NOT EXISTS schulden_benutzer_kontakt_uidx ON schulden (benutzer_id, kontakt_id);",
    )
    .execute(pool)
    .await?;

    // 12. Tabelle `rueckzahlungen` (Felder: datum, betrag) mit N:1-Relation zu `kontakte`:
    // Viele Rückzahlungen gehören zu einem Kontakt. ON DELETE RESTRICT verhindert, dass ein Kontakt mit Rückzahlungen verschwindet.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rueckzahlungen (
            id UUID PRIMARY KEY,
            datum DATE NOT NULL DEFAULT CURRENT_DATE,
            betrag DOUBLE PRECISION NOT NULL,
            kontakt_id UUID NOT NULL REFERENCES kontakte(id) ON DELETE RESTRICT,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS rueckzahlungen_kontakt_id_idx ON rueckzahlungen (kontakt_id);")
        .execute(pool)
        .await?;

    // 13. Tabelle `fasten` (Felder: datum, beginn, ende als Uhrzeit) mit N:1-Relation zur Tabelle `benutzer`.
    // Die Dauer wird nicht gespeichert, sondern beim Anzeigen aus Beginn und Ende berechnet.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS fasten (
            id UUID PRIMARY KEY,
            beginn TIMESTAMP NOT NULL,
            ende TIMESTAMP NOT NULL,
            benutzer_id UUID NOT NULL REFERENCES benutzer(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Migration: Beginn und Ende waren zuerst nur Uhrzeiten (TIME). Bestehende Zeilen bekommen das Datum
    // aus `datum`. Liegt das Ende vor dem Beginn, war es am Folgetag gemeint. Die Migration läuft nur einmal.
    sqlx::query(
        r#"
        DO $$
        BEGIN
            IF EXISTS (
                SELECT 1 FROM information_schema.columns
                WHERE table_name = 'fasten' AND column_name = 'beginn' AND data_type = 'time without time zone'
            ) THEN
                ALTER TABLE fasten
                    ALTER COLUMN beginn TYPE TIMESTAMP USING (datum + beginn),
                    ALTER COLUMN ende TYPE TIMESTAMP USING (
                        CASE WHEN ende < beginn THEN datum + 1 + ende ELSE datum + ende END
                    );
            END IF;
        END $$;
        "#,
    )
    .execute(pool)
    .await?;

    // Das Datum steckt jetzt in Beginn und Ende. Die alte Spalte `datum` wird nach der Migration oben entfernt.
    sqlx::query("ALTER TABLE fasten DROP COLUMN IF EXISTS datum;")
        .execute(pool)
        .await?;

    // Ende ist optional: ohne Ende läuft das Fasten noch (die Dauer tickt im Browser).
    sqlx::query("ALTER TABLE fasten ALTER COLUMN ende DROP NOT NULL;")
        .execute(pool)
        .await?;

    Ok(())
}
