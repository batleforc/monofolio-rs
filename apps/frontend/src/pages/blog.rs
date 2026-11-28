use leptos::prelude::*;

use crate::components::ui::{Card, LinkCard, PageTitle, SectionInner, TagBadge};
use crate::date_utils::format_display_date;
use crate::i18n::{use_language, Language};
use crate::seo::StaticPageSeo;
use crate::services::api;

#[component]
pub fn BlogReferencePage() -> impl IntoView {
    let lang = use_language();

    // Already filtered (visible only) and sorted newest first by the content build.
    let blog_entries_res = Resource::new(|| (), |_| api::blog_nav());
    let blog_entries = Signal::derive(move || blog_entries_res.get().flatten().unwrap_or_default());

    let title = move || match lang.get() {
        Language::Fr => "Blog",
        Language::En => "Blog",
    };

    let subtitle = move || match lang.get() {
        Language::Fr => "Articles, retours d'expérience et notes techniques.",
        Language::En => "Articles, field notes and technical write-ups.",
    };

    let empty_label = move || match lang.get() {
        Language::Fr => "Aucun article publié pour le moment.",
        Language::En => "No article published yet.",
    };

    let read_label = move || match lang.get() {
        Language::Fr => "Lire",
        Language::En => "Read",
    };

    let reading_time_label = move || match lang.get() {
        Language::Fr => "min de lecture",
        Language::En => "min read",
    };

    view! {
        <StaticPageSeo
            title="Blog | Maxime Leriche"
            description="Articles techniques et retours d'expérience autour du développement logiciel."
            path="/blog"
        />
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <SectionInner>
                <PageTitle>{move || title()}</PageTitle>
                <p class="text-muted-foreground mb-6">{move || subtitle()}</p>

                <Suspense fallback=move || {
                    view! {
                        <Card class="p-5">
                            <p class="text-sm text-muted-foreground">
                                {move || match lang.get() {
                                    Language::Fr => "Chargement des articles...",
                                    Language::En => "Loading blog entries...",
                                }}
                            </p>
                        </Card>
                    }
                }>
                {move || {
                    if blog_entries.get().is_empty() {
                        return view! {
                            <Card class="p-5">
                                <p class="text-sm text-muted-foreground">{move || empty_label()}</p>
                            </Card>
                        }
                            .into_any();
                    }

                    view! {
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                            {blog_entries
                                .get()
                                .into_iter()
                                .map(|entry| {
                                    let title = entry.title;
                                    let description = entry.description;
                                    let date_raw = entry.date;
                                    let handle = entry.handle;
                                    let image = if !&entry.image.is_empty() {
                                        crate::media::media_url(&entry.image)
                                    } else if let Some(minia) = &entry.minia {
                                        crate::media::media_url(minia)
                                    } else {
                                        None
                                    };
                                    let tags = entry.tags;
                                    let reading_time = entry.reading_time_minutes;
                                    let target_url = format!("/{}", handle.trim_start_matches('/'));
                                    view! {
                                        <LinkCard class="p-4">
                                            {image
                                                .map(|src| {
                                                    view! {
                                                        <a href=target_url.clone()>
                                                            <img
                                                                src=src
                                                                alt=""
                                                                width="640"
                                                                height="320"
                                                                class="w-full h-40 object-cover rounded border border-border mb-3"
                                                                loading="lazy"
                                                            />
                                                        </a>
                                                    }
                                                })}
                                            <span class="text-[0.7rem] uppercase tracking-widest font-mono font-semibold text-accent">
                                                {move || format_display_date(&date_raw, lang.get())}
                                            </span> <h3 class="text-lg font-bold mt-1 mb-1">
                                                <a
                                                    href=target_url.clone()
                                                    class="hover:text-primary transition-colors underline-offset-2 hover:underline"
                                                >
                                                    {title}
                                                </a>
                                            </h3>
                                            <p class="text-sm text-muted-foreground line-clamp-3 mb-3">
                                                {description}
                                            </p>
                                            <div class="flex flex-wrap gap-1.5 mb-3">
                                                {tags
                                                    .into_iter()
                                                    .take(4)
                                                    .map(|tag| {
                                                        view! {
                                                            <TagBadge class="border-primary/30 text-primary">
                                                                {format!("#{}", tag)}
                                                            </TagBadge>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div> <div class="flex items-center justify-between gap-2">
                                                <p class="text-xs text-muted-foreground">
                                                    {move || {
                                                        format!("{} {}", reading_time, reading_time_label())
                                                    }}
                                                </p>
                                                <a
                                                    href=target_url
                                                    class="text-sm text-primary hover:text-foreground underline-offset-2 hover:underline"
                                                >
                                                    {move || read_label()}
                                                </a>
                                            </div>
                                        </LinkCard>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }}
                </Suspense>
            </SectionInner>
        </section>
    }
}
