use leptos::prelude::*;
use uuid::Uuid;

use crate::backend::auth::{AuthUser, MIN_PASSWORT_LEN};
use crate::backend::benutzer::{
    add_benutzer, delete_benutzer, get_benutzer_liste, setze_benutzer_passwort, update_benutzer,
    Benutzer,
};
use crate::components::modal::Modal;

/// Fehlermeldung ohne den technischen Präfix von Leptos.
pub fn fehlertext(e: &ServerFnError) -> String {
    e.to_string()
        .replace("error running server function: ", "")
}

/// Benutzerverwaltung (nur für Administratoren): Konten anlegen, Rolle und Status ändern,
/// Passwort zurücksetzen und Konten löschen.
#[component]
pub fn BenutzerverwaltungSection() -> impl IntoView {
    // Eigenes Konto: Rolle/Status/Löschen sind dafür gesperrt (prüft auch der Server)
    let eigene_id = use_context::<AuthUser>().map(|u| u.id);

    let (modal_offen, set_modal_offen) = signal(false);
    // Konto, das gerade bearbeitet wird (None = neues Konto)
    let (bearbeiten, set_bearbeiten) = signal(Option::<Benutzer>::None);
    let (name_input, set_name_input) = signal(String::new());
    let (passwort_input, set_passwort_input) = signal(String::new());
    let (admin_input, set_admin_input) = signal(false);
    let (aktiv_input, set_aktiv_input) = signal(true);
    let (error_msg, set_error_msg) = signal(Option::<String>::None);
    let (erfolg_msg, set_erfolg_msg) = signal(Option::<String>::None);
    // Zweiter Klick auf "Löschen" bestätigt das Löschen
    let (loesch_bestaetigen, set_loesch_bestaetigen) = signal(false);

    let benutzer_resource = Resource::new(|| (), |_| get_benutzer_liste());

    let create_action = Action::new(move |(name, pw, admin): &(String, String, bool)| {
        let (name, pw, admin) = (name.clone(), pw.clone(), *admin);
        async move { add_benutzer(name, pw, admin).await.map(|b| b.benutzername) }
    });

    // Rolle/Status speichern und, falls eingegeben, das Passwort neu setzen
    let update_action = Action::new(
        move |(id, admin, aktiv, pw): &(Uuid, bool, bool, String)| {
            let (id, admin, aktiv, pw) = (*id, *admin, *aktiv, pw.clone());
            async move {
                update_benutzer(id, admin, aktiv).await?;
                if !pw.is_empty() {
                    setze_benutzer_passwort(id, pw).await?;
                }
                Ok::<(), ServerFnError>(())
            }
        },
    );

    let delete_action = Action::new(move |id: &Uuid| {
        let id = *id;
        async move { delete_benutzer(id).await }
    });

    let formular_schliessen = move || {
        set_name_input.set(String::new());
        set_passwort_input.set(String::new());
        set_admin_input.set(false);
        set_aktiv_input.set(true);
        set_error_msg.set(None);
        set_bearbeiten.set(None);
        set_loesch_bestaetigen.set(false);
        set_modal_offen.set(false);
    };

    Effect::new(move |_| {
        if let Some(res) = create_action.value().get() {
            match res {
                Ok(name) => {
                    formular_schliessen();
                    set_erfolg_msg.set(Some(format!("Benutzer «{name}» wurde angelegt.")));
                    benutzer_resource.refetch();
                }
                Err(e) => set_error_msg.set(Some(fehlertext(&e))),
            }
        }
    });

    Effect::new(move |_| {
        if let Some(res) = update_action.value().get() {
            match res {
                Ok(()) => {
                    formular_schliessen();
                    set_erfolg_msg.set(Some("Änderungen gespeichert.".to_string()));
                    benutzer_resource.refetch();
                }
                Err(e) => {
                    set_error_msg.set(Some(fehlertext(&e)));
                    // Rolle/Status können schon gespeichert sein
                    benutzer_resource.refetch();
                }
            }
        }
    });

    Effect::new(move |_| {
        if let Some(res) = delete_action.value().get() {
            match res {
                Ok(()) => {
                    formular_schliessen();
                    set_erfolg_msg.set(Some("Benutzer gelöscht.".to_string()));
                    benutzer_resource.refetch();
                }
                Err(e) => {
                    set_loesch_bestaetigen.set(false);
                    set_error_msg.set(Some(fehlertext(&e)));
                }
            }
        }
    });

    let neu_oeffnen = move || {
        formular_schliessen();
        set_erfolg_msg.set(None);
        set_modal_offen.set(true);
    };

    let bearbeiten_oeffnen = move |b: Benutzer| {
        set_error_msg.set(None);
        set_erfolg_msg.set(None);
        set_loesch_bestaetigen.set(false);
        set_name_input.set(b.benutzername.clone());
        set_passwort_input.set(String::new());
        set_admin_input.set(b.ist_admin);
        set_aktiv_input.set(b.aktiv);
        set_bearbeiten.set(Some(b));
        set_modal_offen.set(true);
    };

    let ist_eigenes = move || {
        bearbeiten.with(|b| b.as_ref().map(|b| Some(b.id) == eigene_id).unwrap_or(false))
    };

    let loeschen_klick = move |id: Uuid| {
        if loesch_bestaetigen.get() {
            delete_action.dispatch(id);
        } else {
            set_loesch_bestaetigen.set(true);
        }
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let pw = passwort_input.get();
        match bearbeiten.get() {
            Some(b) => {
                if !pw.is_empty() && pw.chars().count() < MIN_PASSWORT_LEN {
                    set_error_msg.set(Some(format!(
                        "Das Passwort muss mindestens {MIN_PASSWORT_LEN} Zeichen lang sein."
                    )));
                    return;
                }
                set_error_msg.set(None);
                update_action.dispatch((b.id, admin_input.get(), aktiv_input.get(), pw));
            }
            None => {
                let name = name_input.get();
                if name.trim().is_empty() || pw.is_empty() {
                    set_error_msg.set(Some("Bitte Benutzername und Passwort eingeben.".to_string()));
                    return;
                }
                set_error_msg.set(None);
                create_action.dispatch((name, pw, admin_input.get()));
            }
        }
    };

    view! {
        <section class="card bg-base-100 shadow-sm border border-base-300">
            <div class="card-body p-4 sm:p-6 space-y-4">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div>
                        <h2 class="card-title text-lg sm:text-xl">"Benutzerverwaltung"</h2>
                        <p class="text-xs sm:text-sm text-base-content/70">
                            "Konten anlegen, Rollen vergeben, Konten deaktivieren und Passwörter zurücksetzen. Doppelklick auf eine Zeile zum Bearbeiten."
                        </p>
                    </div>
                    <button
                        type="button"
                        class="btn btn-primary self-start sm:self-auto"
                        on:click=move |_| neu_oeffnen()
                    >
                        "+ Neuer Benutzer"
                    </button>
                </div>

                {move || erfolg_msg.get().map(|msg| view! {
                    <div class="alert alert-success py-2 text-sm">
                        <span>{msg}</span>
                    </div>
                })}

                <Modal
                    offen=modal_offen
                    on_close=Callback::new(move |_| set_modal_offen.set(false))
                    titel=move || if bearbeiten.with(Option::is_some) { "Benutzer bearbeiten".to_string() } else { "Neuer Benutzer".to_string() }
                >
                    <form on:submit=on_submit class="grid grid-cols-1 gap-3">
                        <div>
                            <label class="label py-1">
                                <span class="label-text font-medium text-sm">"Benutzername"</span>
                            </label>
                            <input
                                type="text"
                                placeholder="z.B. maria"
                                maxlength="40"
                                autocomplete="off"
                                class="input input-bordered w-full"
                                prop:value=move || name_input.get()
                                prop:disabled=move || bearbeiten.with(Option::is_some)
                                on:input=move |ev| set_name_input.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label class="label py-1">
                                <span class="label-text font-medium text-sm">
                                    {move || if bearbeiten.with(Option::is_some) { "Neues Passwort (leer = unverändert)" } else { "Passwort" }}
                                </span>
                            </label>
                            <input
                                type="password"
                                autocomplete="new-password"
                                class="input input-bordered w-full"
                                prop:value=move || passwort_input.get()
                                on:input=move |ev| set_passwort_input.set(event_target_value(&ev))
                            />
                        </div>

                        <label class="label cursor-pointer justify-start gap-3">
                            <input
                                type="checkbox"
                                class="checkbox checkbox-primary"
                                prop:checked=move || admin_input.get()
                                prop:disabled=ist_eigenes
                                on:change=move |ev| set_admin_input.set(event_target_checked(&ev))
                            />
                            <span class="label-text text-sm">"Administrator (darf Benutzer verwalten)"</span>
                        </label>

                        {move || bearbeiten.with(Option::is_some).then(|| view! {
                            <label class="label cursor-pointer justify-start gap-3">
                                <input
                                    type="checkbox"
                                    class="checkbox checkbox-primary"
                                    prop:checked=move || aktiv_input.get()
                                    prop:disabled=ist_eigenes
                                    on:change=move |ev| set_aktiv_input.set(event_target_checked(&ev))
                                />
                                <span class="label-text text-sm">"Aktiv (deaktivierte Konten können sich nicht anmelden)"</span>
                            </label>
                        })}

                        {move || ist_eigenes().then(|| view! {
                            <p class="text-xs text-base-content/60">
                                "Das ist dein eigenes Konto: Rolle und Status kannst du hier nicht ändern."
                            </p>
                        })}

                        {move || error_msg.get().map(|msg| view! {
                            <div class="alert alert-warning py-2 text-sm">
                                <span>{msg}</span>
                            </div>
                        })}

                        {move || loesch_bestaetigen.get().then(|| view! {
                            <div class="alert alert-error py-2 text-sm">
                                <span>"Achtung: Beim Löschen werden auch alle Daten dieses Kontos gelöscht (Buchungen, Aufgaben, Chats …)."</span>
                            </div>
                        })}

                        <div class="modal-action mt-2 flex-wrap">
                            {move || bearbeiten.get().filter(|_| !ist_eigenes()).map(|b| view! {
                                <button
                                    type="button"
                                    class="btn btn-outline btn-error mr-auto"
                                    disabled=move || delete_action.pending().get()
                                    on:click=move |_| loeschen_klick(b.id)
                                >
                                    {move || if loesch_bestaetigen.get() { "Wirklich löschen?" } else { "Löschen" }}
                                </button>
                            })}
                            <button type="button" class="btn btn-ghost" on:click=move |_| set_modal_offen.set(false)>
                                "Abbrechen"
                            </button>
                            <button
                                type="submit"
                                class="btn btn-primary"
                                disabled=move || create_action.pending().get() || update_action.pending().get()
                            >
                                {move || if bearbeiten.with(Option::is_some) { "Speichern" } else { "Anlegen" }}
                            </button>
                        </div>
                    </form>
                </Modal>

                <div class="overflow-x-auto -mx-2 sm:mx-0">
                    <Suspense fallback=move || view! {
                        <div class="flex justify-center p-8">
                            <span class="loading loading-spinner loading-md text-primary"></span>
                        </div>
                    }>
                        {move || {
                            benutzer_resource.get().map(|res| match res {
                                Ok(items) => {
                                    let gesamt = items.len();
                                    let admins = items.iter().filter(|b| b.ist_admin).count();

                                    view! {
                                        <table class="table table-zebra table-xs sm:table-sm w-full">
                                            <thead>
                                                <tr class="text-xs uppercase text-base-content/70">
                                                    <th>"Benutzername"</th>
                                                    <th>"Rolle"</th>
                                                    <th>"Status"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {items.into_iter().map(|b| {
                                                    let zeile = b.clone();
                                                    let eigenes = Some(b.id) == eigene_id;
                                                    view! {
                                                        <tr
                                                            class="cursor-pointer select-none hover:bg-base-200/60"
                                                            title="Doppelklick zum Bearbeiten"
                                                            on:dblclick=move |_| bearbeiten_oeffnen(zeile.clone())
                                                        >
                                                            <td class="font-medium">
                                                                {b.benutzername}
                                                                {eigenes.then(|| view! {
                                                                    <span class="text-base-content/50 font-normal">" (du)"</span>
                                                                })}
                                                            </td>
                                                            <td>
                                                                {if b.ist_admin {
                                                                    view! { <span class="badge badge-primary badge-sm">"Administrator"</span> }.into_any()
                                                                } else {
                                                                    view! { <span class="badge badge-ghost badge-sm">"Benutzer"</span> }.into_any()
                                                                }}
                                                            </td>
                                                            <td>
                                                                {if b.aktiv {
                                                                    view! { <span class="badge badge-success badge-sm text-white">"Aktiv"</span> }.into_any()
                                                                } else {
                                                                    view! { <span class="badge badge-error badge-sm text-white">"Deaktiviert"</span> }.into_any()
                                                                }}
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                            <tfoot>
                                                <tr class="font-bold text-xs bg-base-200/50">
                                                    <td colspan="3">
                                                        <div class="flex justify-between gap-3">
                                                            <span>"Anzahl Benutzer"</span>
                                                            <span class="text-primary">{format!("{gesamt} (davon {admins} {})", if admins == 1 { "Administrator" } else { "Administratoren" })}</span>
                                                        </div>
                                                    </td>
                                                </tr>
                                            </tfoot>
                                        </table>
                                    }.into_any()
                                }
                                Err(err) => view! {
                                    <div class="alert alert-error">
                                        <span>{fehlertext(&err)}</span>
                                    </div>
                                }.into_any(),
                            })
                        }}
                    </Suspense>
                </div>
            </div>
        </section>
    }
}
