use leptos::prelude::*;
use tw_merge::IntoTailwindClass;

#[cfg(not(feature = "ssr"))]
use web_sys::js_sys;

use crate::components::quest::{
    ArticleItem, Branch, Journal, MainQuest, Plate, Stamp, build_journal, filter_status,
    is_planned, quest_target,
};
use crate::components::ui::{
    ButtonClass, ButtonSize, ButtonVariant, Card, LinkCard, PageTitle, SectionInner, TagBadge,
};
use crate::i18n::{Language, use_language, use_localize, use_translations};
use crate::seo::StaticPageSeo;
use crate::services::api;
use model::QuestStatus;
use model::api::ProjectSummary;

/// Side quests per page.
const PROJECTS_PER_PAGE: usize = 6;
/// Cards shown before a "+n" link: chantiers per main quest, articles per chantier.
const MAX_CHANTIERS: usize = 6;
const MAX_ARTICLES: usize = 3;

#[cfg(not(feature = "ssr"))]
fn decode_query_component(value: &str) -> String {
    let normalized = value.replace('+', " ");
    js_sys::decode_uri_component(&normalized)
        .map(|s| s.into())
        .unwrap_or(normalized)
}

#[cfg(not(feature = "ssr"))]
fn encode_query_component(value: &str) -> String {
    js_sys::encode_uri_component(value).into()
}

#[derive(Clone, Debug, PartialEq)]
struct Filters {
    query: String,
    tag: String,
    techno: String,
    status: String,
}

impl Filters {
    fn active_selects(&self) -> usize {
        [&self.tag, &self.techno, &self.status]
            .iter()
            .filter(|v| v.as_str() != "all")
            .count()
    }

    fn is_active(&self) -> bool {
        !self.query.trim().is_empty() || self.active_selects() > 0
    }

    fn matches(&self, project: &ProjectSummary) -> bool {
        let query = self.query.trim().to_lowercase();
        let match_query = query.is_empty()
            || format!(
                "{} {} {} {}",
                project.title,
                project.description,
                project.tags.join(" "),
                project.techno.join(" "),
            )
            .to_lowercase()
            .contains(&query);
        let match_tag = self.tag == "all" || project.tags.iter().any(|t| t == &self.tag);
        let match_techno = self.techno == "all" || project.techno.iter().any(|t| t == &self.techno);
        let match_status = match self.status.as_str() {
            "active" => filter_status(project) == QuestStatus::Active,
            "done" => filter_status(project) == QuestStatus::Done,
            "abandoned" => filter_status(project) == QuestStatus::Abandoned,
            _ => true,
        };
        match_query && match_tag && match_techno && match_status
    }
}

/// Keep what matches, with the structure around it: a parent that matches keeps all
/// its children, otherwise it stays only for its matching children.
fn filter_journal(journal: Journal, filters: &Filters) -> Journal {
    if !filters.is_active() {
        return journal;
    }
    let keep = |p: &ProjectSummary| filters.matches(p);
    let prune = |b: Branch| -> Option<Branch> {
        if keep(&b.node) {
            return Some(b);
        }
        let articles: Vec<_> = b.articles.into_iter().filter(|a| keep(a)).collect();
        (!articles.is_empty()).then_some(Branch { articles, ..b })
    };
    let mains = journal
        .mains
        .into_iter()
        .filter_map(|m| {
            if keep(&m.node) {
                return Some(m);
            }
            let chantiers: Vec<_> = m.chantiers.into_iter().filter_map(prune).collect();
            let tools: Vec<_> = m.tools.into_iter().filter_map(prune).collect();
            let articles: Vec<_> = m.articles.into_iter().filter(|a| keep(a)).collect();
            (!chantiers.is_empty() || !tools.is_empty() || !articles.is_empty()).then_some(
                MainQuest {
                    chantiers,
                    tools,
                    articles,
                    ..m
                },
            )
        })
        .collect();
    Journal {
        mains,
        upcoming: journal.upcoming.into_iter().filter(|p| keep(p)).collect(),
        sides: journal.sides.into_iter().filter(|p| keep(p)).collect(),
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn count_line(journal: &Journal, lang: Language) -> String {
    let quests = journal.mains.len().saturating_add(journal.sides.len());
    let chantiers: usize = journal.mains.iter().map(|m| m.chantiers.len()).sum();
    let tools: usize = journal.mains.iter().map(|m| m.tools.len()).sum();
    let parts = match lang {
        Language::Fr => [
            plural(quests, "quête", "quêtes"),
            plural(chantiers, "chantier", "chantiers"),
            plural(tools, "outil forgé", "outils forgés"),
        ],
        Language::En => [
            plural(quests, "quest", "quests"),
            plural(chantiers, "workstream", "workstreams"),
            plural(tools, "forged tool", "forged tools"),
        ],
    };
    // Quests always shown; empty chantier/tool counts would only add noise.
    let [quests, chantiers, tools] = parts;
    std::iter::once(quests)
        .chain(
            [chantiers, tools]
                .into_iter()
                .filter(|part| !part.starts_with("0 ")),
        )
        .collect::<Vec<_>>()
        .join(" · ")
}

fn active_filters_label(n: usize, lang: Language) -> String {
    match (lang, n) {
        (Language::Fr, 0) => "aucun filtre actif".to_string(),
        (Language::Fr, n) => plural(n, "filtre actif", "filtres actifs"),
        (Language::En, 0) => "no active filter".to_string(),
        (Language::En, n) => plural(n, "active filter", "active filters"),
    }
}

#[cfg(not(feature = "ssr"))]
fn read_projects_query_from_url() -> (Filters, usize) {
    let mut filters = Filters {
        query: String::new(),
        tag: "all".into(),
        techno: "all".into(),
        status: "all".into(),
    };
    let mut page = 1usize;
    let Some(window) = web_sys::window() else {
        return (filters, page);
    };
    let query = window.location().search().ok().unwrap_or_default();
    for pair in query.trim_start_matches('?').split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let key = decode_query_component(parts.next().unwrap_or_default());
        let val = decode_query_component(parts.next().unwrap_or_default());
        match key.as_str() {
            "q" => filters.query = val,
            "tag" if !val.is_empty() => filters.tag = val,
            "tech" if !val.is_empty() => filters.techno = val,
            "status" if !val.is_empty() => filters.status = val,
            "page" => {
                if let Ok(parsed) = val.parse::<usize>() {
                    page = parsed.max(1);
                }
            }
            _ => {}
        }
    }
    (filters, page)
}

#[cfg(not(feature = "ssr"))]
fn sync_projects_query_to_url(filters: &Filters, page: usize) {
    let mut pairs: Vec<String> = Vec::new();
    if !filters.query.trim().is_empty() {
        pairs.push(format!(
            "q={}",
            encode_query_component(filters.query.trim())
        ));
    }
    for (key, value) in [
        ("tag", &filters.tag),
        ("tech", &filters.techno),
        ("status", &filters.status),
    ] {
        if value != "all" {
            pairs.push(format!("{key}={}", encode_query_component(value)));
        }
    }
    if page > 1 {
        pairs.push(format!("page={page}"));
    }
    let query = if pairs.is_empty() {
        String::new()
    } else {
        format!("?{}", pairs.join("&"))
    };
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(pathname) = window.location().pathname() else {
        return;
    };
    if let Ok(history) = window.history() {
        // Failing only leaves the URL without the filters: log it, the page keeps working.
        if let Err(err) = history.replace_state_with_url(
            &wasm_bindgen::JsValue::NULL,
            "",
            Some(&format!("{pathname}{query}")),
        ) {
            leptos::logging::warn!("projects: could not sync the filters to the URL: {err:?}");
        }
    }
}

#[component]
pub fn ProjectsPage() -> impl IntoView {
    let t = use_translations();
    let projects_res = Resource::new(|| (), |_| api::projects_nav());

    view! {
        <StaticPageSeo
            title=move || t.get().seo_projects_title
            description=move || t.get().seo_projects_description
            path="/projects"
        />
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <SectionInner>
                <PageTitle>{move || t.get().nav_projects}</PageTitle>
                <p class="text-muted-foreground mb-8 max-w-[60ch]">{move || t.get().projects_page_intro}</p>

                <Suspense fallback=move || {
                    view! {
                        <Card class="p-5">
                            <p class="text-sm text-muted-foreground">
                                {move || t.get().projects_loading}
                            </p>
                        </Card>
                    }
                }>
                    {move || {
                        projects_res
                            .get()
                            .map(|projects| {
                                view! { <QuestJournal projects=projects.unwrap_or_default() /> }
                            })
                    }}
                </Suspense>
            </SectionInner>
        </section>
    }
}

/// External-link arrow plus its screen-reader label.
#[component]
fn ExternalMark() -> impl IntoView {
    let t = use_translations();
    view! {
        <svg width="12" height="12" viewBox="0 0 14 14" aria-hidden="true">
            <path d="M5 2h7v7M12 2L3 11" fill="none" stroke="currentColor" stroke-width="2"></path>
        </svg>
        <span class="sr-only">{move || t.get().projects_external}</span>
    }
}

/// Link to an entry, honouring its `redirect`.
#[component]
fn QuestLink(project: ProjectSummary, #[prop(into, optional)] class: String) -> impl IntoView {
    let loc = use_localize();
    let (href, external) = quest_target(&project);
    view! {
        <a href=loc(&href) class=class>
            {project.title}
            {external.then(|| view! { " " <ExternalMark /> })}
        </a>
    }
}

/// Filters and the journal over the loaded projects. A child component so its memos
/// read plain data, not the resource (which must be read inside `<Suspense/>`).
#[component]
fn QuestJournal(projects: Vec<ProjectSummary>) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let lang = use_language();
    let t = use_translations();
    let mut projects = projects;
    projects.sort_by(|a, b| b.released_at.cmp(&a.released_at));
    let projects_data = Signal::stored(projects);

    let filters = RwSignal::new(Filters {
        query: String::new(),
        tag: "all".into(),
        techno: "all".into(),
        status: "all".into(),
    });
    let current_page = RwSignal::new(1usize);
    let query_hydrated = RwSignal::new(false);
    let search_input_ref: NodeRef<leptos::html::Input> = NodeRef::new();

    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| {
        if query_hydrated.get() {
            return;
        }
        let (from_url, page) = read_projects_query_from_url();
        filters.set(from_url);
        current_page.set(page.max(1));
        query_hydrated.set(true);
    });
    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| {
        if query_hydrated.get() {
            sync_projects_query_to_url(&filters.get(), current_page.get().max(1));
        }
    });
    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| {
        if !query_hydrated.get() {
            return;
        }
        let search = filters.with(|f| f.query.clone());
        if let Some(input) = search_input_ref.get() {
            input.set_value(&search);
        }
    });
    #[cfg(feature = "ssr")]
    let _ = (&query_hydrated, &search_input_ref);

    let unique = move |pick: fn(&ProjectSummary) -> &Vec<String>| {
        Memo::new(move |_| {
            let mut values: Vec<String> = projects_data
                .with(|all| all.iter().flat_map(|p| pick(p).iter().cloned()).collect());
            values.sort();
            values.dedup();
            values
        })
    };
    let unique_tags = unique(|p| &p.tags);
    let unique_techno = unique(|p| &p.techno);

    let tree = Memo::new(move |_| projects_data.with(|all| build_journal(all)));
    let journal = Memo::new(move |_| filters.with(|f| filter_journal(tree.get(), f)));
    let filtering = Memo::new(move |_| filters.with(Filters::is_active));

    let total_pages =
        Memo::new(move |_| journal.with(|j| j.sides.len().div_ceil(PROJECTS_PER_PAGE).max(1)));
    Effect::new(move |_| {
        let total = total_pages.get();
        if current_page.get() > total {
            current_page.set(total);
        }
    });

    let set = move |apply: fn(&mut Filters, String)| {
        move |ev: leptos::ev::Event| {
            let value = event_target_value(&ev);
            filters.update(|f| apply(f, value));
            current_page.set(1);
        }
    };

    let select = move |label: fn(&crate::i18n::Translations) -> &'static str,
                       options: Signal<Vec<(String, String)>>,
                       current: fn(&Filters) -> String,
                       apply: fn(&mut Filters, String)| {
        view! {
            <label class="flex flex-col gap-1 text-sm text-muted-foreground flex-[1_1_11rem]">
                {move || label(t.get())}
                <select
                    class="h-11 px-3 rounded border border-muted-foreground bg-background text-foreground text-base"
                    on:change=set(apply)
                >
                    {move || {
                        options
                            .get()
                            .into_iter()
                            .map(|(value, text)| {
                                let selected_value = value.clone();
                                view! {
                                    <option
                                        value=value
                                        selected=move || filters.with(|f| current(f) == selected_value)
                                    >
                                        {text}
                                    </option>
                                }
                            })
                            .collect_view()
                    }}
                </select>
            </label>
        }
    };
    let with_all = move |values: Memo<Vec<String>>| {
        Signal::derive(move || {
            let mut options = vec![("all".to_string(), t.get().projects_all_label.to_string())];
            options.extend(values.get().into_iter().map(|v| (v.clone(), v)));
            options
        })
    };
    let status_options = Signal::derive(move || {
        let t = t.get();
        vec![
            ("all".to_string(), t.projects_all_label.to_string()),
            ("active".to_string(), t.status_active.to_string()),
            ("done".to_string(), t.status_done.to_string()),
            ("abandoned".to_string(), t.status_abandoned.to_string()),
        ]
    });

    let ghost_btn = ButtonClass {
        variant: ButtonVariant::Ghost,
        size: ButtonSize::Default,
    }
    .to_class();
    let outline_btn = ButtonClass {
        variant: ButtonVariant::Outline,
        size: ButtonSize::Default,
    }
    .to_class();

    let reset_btn = ghost_btn.clone();
    view! {
        <search role="search" class="block mb-12">
            <Card class="p-4 flex flex-col gap-3">
                <label class="flex flex-col gap-1 text-sm text-muted-foreground">
                    {move || t.get().projects_search_label}
                    <input
                        node_ref=search_input_ref
                        type="search"
                        class="h-11 px-3 rounded border border-muted-foreground bg-background text-foreground text-base"
                        placeholder=move || t.get().projects_search_placeholder
                        on:input=set(|f, v| f.query = v)
                    />
                </label>
                <details class="group">
                    <summary class="inline-flex flex-wrap items-center gap-x-2 min-h-11 cursor-pointer list-none font-mono text-sm text-primary [&::-webkit-details-marker]:hidden">
                        <span class="whitespace-nowrap">{move || t.get().projects_more_filters}</span>
                        <span class="whitespace-nowrap text-muted-foreground">
                            {move || format!("· {}", active_filters_label(filters.with(Filters::active_selects), lang.get()))}
                        </span>
                        <svg class="transition-transform group-open:rotate-180 motion-reduce:transition-none" width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
                            <path d="M2 4l4 4 4-4" fill="none" stroke="currentColor" stroke-width="2"></path>
                        </svg>
                    </summary>
                    <div class="flex flex-wrap gap-3 pt-2">
                        {select(|t| t.projects_tag_label, with_all(unique_tags), |f| f.tag.clone(), |f, v| f.tag = v)}
                        {select(|t| t.projects_techno_label, with_all(unique_techno), |f| f.techno.clone(), |f, v| f.techno = v)}
                        {select(|t| t.projects_status_label, status_options, |f| f.status.clone(), |f, v| f.status = v)}
                    </div>
                </details>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <p role="status" class="text-sm text-muted-foreground">
                        {move || {
                            journal.with(|j| {
                                if j.mains.is_empty() && j.sides.is_empty() && j.upcoming.is_empty() {
                                    t.get().projects_no_result_label.to_string()
                                } else if total_pages.get() > 1 {
                                    format!("{} · {} {}/{}", count_line(j, lang.get()), t.get().projects_page_word, current_page.get(), total_pages.get())
                                } else {
                                    count_line(j, lang.get())
                                }
                            })
                        }}
                    </p>
                    <Show when=move || filtering.get()>
                        <button
                            type="button"
                            class=reset_btn.clone()
                            on:click=move |_| {
                                filters.set(Filters {
                                    query: String::new(),
                                    tag: "all".into(),
                                    techno: "all".into(),
                                    status: "all".into(),
                                });
                                current_page.set(1);
                            }
                        >
                            {move || t.get().projects_reset}
                        </button>
                    </Show>
                </div>
            </Card>
        </search>

        {move || {
            let j = journal.get();
            if j.mains.is_empty() && j.sides.is_empty() && j.upcoming.is_empty() {
                return view! {
                    <section aria-labelledby="quests-empty" class="flex flex-col items-start gap-4 p-10 border border-dashed border-muted-foreground">
                        <h2 id="quests-empty" class="font-mono text-2xl font-bold">{move || t.get().projects_empty_title}</h2>
                        <p class="text-muted-foreground max-w-[60ch]">{move || t.get().projects_empty_hint}</p>
                        <a href=loc("/technologies") class=outline_btn.clone()>{move || t.get().projects_tech_map}</a>
                    </section>
                }
                    .into_any();
            }
            let page = current_page.get().max(1);
            let pages = total_pages.get();
            let sides: Vec<_> = j
                .sides
                .iter()
                .skip(page.saturating_sub(1).saturating_mul(PROJECTS_PER_PAGE))
                .take(PROJECTS_PER_PAGE)
                .cloned()
                .collect();
            let side_count = j.sides.len();
            view! {
                <div class="flex flex-col gap-14">
                    {(!j.mains.is_empty() || !j.upcoming.is_empty()).then(|| view! {
                        <section aria-labelledby="quests-main" class="flex flex-col gap-5">
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
                                <h2 id="quests-main" class="font-mono text-2xl sm:text-3xl font-bold">{move || t.get().projects_main_heading}</h2>
                                <div class="flex flex-wrap gap-x-8 gap-y-2">
                                    {j.upcoming.iter().cloned().map(|next| view! {
                                        <p class="flex items-center gap-2.5 text-sm text-muted-foreground">
                                            {move || t.get().projects_next_main}
                                            <QuestLink project=next class="text-foreground underline decoration-muted-foreground underline-offset-4 hover:decoration-primary" />
                                            <Stamp status=QuestStatus::Planned upcoming=true />
                                        </p>
                                    }).collect_view()}
                                </div>
                            </div>
                            {j.mains.into_iter().map(|main| view! { <MainQuestBlock main=main /> }).collect_view()}
                        </section>
                    })}

                    {(side_count > 0).then(|| view! {
                        <section aria-labelledby="quests-side" class="flex flex-col gap-5">
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
                                <h2 id="quests-side" tabindex="-1" class="font-mono text-2xl sm:text-3xl font-bold">{move || t.get().projects_side_heading}</h2>
                                <p class="font-mono text-sm text-muted-foreground">
                                    {move || match lang.get() {
                                        Language::Fr => plural(side_count, "quête", "quêtes"),
                                        Language::En => plural(side_count, "quest", "quests"),
                                    }}
                                </p>
                            </div>
                            <ul class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,17.5rem),1fr))] gap-5">
                                {sides.into_iter().map(|side| view! { <li><SideQuestCard project=side /></li> }).collect_view()}
                            </ul>
                            {(pages > 1).then(|| view! {
                                <nav aria-label=move || t.get().projects_pagination class="flex items-center justify-between gap-3">
                                    <button type="button" class=ghost_btn.clone() disabled=page <= 1 on:click=move |_| { current_page.update(|p| *p = p.saturating_sub(1).max(1)); focus_side_heading(); }>
                                        {move || t.get().projects_prev_label}
                                    </button>
                                    <p class="text-sm text-muted-foreground font-mono">
                                        <span class="sr-only">{move || t.get().projects_page_word} " "</span>
                                        {page}
                                        <span aria-hidden="true">"/"</span>
                                        <span class="sr-only">" " {move || t.get().projects_of_word} " "</span>
                                        {pages}
                                    </p>
                                    <button type="button" class=outline_btn.clone() disabled=page >= pages on:click=move |_| { current_page.update(|p| *p = p.saturating_add(1).min(pages)); focus_side_heading(); }>
                                        {move || t.get().projects_next_label}
                                    </button>
                                </nav>
                            })}
                        </section>
                    })}
                </div>
            }
                .into_any()
        }}
    }
}

/// The page list is re-rendered on a page change, which drops the focus: put it back on
/// the section heading once the new page is in the DOM.
fn focus_side_heading() {
    #[cfg(not(feature = "ssr"))]
    set_timeout(
        || {
            use wasm_bindgen::JsCast;
            if let Some(heading) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("quests-side"))
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                && let Err(err) = heading.focus()
            {
                leptos::logging::warn!(
                    "pagination: could not focus the side quests heading: {err:?}"
                );
            }
        },
        std::time::Duration::ZERO,
    );
}

#[component]
fn MainQuestBlock(main: MainQuest) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let lang = use_language();
    let MainQuest {
        node,
        status,
        chantiers,
        tools,
        articles,
    } = main;
    let heading_id = format!("quest-{}", node.handle.replace('/', "-"));
    let own_page = loc(&format!("/{}", node.handle.trim_start_matches('/')));
    let (follow_href, follow_external) = quest_target(&node);
    let docs = node.quest.as_ref().and_then(|q| q.docs.clone());
    let (written, planned): (Vec<Branch>, Vec<Branch>) = chantiers
        .into_iter()
        .partition(|c| c.status != QuestStatus::Planned);
    let article_count = written
        .iter()
        .chain(tools.iter())
        .flat_map(|b| b.articles.iter())
        .chain(articles.iter())
        .filter(|a| !is_planned(a))
        .count();
    let stats = {
        let (c, o) = (written.len().saturating_add(planned.len()), tools.len());
        move || {
            let parts = match lang.get() {
                Language::Fr => [
                    plural(c, "chantier", "chantiers"),
                    plural(o, "outil", "outils"),
                    plural(article_count, "article", "articles"),
                ],
                Language::En => [
                    plural(c, "workstream", "workstreams"),
                    plural(o, "tool", "tools"),
                    plural(article_count, "article", "articles"),
                ],
            };
            parts
                .into_iter()
                .filter(|part| !part.starts_with("0 "))
                .collect::<Vec<_>>()
                .join(" · ")
        }
    };
    let child_count = [written.len(), planned.len(), tools.len(), articles.len()]
        .into_iter()
        .fold(0usize, usize::saturating_add);
    let hidden_chantiers = written.len().saturating_sub(MAX_CHANTIERS);
    let primary = ButtonClass {
        variant: ButtonVariant::Primary,
        size: ButtonSize::Default,
    }
    .to_class();
    let outline = ButtonClass {
        variant: ButtonVariant::Outline,
        size: ButtonSize::Default,
    }
    .to_class();
    let labelled_by = heading_id.clone();
    let follow = if follow_external {
        follow_href
    } else {
        own_page.clone()
    };
    let more_chantiers = own_page.clone();
    let more_articles = own_page;

    view! {
        <div>
            <Plate class="p-6 sm:p-10">
                <article aria-labelledby=labelled_by class="flex flex-wrap gap-8">
                    <div class="flex-[1_1_28rem] max-w-[72ch] min-w-0 flex flex-col gap-3.5">
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-3">
                            <h3 id=heading_id class="font-mono text-3xl sm:text-4xl font-bold leading-tight">{node.title.clone()}</h3>
                            <Stamp status=status />
                        </div>
                        <p class="text-lg leading-relaxed max-w-[52ch]">{node.description.clone()}</p>
                        <div class="flex flex-wrap gap-1.5">
                            {node.techno.iter().cloned().map(|item| view! { <TagBadge>{item}</TagBadge> }).collect_view()}
                        </div>
                    </div>
                    <div class="flex-[0_1_auto] flex flex-col justify-end gap-3">
                        <p class="font-mono text-sm text-muted-foreground">{stats}</p>
                        <a href=follow class=format!("{primary} self-start")>
                            {move || t.get().projects_follow}
                            {follow_external.then(|| view! { " " <ExternalMark /> })}
                        </a>
                        {docs.map(|url| view! {
                            <a href=url class=format!("{outline} self-start")>{move || t.get().projects_official_doc} " " <ExternalMark /></a>
                        })}
                    </div>
                </article>
            </Plate>

            {(child_count > 0).then(|| view! {
                <details class="group" open=true>
                    <summary class="flex items-center justify-between gap-4 min-h-12 px-5 border border-t-0 border-accent/55 bg-card cursor-pointer list-none font-mono text-sm text-primary [&::-webkit-details-marker]:hidden">
                        <span>{move || format!("{} ({child_count})", t.get().projects_children_toggle)}</span>
                        <svg class="transition-transform group-open:rotate-180 motion-reduce:transition-none" width="14" height="14" viewBox="0 0 12 12" aria-hidden="true">
                            <path d="M2 4l4 4 4-4" fill="none" stroke="currentColor" stroke-width="2"></path>
                        </svg>
                    </summary>
                    <div class="relative flex flex-col gap-3 pt-7 pb-2 pl-11">
                        <span aria-hidden="true" class="absolute left-[15px] top-0 bottom-0 w-[2px] bg-[repeating-linear-gradient(var(--accent)_0_6px,transparent_6px_10px)]"></span>

                        {(!written.is_empty() || !planned.is_empty()).then(|| view! {
                            <h4 class="font-mono text-sm font-semibold uppercase tracking-[0.12em] text-primary">{move || t.get().projects_chantiers}</h4>
                        })}
                        {(!written.is_empty()).then(|| view! {
                            <ul class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,17.5rem),1fr))] gap-5">
                                {written.into_iter().take(MAX_CHANTIERS).map(|b| view! { <li><BranchCard branch=b /></li> }).collect_view()}
                            </ul>
                        })}
                        {(hidden_chantiers > 0).then(|| view! {
                            <a href=more_chantiers class="self-start min-h-11 inline-flex items-center font-mono text-sm text-primary underline underline-offset-4">
                                {move || format!("+{hidden_chantiers} {}", t.get().projects_more_chantiers)}
                            </a>
                        })}
                        {(!planned.is_empty()).then(|| view! {
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5 border border-dashed border-muted-foreground text-sm">
                                <Stamp status=QuestStatus::Planned />
                                <ul class="flex flex-wrap items-center gap-x-3 gap-y-1">
                                    {planned.into_iter().map(|b| view! {
                                        <li><QuestLink project=b.node class="text-foreground hover:text-primary" /></li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        })}

                        {(!tools.is_empty()).then(|| view! {
                            <h4 class="mt-7 font-mono text-sm font-semibold uppercase tracking-[0.12em] text-primary">{move || t.get().projects_tools}</h4>
                            <ul class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,32rem),1fr))] gap-5">
                                {tools.into_iter().map(|b| view! { <li><ToolPlate branch=b /></li> }).collect_view()}
                            </ul>
                        })}

                        {(!articles.is_empty()).then(|| view! {
                            <h4 class="mt-7 font-mono text-sm font-semibold uppercase tracking-[0.12em] text-primary">{move || t.get().projects_articles}</h4>
                            <ArticleList articles=articles more_href=more_articles />
                        })}
                    </div>
                </details>
            })}
        </div>
    }
}

#[component]
fn ArticleList(articles: Vec<ProjectSummary>, more_href: String) -> impl IntoView {
    let t = use_translations();
    let hidden = articles.len().saturating_sub(MAX_ARTICLES);
    view! {
        <ul class="flex flex-col">
            {articles.into_iter().take(MAX_ARTICLES).map(|a| view! {
                <li>
                    <ArticleItem article=a class="flex items-center min-h-11 underline decoration-muted-foreground underline-offset-4 hover:decoration-primary" />
                </li>
            }).collect_view()}
        </ul>
        {(hidden > 0).then(|| view! {
            <a href=more_href class="self-start min-h-11 inline-flex items-center font-mono text-sm text-primary underline underline-offset-4">
                {move || format!("+{hidden} {}", t.get().projects_more_articles)}
            </a>
        })}
    }
}

#[component]
fn BranchCard(branch: Branch) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let Branch {
        node,
        articles,
        status,
    } = branch;
    let n = articles.iter().filter(|a| !is_planned(a)).count();
    let page = loc(&format!("/{}", node.handle.trim_start_matches('/')));
    view! {
        <Card class="h-full p-5 flex flex-col gap-2">
            <div class="flex flex-wrap items-start justify-between gap-x-3 gap-y-2">
                <h5 class="font-mono text-lg font-bold"><QuestLink project=node class="hover:text-primary" /></h5>
                <Stamp status=status />
            </div>
            <ArticleList articles=articles more_href=page />
            <p class="mt-auto font-mono text-sm text-muted-foreground">
                {plural(n, "article", "articles")}
            </p>
        </Card>
    }
}

#[component]
fn ToolPlate(branch: Branch) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let Branch {
        node,
        articles,
        status,
    } = branch;
    let docs = node.quest.as_ref().and_then(|q| q.docs.clone());
    let description = node.description.clone();
    let page = loc(&format!("/{}", node.handle.trim_start_matches('/')));
    view! {
        <Plate class="h-full flex flex-wrap gap-6 p-7">
            <div class="flex-[1_1_13rem] flex flex-col gap-3">
                <div class="flex flex-wrap items-start justify-between gap-x-3 gap-y-2">
                    <h5 class="font-mono text-2xl font-bold"><QuestLink project=node class="hover:text-primary" /></h5>
                    <Stamp status=status />
                </div>
                <p class="text-muted-foreground leading-relaxed">{description}</p>
            </div>
            <div class="flex-[1_1_13rem] flex flex-col gap-1">
                <ArticleList articles=articles more_href=page />
                {docs.map(|url| view! {
                    <a href=url class="inline-flex items-center gap-1.5 min-h-11 font-mono text-sm text-primary">
                        {move || t.get().projects_official_doc} " " <ExternalMark />
                    </a>
                })}
            </div>
        </Plate>
    }
}

#[component]
fn SideQuestCard(project: ProjectSummary) -> impl IntoView {
    let status = project
        .quest
        .as_ref()
        .and_then(|q| q.status)
        .unwrap_or(QuestStatus::Active);
    let description = project.description.clone();
    let techno: Vec<String> = project.techno.iter().take(4).cloned().collect();
    let title_class = if status == QuestStatus::Abandoned {
        "after:absolute after:inset-0 line-through decoration-muted-foreground hover:text-primary"
    } else {
        "after:absolute after:inset-0 hover:text-primary"
    };
    view! {
        <LinkCard class="h-full p-5 flex flex-col gap-3">
            <div class="flex flex-wrap items-start justify-between gap-x-3 gap-y-2">
                <h3 class="font-mono text-lg font-bold"><QuestLink project=project class=title_class /></h3>
                <Stamp status=status />
            </div>
            <p class="text-sm text-muted-foreground leading-relaxed line-clamp-3">{description}</p>
            <div class="mt-auto flex flex-wrap gap-1.5">
                {techno.into_iter().map(|item| view! { <TagBadge>{item}</TagBadge> }).collect_view()}
            </div>
        </LinkCard>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{QuestKind, QuestMeta};

    fn p(
        handle: &str,
        kind: Option<QuestKind>,
        parent: Option<&str>,
        techno: &[&str],
    ) -> ProjectSummary {
        ProjectSummary {
            handle: handle.into(),
            title: handle.into(),
            techno: techno.iter().map(|s| s.to_string()).collect(),
            quest: Some(QuestMeta {
                kind,
                parent: parent.map(str::to_string),
                ..QuestMeta::default()
            }),
            ..ProjectSummary::default()
        }
    }

    #[test]
    fn filtering_keeps_the_arc_around_matching_articles() {
        let all = vec![
            p("weebo", Some(QuestKind::Main), None, &[]),
            p("git", Some(QuestKind::Side), Some("weebo"), &[]),
            p("forgejo", None, Some("git"), &["Forgejo"]),
            p("vpn", Some(QuestKind::Side), Some("weebo"), &[]),
            p("netbird", None, Some("vpn"), &["Netbird"]),
            p("poc", Some(QuestKind::Side), None, &["ArgoCD"]),
        ];
        let filters = Filters {
            query: "forgejo".into(),
            tag: "all".into(),
            techno: "all".into(),
            status: "all".into(),
        };
        let j = filter_journal(build_journal(&all), &filters);
        assert_eq!(j.mains.len(), 1);
        assert_eq!(j.mains[0].chantiers.len(), 1);
        assert_eq!(j.mains[0].chantiers[0].node.handle, "git");
        assert!(j.sides.is_empty());

        let none = Filters {
            query: "nothing".into(),
            ..filters
        };
        let j = filter_journal(build_journal(&all), &none);
        assert!(j.mains.is_empty() && j.sides.is_empty());
    }
}
