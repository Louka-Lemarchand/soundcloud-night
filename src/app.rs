use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    let (active_nav, set_active_nav) = signal("Accueil".to_string());
    let (query, set_query) = signal(String::new());
    let (notice, set_notice) = signal(String::new());

    let page_title = move || match active_nav.get().as_str() {
        "Recherche" => "Recherche",
        "Bibliothèque" => "Ta bibliothèque",
        "Titres likés" => "Titres likés",
        _ => "Accueil",
    };

    let page_kicker = move || match active_nav.get().as_str() {
        "Recherche" => "TROUVE TON PROCHAIN MORCEAU",
        "Bibliothèque" => "TON ESPACE MUSICAL",
        "Titres likés" => "TES FAVORIS",
        _ => "TON UNIVERS MUSICAL",
    };

    view! {
        <div class="app-shell">
            <aside class="sidebar">
                <div class="brand-lockup">
                    <div class="brand-mark" aria-hidden="true">
                        <span class="brand-mark-cloud"></span>
                        <span class="brand-mark-bars"></span>
                    </div>
                    <div class="brand-wordmark">
                        <span class="brand-name">"soundcloud"</span>
                        <span class="brand-edition">"NIGHT"</span>
                    </div>
                </div>

                <div class="sidebar-label">"PARCOURIR"</div>
                <nav class="primary-nav" aria-label="Navigation principale">
                    <button
                        class="nav-link"
                        class:active=move || active_nav.get() == "Accueil"
                        on:click=move |_| set_active_nav.set("Accueil".to_string())
                    >
                        <span class="nav-glyph">"⌂"</span><span>"Accueil"</span>
                    </button>
                    <button
                        class="nav-link"
                        class:active=move || active_nav.get() == "Recherche"
                        on:click=move |_| set_active_nav.set("Recherche".to_string())
                    >
                        <span class="nav-glyph">"⌕"</span><span>"Recherche"</span>
                    </button>
                    <button
                        class="nav-link"
                        class:active=move || active_nav.get() == "Bibliothèque"
                        on:click=move |_| set_active_nav.set("Bibliothèque".to_string())
                    >
                        <span class="nav-glyph">"▤"</span><span>"Bibliothèque"</span>
                    </button>
                </nav>

                <div class="sidebar-label secondary-label">"TA COLLECTION"</div>
                <nav class="primary-nav" aria-label="Ta collection">
                    <button
                        class="nav-link"
                        class:active=move || active_nav.get() == "Titres likés"
                        on:click=move |_| set_active_nav.set("Titres likés".to_string())
                    >
                        <span class="nav-glyph heart-glyph">"♥"</span><span>"Titres likés"</span>
                    </button>
                </nav>

                <div class="sidebar-spacer"></div>

                <div class="sidebar-status">
                    <span class="status-indicator"></span>
                    <span>"Compte non connecté"</span>
                </div>
                <div class="sidebar-footer">
                    <div class="avatar">"K"</div>
                    <div class="account-copy">
                        <span class="account-name">"Session locale"</span>
                        <span class="account-caption">"SoundCloud Night"</span>
                    </div>
                    <span class="settings-glyph" aria-hidden="true">"⚙"</span>
                </div>
            </aside>

            <main class="main-panel">
                <header class="topbar">
                    <div class="history-controls">
                        <button class="history-button" aria-label="Retour" disabled=true>"‹"</button>
                        <button class="history-button" aria-label="Avancer" disabled=true>"›"</button>
                    </div>
                    <label class="search-field">
                        <span class="search-icon" aria-hidden="true">"⌕"</span>
                        <input
                            type="search"
                            placeholder="Rechercher des titres, des artistes, des podcasts…"
                            prop:value=move || query.get()
                            on:input=move |ev| set_query.set(event_target_value(&ev))
                        />
                        <kbd>"⌘ K"</kbd>
                    </label>
                    <button
                        class="connect-button"
                        on:click=move |_| set_notice.set("La connexion SoundCloud sera ajoutée dans la prochaine étape.".to_string())
                    >
                        <span class="connect-dot"></span>"Connecter"
                    </button>
                </header>

                <section class="page-content">
                    <div class="page-heading">
                        <div>
                            <div class="eyebrow">{page_kicker}</div>
                            <h1>{page_title}</h1>
                            <p class="page-description">"La musique que tu aimes, sans quitter ton bureau."</p>
                        </div>
                        <div class="heading-meta">
                            <span class="meta-dot"></span>
                            <span>"APERÇU DU CLIENT"</span>
                        </div>
                    </div>

                    <section class="welcome-panel">
                        <div class="welcome-copy">
                            <div class="welcome-overline">"SOUNDCLOUD · LINUX DESKTOP"</div>
                            <h2>"Toute ta musique.\nÀ ton rythme."</h2>
                            <p>"Connecte ton compte SoundCloud pour retrouver tes titres, tes playlists et tes découvertes dans une application pensée pour Linux."</p>
                            <button
                                class="primary-action"
                                on:click=move |_| set_notice.set("La configuration OAuth sera réalisée après l'enregistrement de l'application API.".to_string())
                            >
                                "Connecter mon compte"
                                <span aria-hidden="true">"→"</span>
                            </button>
                        </div>
                        <div class="wave-art" aria-hidden="true">
                            <div class="wave-disc"></div>
                            <div class="wave-bars">
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                                <span></span><span></span><span></span><span></span><span></span>
                            </div>
                        </div>
                    </section>

                    <section class="library-section">
                        <div class="section-title-row">
                            <div>
                                <div class="eyebrow">"PRÊT QUAND TU L'ES"</div>
                                <h2>{move || if query.get().trim().is_empty() { "Commence par chercher" } else { "Recherche SoundCloud" }}</h2>
                            </div>
                            <span class="section-note">"AUCUN TITRE CHARGÉ"</span>
                        </div>

                        <div class="empty-state">
                            <div class="empty-icon" aria-hidden="true">
                                <span class="empty-wave wave-a"></span>
                                <span class="empty-wave wave-b"></span>
                                <span class="empty-wave wave-c"></span>
                            </div>
                            <div class="empty-state-copy">
                                <h3>{move || if query.get().trim().is_empty() { "Ta bibliothèque t'attend" } else { "La recherche sera bientôt disponible" }}</h3>
                                <p>{move || if query.get().trim().is_empty() { "Connecte ton compte pour afficher tes playlists et tes morceaux récents.".to_string() } else { format!("« {} » sera recherché directement sur SoundCloud une fois l'API connectée.", query.get()) }}</p>
                            </div>
                            <button
                                class="text-action"
                                on:click=move |_| set_notice.set("La connexion au compte sera implémentée juste après cette refonte visuelle.".to_string())
                            >
                                "En savoir plus" <span aria-hidden="true">"↗"</span>
                            </button>
                        </div>
                    </section>

                    <div class="notice-line" role="status">{move || notice.get()}</div>
                    <footer class="content-footer">
                        <span>"SOUNDCLOUD NIGHT"</span>
                        <span>"CLIENT INDÉPENDANT · NON OFFICIEL"</span>
                    </footer>
                </section>
            </main>

            <footer class="player-bar">
                <div class="now-playing">
                    <div class="now-playing-art" aria-hidden="true">
                        <span></span><span></span><span></span><span></span><span></span>
                        <span></span><span></span><span></span><span></span>
                    </div>
                    <div class="now-playing-copy">
                        <span class="now-playing-title">"Aucun titre sélectionné"</span>
                        <span class="now-playing-artist">"Connecte SoundCloud pour commencer"</span>
                    </div>
                    <button class="player-like" aria-label="Ajouter aux titres likés" disabled=true>"♡"</button>
                </div>

                <div class="playback-area">
                    <div class="playback-controls">
                        <button class="player-control" aria-label="Aléatoire" disabled=true>"⤨"</button>
                        <button class="player-control" aria-label="Précédent" disabled=true>"|◀"</button>
                        <button class="play-button" aria-label="Lecture" disabled=true>"▶"</button>
                        <button class="player-control" aria-label="Suivant" disabled=true>"▶|"</button>
                        <button class="player-control" aria-label="Répéter" disabled=true>"↻"</button>
                    </div>
                    <div class="timeline">
                        <span>"0:00"</span>
                        <div class="timeline-track"><div class="timeline-progress"></div></div>
                        <span>"0:00"</span>
                    </div>
                </div>

                <div class="player-tools">
                    <span class="volume-icon" aria-hidden="true">"◖"</span>
                    <div class="volume-track"><div class="volume-level"></div></div>
                    <button class="queue-button" aria-label="File d'attente" disabled=true>"☷"</button>
                </div>
            </footer>
        </div>
    }
}
