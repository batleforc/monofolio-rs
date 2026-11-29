use leptos::prelude::*;

use crate::components::ui::{Card, LinkCard, PageTitle, SectionInner, TagBadge};
use crate::date_utils::format_display_date;
use crate::i18n::{use_language, use_translations};
use crate::seo::StaticPageSeo;
use crate::services::api;

#[component]
pub fn BlogReferencePage() -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let lang = use_language();
    let t = use_translations();

    // Already filtered (visible only) and sorted newest first by the content build.
    let blog_entries_res = Resource::new(|| (), |_| api::blog_nav());
    let blog_entries = Signal::derive(move || blog_entries_res.get().flatten().unwrap_or_default());

    let title = move || t.get().nav_blog;

    let subtitle = move || t.get().blog_subtitle;

    let empty_label = move || t.get().blog_empty_label;

    let read_label = move || t.get().blog_read_label;

    let reading_time_label = move || t.get().blog_reading_time_label;

    view! {
        <StaticPageSeo
            title=move || t.get().seo_blog_title
            description=move || t.get().seo_blog_description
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
                                {move || t.get().blog_loading}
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
                        <div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 min-[1920px]:grid-cols-4 gap-4">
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
                                    let target_url = loc(&format!("/{}", handle.trim_start_matches('/')));
                                    view! {
                                        <LinkCard class="p-4">
                                            {image
                                                .map(|src| {
                                                    view! {
                                                        // Same target as the title link: kept for the mouse,
                                                        // hidden from keyboard and screen readers (RGAA 6.2).
                                                        <a href=target_url.clone() tabindex="-1" aria-hidden="true">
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
