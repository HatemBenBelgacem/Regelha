pub mod aufgaben;
pub mod auth;
pub mod benutzer;
pub mod budget;
pub mod chat;
#[cfg(feature = "ssr")]
pub mod db;
pub mod fasten;
pub mod kategorien;
pub mod kontakte;
pub mod push;
pub mod rueckzahlungen;
pub mod schulden;

#[cfg(feature = "ssr")]
pub fn register_server_functions() {
    use leptos::server_fn::axum::register_explicit;

    // Auth Server Functions
    register_explicit::<auth::GetCurrentUser>();
    register_explicit::<auth::LoginUser>();
    register_explicit::<auth::RegisterUser>();
    register_explicit::<auth::LogoutUser>();

    // Benutzerverwaltung
    register_explicit::<benutzer::GetBenutzerListe>();
    register_explicit::<benutzer::AddBenutzer>();
    register_explicit::<benutzer::UpdateBenutzer>();
    register_explicit::<benutzer::SetzeBenutzerPasswort>();
    register_explicit::<benutzer::DeleteBenutzer>();
    register_explicit::<benutzer::AendereEigenesPasswort>();

    // Budget / Finanzen Server Functions
    register_explicit::<budget::GetDashboardKennzahlen>();
    register_explicit::<budget::GetBuchungen>();
    register_explicit::<budget::AddBuchung>();
    register_explicit::<budget::UpdateBuchung>();
    register_explicit::<budget::DeleteBuchung>();
    register_explicit::<budget::GetFixkosten>();
    register_explicit::<budget::AddFixkosten>();
    register_explicit::<budget::UpdateFixkosten>();
    register_explicit::<budget::UpdateFixkostenStatus>();
    register_explicit::<budget::DeleteFixkosten>();
    register_explicit::<budget::GetMonatskosten>();

    // Kategorien Server Functions (Einstellungen)
    register_explicit::<kategorien::GetKategorien>();
    register_explicit::<kategorien::AddKategorie>();
    register_explicit::<kategorien::UpdateKategorie>();
    register_explicit::<kategorien::DeleteKategorie>();

    // Aufgaben Server Functions
    register_explicit::<aufgaben::GetAufgaben>();
    register_explicit::<aufgaben::AddAufgabe>();
    register_explicit::<aufgaben::UpdateAufgabe>();
    register_explicit::<aufgaben::ToggleAufgabeErledigt>();
    register_explicit::<aufgaben::DeleteAufgabe>();

    // Schulden Server Functions
    register_explicit::<schulden::GetSchulden>();
    register_explicit::<schulden::AddSchuld>();
    register_explicit::<schulden::UpdateSchuld>();
    register_explicit::<schulden::DeleteSchuld>();
    register_explicit::<schulden::GetSchuldenpositionen>();
    register_explicit::<schulden::AddSchuldenposition>();
    register_explicit::<schulden::UpdateSchuldenposition>();
    register_explicit::<schulden::DeleteSchuldenposition>();

    // Rückzahlungen Server Functions
    register_explicit::<rueckzahlungen::GetRueckzahlungen>();
    register_explicit::<rueckzahlungen::AddRueckzahlung>();
    register_explicit::<rueckzahlungen::UpdateRueckzahlung>();
    register_explicit::<rueckzahlungen::DeleteRueckzahlung>();

    // Fasten Server Functions
    register_explicit::<fasten::GetFasten>();
    register_explicit::<fasten::AddFasten>();
    register_explicit::<fasten::UpdateFasten>();
    register_explicit::<fasten::DeleteFasten>();

    // Kontakte Server Functions
    register_explicit::<kontakte::GetKontakte>();
    register_explicit::<kontakte::AddKontakt>();
    register_explicit::<kontakte::UpdateKontakt>();
    register_explicit::<kontakte::DeleteKontakt>();

    // Chat Server Functions
    register_explicit::<chat::GetChatUebersicht>();
    register_explicit::<chat::OpenDirectChat>();
    register_explicit::<chat::CreateGroupChat>();
    register_explicit::<chat::GetChatNachrichten>();
    register_explicit::<chat::SendChatNachricht>();
    register_explicit::<chat::ChatLiveAbfrage>();
    register_explicit::<chat::SetChatTippstatus>();
    register_explicit::<chat::GetUngeleseneChats>();
    register_explicit::<chat::MarkiereChatGelesen>();

    // Push-Benachrichtigungen
    register_explicit::<push::GetPushPublicKey>();
    register_explicit::<push::SpeicherePushAbo>();
}
