use leptos::{prelude::*, suspense::Unsuspend};
use leptos_router::nested_router::Outlet;

use crate::{
    backend::auth::{get_current_user, logout_user, AuthUser},
    components::{
        chat::{Ungelesene, UngeleseneAbfrage},
        header::Header,
        login::LoginMaske,
        sideboard::Sideboard,
    },
};

#[component]
pub fn AppLayout() -> impl IntoView {
    let user_resource = Resource::new(|| (), |_| get_current_user());

    // Ungelesene Chats: zentral an Seitenleiste und Chat-Seite weitergeben
    let ungelesene: Ungelesene = RwSignal::new(Vec::new());
    provide_context(ungelesene);
    let (current_user_override, set_current_user_override) = signal(Option::<Option<AuthUser>>::None);

    let logout_action = Action::new(move |_: &()| async move { logout_user().await });

    Effect::new(move |_| {
        if let Some(Ok(())) = logout_action.value().get() {
            set_current_user_override.set(Some(None));
        }
    });

    let on_authenticated = Callback::new(move |user: AuthUser| {
        set_current_user_override.set(Some(Some(user)));
    });

    let on_logout = Callback::new(move |_: ()| {
        logout_action.dispatch(());
    });

    // Zustand des Sideboards auf dem Smartphone (offen/geschlossen)
    let (drawer_open, set_drawer_open) = signal(false);
    let close_drawer = Callback::new(move |_: ()| set_drawer_open.set(false));

    view! {
        <Suspense fallback=move || view! {
            <div class="min-h-screen flex items-center justify-center bg-[#F8FAFC]">
                <span class="loading loading-spinner loading-lg text-primary"></span>
            </div>
        }>
            {move || {
                let effective_user = match current_user_override.get() {
                    Some(override_val) => Some(override_val),
                    None => user_resource.get().map(|res| res.ok().flatten()),
                };

                // `Unsuspend` baut Layout und Outlet erst, wenn alles geladen ist – und nur einmal.
                // Ohne das ruft Suspense dieses Closure beim SSR mehrfach auf, das Dashboard erzeugt
                // doppelte Ressourcen und die Hydration im Browser bricht mit einer Panic ab.
                effective_user.map(|user_opt| Unsuspend::new(move || match user_opt {
                    Some(user) => {
                        let ist_admin = user.ist_admin;
                        // Angemeldeter Benutzer für die Seiten (z.B. Benutzerverwaltung: eigenes Konto erkennen)
                        provide_context(user.clone());
                        view! {
                        <div class="min-h-screen flex flex-col bg-[#F8FAFC] text-base-content">
                            // 1. Header inkl. Menüband
                            <Header user=user on_logout=on_logout/>

                            // Ungelesen-Zähler nur aktualisieren, solange jemand angemeldet ist
                            <UngeleseneAbfrage ungelesene=ungelesene/>

                            // 2. Sideboard + 3. Content (Responsives Drawer-Layout)
                            <div class="drawer lg:drawer-open flex-1">
                                <input
                                    id="app-sideboard-drawer"
                                    type="checkbox"
                                    class="drawer-toggle"
                                    prop:checked=drawer_open
                                    on:change=move |ev| set_drawer_open.set(event_target_checked(&ev))
                                />

                                // Content-Bereich (volle verfügbare Breite)
                                <div class="drawer-content flex flex-col p-2 sm:p-4 lg:p-6 overflow-x-hidden w-full">
                                    <main class="w-full max-w-none flex-1 flex flex-col space-y-4 sm:space-y-6">
                                        <Outlet/>
                                    </main>
                                </div>

                                // Sideboard (Navigationen). Auf dem Desktop beginnt sie unter dem Kopfbereich (h-14 = 3.5rem),
                                // liegt darunter (z-10) und ist genau so hoch wie der restliche Bildschirm.
                                <div class="drawer-side z-30 lg:z-10 lg:top-14 lg:h-[calc(100vh_-_3.5rem)]">
                                    <label for="app-sideboard-drawer" aria-label="Navigation schließen" class="drawer-overlay"></label>
                                    <Sideboard on_navigate=close_drawer ist_admin=ist_admin/>
                                </div>
                            </div>
                        </div>
                        }.into_any()
                    }
                    None => view! {
                        <LoginMaske on_authenticated=on_authenticated/>
                    }.into_any(),
                }))
            }}
        </Suspense>
    }
}
