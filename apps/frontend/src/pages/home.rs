use leptos::prelude::*;
pub use model::api::{HistoryEntryResponse, HomeResponse, ProjectSummary, SocialLinkResponse};

use crate::components::ui::{Card, LinkCard, SectionInner, SectionTitle, TagBadge};
use crate::components::{
    about::About,
    hero::Hero,
    state::{ErrorScreen, LoadingScreen},
    timeline::Timeline,
};
use crate::date_utils::format_display_date;
use crate::i18n::{use_language, Language};
use crate::seo::{PersonJsonLd, StaticPageSeo};
use crate::services::api;

const LAST_PROJECTS_COUNT: usize = 6;

// ── Sub-components ────────────────────────────────────────────────────────

#[component]
fn LatestProjectsSection(projects: Vec<ProjectSummary>) -> impl IntoView {
    let lang = use_language();
    let mut latest_projects = projects;
    latest_projects.sort_by(|a, b| b.released_at.cmp(&a.released_at));

    let title = move || match lang.get() {
        Language::Fr => "Derniers projets",
        Language::En => "Latest projects",
    };

    let empty = move || match lang.get() {
        Language::Fr => "Aucun projet à afficher pour le moment.",
        Language::En => "No project to display yet.",
    };

    let open_label = move || match lang.get() {
        Language::Fr => "Ouvrir",
        Language::En => "Open",
    };

    view! {
        <section>
            <SectionInner>
                <SectionTitle>{title}</SectionTitle>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    {if latest_projects.is_empty() {
                        view! {
                            <Card class="p-4 md:col-span-2">
                                <p class="text-sm text-muted-foreground">{empty}</p>
                            </Card>
                        }
                            .into_any()
                    } else {
                        latest_projects
                            .iter()
                            .take(LAST_PROJECTS_COUNT)
                            .map(|project| {
                                let title = project.title.clone();
                                let description = project.description.clone();
                                let released_at_raw = project.released_at.clone();
                                let tags = project.tags.clone();
                                let techno = project.techno.clone();
                                let image = crate::media::media_url(&project.image);
                                let project_url = format!(
                                    "/{}",
                                    project.handle.trim_start_matches('/'),
                                );
                                view! {
                                    <LinkCard class="p-4">
                                        {image
                                            .map(|src| {
                                                view! {
                                                    <a href=project_url.clone() tabindex="-1" aria-hidden="true">
                                                        <img
                                                            src=src
                                                            alt=""
                                                            width="640"
                                                            height="320"
                                                            loading="lazy"
                                                            decoding="async"
                                                            class="w-full aspect-[2/1] object-cover rounded border border-border mb-3"
                                                        />
                                                    </a>
                                                }
                                            })}
                                        <span class="text-[0.7rem] uppercase tracking-widest font-mono font-semibold text-accent">
                                            {move || format_display_date(&released_at_raw, lang.get())}
                                        </span>
                                        <h3 class="text-base font-bold mt-1 mb-1">
                                            <a
                                                href=project_url.clone()
                                                class="hover:text-primary transition-colors underline-offset-2 hover:underline"
                                            >
                                                {title}
                                            </a>
                                        </h3>
                                        <p class="text-sm text-muted-foreground line-clamp-3">
                                            {description}
                                        </p>
                                        <div class="flex flex-wrap gap-1.5 mt-3">
                                            {techno
                                                .into_iter()
                                                .take(3)
                                                .map(|item| {
                                                    view! {
                                                        <TagBadge>
                                                            {item}
                                                        </TagBadge>
                                                    }
                                                })
                                                .collect_view()}
                                            {tags
                                                .into_iter()
                                                .take(2)
                                                .map(|item| {
                                                    view! {
                                                        <TagBadge class="border-primary/30 text-primary">
                                                            {format!("#{}", item)}
                                                        </TagBadge>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                        <div class="mt-3 flex items-center justify-end gap-2">
                                            <a
                                                href=project_url
                                                class="text-sm text-primary hover:text-foreground underline-offset-2 hover:underline"
                                            >
                                                {open_label}
                                            </a>
                                        </div>
                                    </LinkCard>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </div>
            </SectionInner>
        </section>
    }
}

/// Renders the full home page content once data is available.
#[component]
fn HomeContent(data: HomeResponse, projects: Vec<ProjectSummary>) -> impl IntoView {
    // Reading order: who (hero) → proof (projects) → trajectory → voice.
    view! {
        <PersonJsonLd data=data.clone() />
        <Hero data=data.clone() />
        <LatestProjectsSection projects=projects />
        <Timeline data=data.clone() limit=3 />
        <About data=data />
    }
}

// ── Home page component ───────────────────────────────────────────────────

/// Home page.
#[component]
pub fn HomePage() -> impl IntoView {
    let home_data = Resource::new(|| (), |_| api::home());
    let projects_data = Resource::new(|| (), |_| api::projects_nav());

    let home_data_for_retry = home_data;
    let projects_data_for_retry = projects_data;
    let retry = Callback::new(move |_: ()| {
        home_data_for_retry.refetch();
        projects_data_for_retry.refetch();
    });

    view! {
        <div class="home-page">
            <StaticPageSeo
                title="Maxime Leriche | Portfolio DevOps passionné"
                description="Portfolio de Maxime Leriche alias Batleforc, ingénieur DevOps passionné : projets Kubernetes, GitOps (ArgoCD), Rust, sandbox et retours d'expérience sur l'architecture cloud-native."
                path="/"
            />
            <Suspense fallback=move || {
                view! { <LoadingScreen /> }
            }>
                {move || {
                    match home_data.get() {
                        Some(Some(data)) => {
                            view! {
                                <HomeContent
                                    data=data
                                    projects=projects_data.get().flatten().unwrap_or_default()
                                />
                            }
                                .into_any()
                        }
                        Some(None) => view! { <ErrorScreen on_retry=retry /> }.into_any(),
                        None => ().into_any(),
                    }
                }}
            </Suspense>
        </div>
    }
}
