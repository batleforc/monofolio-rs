use leptos::prelude::*;
use tw_merge::IntoTailwindClass;

use crate::components::dino_game::DinoGame;
use crate::components::ui::{
    ButtonClass, ButtonSize, ButtonVariant, Card, PageTitle, SectionInner,
};
use crate::i18n::use_translations;

/// Increment the localStorage 404 counter and return the new count.
/// Returns 0 on SSR or if localStorage is unavailable.
fn increment_not_found_counter() -> u64 {
    #[cfg(feature = "hydrate")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
        {
            let count = storage
                .get_item("not_found_visit_count")
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
                .saturating_add(1);
            // An easter-egg counter: failing to save it only restarts the count.
            if let Err(err) = storage.set_item("not_found_visit_count", &count.to_string()) {
                leptos::logging::warn!("could not save the 404 counter: {err:?}");
            }
            return count;
        }
    }
    0
}

/// Custom 404 page. Shows a cyberpunk mini-game on every 5th visit.
#[component]
pub fn NotFoundPage() -> impl IntoView {
    let loc = crate::i18n::use_localize();
    #[cfg(feature = "ssr")]
    {
        use leptos_actix::ResponseOptions;
        if let Some(res) = use_context::<ResponseOptions>() {
            res.set_status(actix_web::http::StatusCode::NOT_FOUND);
        }
    }

    let t = use_translations();

    // — Normal 404 labels —
    let title = move || t.get().not_found_title;
    let description = move || t.get().not_found_description;

    // — Game 404 labels —
    let game_title = move || t.get().not_found_game_title;
    let game_description = move || t.get().not_found_game_description;

    // — Shared button labels —
    let home_label = move || t.get().back_home_label;
    let play_label = move || t.get().not_found_play_label;
    let teapot_label = move || t.get().not_found_teapot_label;

    // ButtonClass is Copy so both branches can capture it without issue
    let primary_btn = ButtonClass {
        variant: ButtonVariant::Primary,
        size: ButtonSize::Default,
    };
    let ghost_btn = ButtonClass {
        variant: ButtonVariant::Ghost,
        size: ButtonSize::Default,
    };

    // show_game starts false (SSR-safe); an Effect sets it after hydration.
    let show_game = RwSignal::new(false);

    Effect::new(move |_| {
        let count = increment_not_found_counter();
        if count > 0 && count.is_multiple_of(5) {
            show_game.set(true);
        }
    });

    view! {
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <SectionInner>
                <Show
                    when=move || show_game.get()
                    fallback=move || {
                        view! {
                            // ---- Normal 404 view ----
                            <div class="max-w-2xl mx-auto pt-12">
                                <PageTitle>{title}</PageTitle>
                                <Card class="p-6 sm:p-8">
                                    <p class="text-muted-foreground mb-6">{description}</p>
                                    <div class="flex flex-wrap items-center gap-3">
                                        <a href=loc("/") class=primary_btn.to_class()>
                                            {home_label}
                                        </a>
                                        <button
                                            type="button"
                                            class=ghost_btn.to_class()
                                            on:click=move |_| show_game.set(true)
                                        >
                                            {play_label}
                                        </button>
                                        <a href=loc("/418") class=ghost_btn.to_class()>
                                            {teapot_label}
                                        </a>
                                    </div>
                                </Card>
                            </div>
                        }
                    }
                >
                    // ---- Game 404 view (every 5th visit) ----
                    <div class="max-w-[700px] mx-auto pt-12">
                        <PageTitle>{game_title}</PageTitle>
                        <p class="text-muted-foreground mb-4 font-mono text-sm">
                            {game_description}
                        </p>
                        <DinoGame />
                        <div class="mt-6 flex flex-wrap items-center gap-3">
                            <a href=loc("/") class=primary_btn.to_class()>
                                {home_label}
                            </a>
                            <a href=loc("/418") class=ghost_btn.to_class()>
                                {teapot_label}
                            </a>
                        </div>
                    </div>
                </Show>
            </SectionInner>
        </section>
    }
}
