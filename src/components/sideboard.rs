use leptos::prelude::*;
use leptos_router::hooks::use_url;

use crate::components::chat::{ungelesen_gesamt, Ungelesene};
use crate::components::push::PushBenachrichtigungen;

#[component]
pub fn Sideboard(
    /// Wird bei jedem Klick auf einen Menüpunkt aufgerufen (schliesst den Drawer auf dem Smartphone)
    on_navigate: Callback<()>,
    /// Administratoren sehen zusätzlich den Menüpunkt "Benutzerverwaltung"
    ist_admin: bool,
) -> impl IntoView {
    let url = use_url();
    // Ungelesene Chats (kommt aus AppLayout), für den Zähler am Menüpunkt "Chat"
    let ungelesene = use_context::<Ungelesene>();
    // Nur das Icon und der Text des aktiven Menüpunkts werden lila (regelha-petrol / regelha-regen) eingefärbt
    let nav_link_class = move |path: &str| {
        if url.with(|u| u.path() == path) {
            "flex items-center gap-3 px-3 py-2 rounded-lg font-semibold text-regelha-petrol bg-transparent hover:bg-slate-100/70 transition-colors"
        } else {
            "flex items-center gap-3 px-3 py-2 rounded-lg font-normal text-slate-600 bg-transparent hover:text-regelha-regen hover:bg-slate-100/60 transition-colors"
        }
    };

    let nav_icon_class = move |path: &str| {
        if url.with(|u| u.path() == path) {
            "h-5 w-5 text-regelha-petrol"
        } else {
            "h-5 w-5 text-slate-400"
        }
    };

    view! {
        <aside class="w-screen lg:w-64 min-h-full bg-white border-r border-slate-200 flex flex-col justify-between p-4">
            <div class="space-y-4">
                // Mobile Header im Drawer mit Schließen-Button
                <div class="flex items-center justify-between px-2 pt-1 lg:hidden border-b border-slate-100 pb-3">
                    <span class="font-bold text-lg text-regelha-petrol">"Regelha"</span>
                    <label
                        for="app-sideboard-drawer"
                        class="btn btn-circle btn-ghost"
                        aria-label="Menü schließen"
                    >
                        "✕"
                    </label>
                </div>

                <ul class="menu menu-md w-full gap-1 p-0">
                    // Startseite mit allen Modulen
                    <li class="mb-1">
                        <a href="/" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" />
                            </svg>
                            <span>"Startseite"</span>
                        </a>
                    </li>

                    // Gruppierung unter "Finanzen" (Dashboard, Ein-/Ausgaben, Fixkosten, Kosten pro Monat, Schulden)
                    <li>
                        <details open>
                            <summary class="font-semibold text-xs uppercase tracking-wider text-slate-500 hover:bg-transparent">
                                <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 text-slate-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                                </svg>
                                "Finanzen"
                            </summary>
                            <ul class="mt-1 space-y-1">
                                <li>
                                    <a href="/dashboard" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/dashboard")>
                                        <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/dashboard") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                                        </svg>
                                        <span>"Dashboard"</span>
                                    </a>
                                </li>
                                <li>
                                    <a href="/buchungen" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/buchungen")>
                                        <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/buchungen") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" />
                                        </svg>
                                        <span>"Ein-/Ausgaben"</span>
                                    </a>
                                </li>
                                <li>
                                    <a href="/fixkosten" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/fixkosten")>
                                        <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/fixkosten") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" />
                                        </svg>
                                        <span>"Fixkosten"</span>
                                    </a>
                                </li>
                                <li>
                                    <a href="/monatskosten" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/monatskosten")>
                                        <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/monatskosten") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 10h18M3 14h18M10 3v18M5 3h14a2 2 0 012 2v14a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2z" />
                                        </svg>
                                        <span>"Kosten pro Monat"</span>
                                    </a>
                                </li>
                                <li>
                                    <a href="/schulden" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/schulden")>
                                        <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/schulden") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 14l6-6m-5.5.5h.01m4.99 5h.01M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16l3.5-2 3.5 2 3.5-2 3.5 2zM10 8.5a.5.5 0 11-1 0 .5.5 0 011 0zm5 5a.5.5 0 11-1 0 .5.5 0 011 0z" />
                                        </svg>
                                        <span>"Schulden"</span>
                                    </a>
                                </li>
                            </ul>
                        </details>
                    </li>

                    // Aufgaben
                    <li class="mt-2">
                        <a href="/aufgaben" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/aufgaben")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/aufgaben") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4" />
                            </svg>
                            <span>"Aufgaben"</span>
                        </a>
                    </li>

                    // Fasten
                    <li class="mt-1">
                        <a href="/fasten" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/fasten")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/fasten") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z" />
                            </svg>
                            <span>"Fasten"</span>
                        </a>
                    </li>

                    // Kontakte
                    <li class="mt-1">
                        <a href="/kontakte" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/kontakte")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/kontakte") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" />
                            </svg>
                            <span>"Kontakte"</span>
                        </a>
                    </li>

                    // Chat
                    <li class="mt-1">
                        <a href="/chat" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/chat")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/chat") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 10h.01M12 10h.01M16 10h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" />
                            </svg>
                            <span>"Chat"</span>
                            {move || {
                                let anzahl = ungelesene.map(ungelesen_gesamt).unwrap_or(0);
                                (anzahl > 0).then(|| view! {
                                    <span class="badge badge-error badge-sm text-white ml-auto">{anzahl}</span>
                                })
                            }}
                        </a>
                    </li>

                    // Einstellungen (z.B. Kategorien für Fixkosten und Fixeinnahmen)
                    <li class="mt-1">
                        <a href="/einstellungen" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/einstellungen")>
                            <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/einstellungen") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                            </svg>
                            <span>"Einstellungen"</span>
                        </a>
                    </li>

                    // Benutzerverwaltung (nur für Administratoren)
                    {ist_admin.then(|| view! {
                        <li class="mt-1">
                            <a href="/benutzer" on:click=move |_| on_navigate.run(()) class=move || nav_link_class("/benutzer")>
                                <svg xmlns="http://www.w3.org/2000/svg" class=move || nav_icon_class("/benutzer") fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
                                </svg>
                                <span>"Benutzerverwaltung"</span>
                            </a>
                        </li>
                    })}
                </ul>
            </div>

            <div class="space-y-3">
                <PushBenachrichtigungen/>
                <div class="p-3 rounded-box bg-[#F8FAFC] border border-slate-200/80 text-xs text-slate-600 space-y-1">
                <div class="font-semibold text-regelha-petrol">"Regelha"</div>
                <p>"Übersicht über Tages-, Monats- und prognostizierte Ausgaben."</p>
                </div>
            </div>
        </aside>
    }
}
