//! Quest journal pieces shared by the projects page and the quest pages: the status
//! stamp, the riveted plate, and the tree built from the `quest:` front matter.

use leptos::prelude::*;
use model::api::ProjectSummary;
use model::{QuestKind, QuestMeta, QuestStatus};

use crate::components::ui::Card;
use crate::i18n::{Translations, use_translations};
use crate::services::api;

/// Riveted copper plate: main quests and forged tools.
#[component]
pub fn Plate(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=format!(
            "relative bg-card border border-accent/55 shadow-[inset_0_0_0_4px_var(--background),inset_0_0_0_5px_color-mix(in_oklch,var(--accent)_20%,transparent)] {class}",
        )>
            <span aria-hidden="true" class="absolute top-3 left-3 size-2 rounded-full bg-accent"></span>
            <span aria-hidden="true" class="absolute top-3 right-3 size-2 rounded-full bg-accent"></span>
            <span aria-hidden="true" class="absolute bottom-3 left-3 size-2 rounded-full bg-accent"></span>
            <span aria-hidden="true" class="absolute bottom-3 right-3 size-2 rounded-full bg-accent"></span>
            {children()}
        </div>
    }
}

pub fn status_label(t: &Translations, status: QuestStatus, upcoming: bool) -> &'static str {
    match status {
        QuestStatus::Active => t.status_active,
        QuestStatus::Done => t.status_done,
        QuestStatus::Planned if upcoming => t.status_upcoming,
        QuestStatus::Planned => t.status_planned,
        QuestStatus::Abandoned => t.status_abandoned,
    }
}

/// Status stamp. `upcoming`: a planned main quest reads "À venir", not "À écrire".
#[component]
pub fn Stamp(status: QuestStatus, #[prop(optional)] upcoming: bool) -> impl IntoView {
    let t = use_translations();
    let tone = match status {
        QuestStatus::Active => "text-primary border-2",
        QuestStatus::Done => "text-accent border-2",
        QuestStatus::Planned if upcoming => "text-foreground border",
        QuestStatus::Planned => "text-muted-foreground border-2 border-dashed",
        QuestStatus::Abandoned => "text-muted-foreground border-2",
    };
    view! {
        <span class=format!(
            "inline-block shrink-0 whitespace-nowrap rounded-sm border-current px-2.5 py-1 font-mono text-xs font-bold uppercase tracking-[0.12em] -rotate-3 {tone}",
        )>
            <span class="sr-only">{move || t.get().status_prefix} " : "</span>
            {move || status_label(t.get(), status, upcoming)}
        </span>
    }
}

/// Where a quest card points: its `redirect` when set, else its own page. `true` = external.
pub fn quest_target(project: &ProjectSummary) -> (String, bool) {
    match project.quest.as_ref().and_then(|q| q.redirect.clone()) {
        Some(target) if target.starts_with("http://") || target.starts_with("https://") => {
            (target, true)
        }
        Some(target) => (format!("/{}", target.trim_start_matches('/')), false),
        None => (
            format!("/{}", project.handle.trim_start_matches('/')),
            false,
        ),
    }
}

fn kind(project: &ProjectSummary) -> Option<QuestKind> {
    project.quest.as_ref().and_then(|q| q.kind)
}

fn parent(project: &ProjectSummary) -> Option<&str> {
    project.quest.as_ref().and_then(|q| q.parent.as_deref())
}

fn explicit_status(project: &ProjectSummary) -> Option<QuestStatus> {
    project.quest.as_ref().and_then(|q| q.status)
}

/// An article announced but not written yet (`status: planned`): listed, not linked.
pub fn is_planned(project: &ProjectSummary) -> bool {
    explicit_status(project) == Some(QuestStatus::Planned)
}

/// Article line: a link, or the muted title with "(à écrire)" when still planned.
#[component]
pub fn ArticleItem(article: ProjectSummary, #[prop(into)] class: String) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    if is_planned(&article) {
        view! {
            <span class="flex items-center gap-2 min-h-11 text-muted-foreground">
                {article.title}
                <span class="shrink-0 whitespace-nowrap font-mono text-xs">{move || format!("({})", t.get().status_planned.to_lowercase())}</span>
            </span>
        }
        .into_any()
    } else {
        let (href, external) = quest_target(&article);
        view! {
            <a href=loc(&href) class=class>
                {article.title}
                {external.then(|| view! { <span class="sr-only">" " {move || t.get().projects_external}</span> })}
            </a>
        }
        .into_any()
    }
}

/// A chantier or a forged tool with its published articles.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub node: ProjectSummary,
    pub articles: Vec<ProjectSummary>,
    pub status: QuestStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MainQuest {
    pub node: ProjectSummary,
    pub status: QuestStatus,
    pub chantiers: Vec<Branch>,
    pub tools: Vec<Branch>,
    /// Articles attached straight to the main quest.
    pub articles: Vec<ProjectSummary>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Journal {
    pub mains: Vec<MainQuest>,
    /// Planned main quests, shown as "Prochaine : …".
    pub upcoming: Vec<ProjectSummary>,
    /// Independent projects (no parent), including legacy projects without `quest:`.
    pub sides: Vec<ProjectSummary>,
}

fn children_of<'a>(all: &'a [ProjectSummary], handle: &str) -> Vec<&'a ProjectSummary> {
    all.iter().filter(|p| parent(p) == Some(handle)).collect()
}

fn branch(node: &ProjectSummary, all: &[ProjectSummary]) -> Branch {
    let articles: Vec<ProjectSummary> = children_of(all, &node.handle)
        .into_iter()
        .filter(|p| kind(p).is_none())
        .cloned()
        .collect();
    // No status written: derived from how many of its articles are written.
    let published = articles.iter().filter(|a| !is_planned(a)).count();
    let status = explicit_status(node).unwrap_or(if published == 0 {
        QuestStatus::Planned
    } else if published < articles.len() {
        QuestStatus::Active
    } else {
        QuestStatus::Done
    });
    Branch {
        node: node.clone(),
        articles,
        status,
    }
}

/// Arrange the flat `/nav/projects` list into the journal tree.
pub fn build_journal(all: &[ProjectSummary]) -> Journal {
    let mut journal = Journal::default();
    for project in all {
        match (kind(project), parent(project)) {
            (Some(QuestKind::Main), _) => {
                let status = explicit_status(project).unwrap_or(QuestStatus::Active);
                if status == QuestStatus::Planned {
                    journal.upcoming.push(project.clone());
                    continue;
                }
                let children = children_of(all, &project.handle);
                let pick = |k: QuestKind| -> Vec<Branch> {
                    children
                        .iter()
                        .filter(|c| kind(c) == Some(k))
                        .map(|c| branch(c, all))
                        .collect()
                };
                journal.mains.push(MainQuest {
                    node: project.clone(),
                    status,
                    chantiers: pick(QuestKind::Side),
                    tools: pick(QuestKind::Product),
                    articles: children
                        .iter()
                        .filter(|c| kind(c).is_none())
                        .map(|c| (*c).clone())
                        .collect(),
                });
            }
            // Children are placed under their parent; an orphan child (parent hidden or
            // misspelled) falls back to the side quests rather than disappearing.
            (_, Some(p)) if all.iter().any(|x| x.handle == p) => {}
            _ => journal.sides.push(project.clone()),
        }
    }
    journal
}

/// Status used by the filter: articles count as done (they are published).
pub fn filter_status(project: &ProjectSummary) -> QuestStatus {
    explicit_status(project).unwrap_or(match kind(project) {
        None => QuestStatus::Done,
        Some(_) => QuestStatus::Active,
    })
}

/// Quest block of a quest page (above the markdown): status, docs link, objectives,
/// the children found through their `parent`, and the chronicle.
#[component]
pub fn QuestPanel(handle: String, quest: QuestMeta) -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();
    let projects = Resource::new(|| (), |_| api::projects_nav());
    let QuestMeta {
        kind: quest_kind,
        status,
        docs,
        objectives,
        timeline,
        ..
    } = quest;
    let status = status.unwrap_or(QuestStatus::Active);
    let upcoming = quest_kind == Some(QuestKind::Main) && status == QuestStatus::Planned;
    let done = objectives.iter().filter(|o| o.done).count();
    let total = objectives.len();
    let h2 = "font-mono text-xl font-bold";
    let link = "underline decoration-muted-foreground underline-offset-4 hover:decoration-primary hover:text-primary";

    view! {
        <section class="mt-8 flex flex-col gap-10">
            <div class="flex flex-wrap items-center gap-4">
                <Stamp status=status upcoming=upcoming />
                {docs.map(|url| view! {
                    <a href=url class="inline-flex items-center gap-2 min-h-11 px-4 rounded border border-primary text-primary font-mono text-sm font-semibold hover:bg-primary/10">
                        {move || t.get().projects_official_doc}
                        <svg width="12" height="12" viewBox="0 0 14 14" aria-hidden="true"><path d="M5 2h7v7M12 2L3 11" fill="none" stroke="currentColor" stroke-width="2"></path></svg>
                        <span class="sr-only">{move || t.get().projects_external}</span>
                    </a>
                })}
            </div>

            {(total > 0).then(|| view! {
                <div class="flex flex-col gap-3">
                    <div class="flex flex-wrap items-baseline justify-between gap-2">
                        <h2 class=h2>{move || t.get().quest_objectives}</h2>
                        <p class="font-mono text-sm text-muted-foreground">
                            <span aria-hidden="true">{format!("{done} / {total}")}</span>
                            <span class="sr-only">{move || format!("{done} {} {} {total}", t.get().quest_objectives_done, t.get().projects_of_word)}</span>
                        </p>
                    </div>
                    <Card class="px-6 py-1">
                        <ul>
                            {objectives.into_iter().map(|o| view! {
                                <li class="flex items-start gap-3.5 py-3.5 border-b border-primary/15 last:border-b-0 leading-relaxed">
                                    <svg class="shrink-0 mt-1" width="18" height="18" viewBox="0 0 20 20" aria-hidden="true">
                                        {if o.done {
                                            view! {
                                                <rect x="1" y="1" width="18" height="18" fill="none" stroke="var(--accent)" stroke-width="2"></rect>
                                                <path d="M5 10.5l3 3L15 6" fill="none" stroke="var(--accent)" stroke-width="2"></path>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <rect x="1" y="1" width="18" height="18" fill="none" stroke="var(--primary)" stroke-width="2"></rect>
                                            }.into_any()
                                        }}
                                    </svg>
                                    <span>
                                        <span class="sr-only">{move || if o.done { t.get().status_done } else { t.get().status_todo }} " : "</span>
                                        {o.label}
                                    </span>
                                </li>
                            }).collect_view()}
                        </ul>
                    </Card>
                </div>
            })}

            <Suspense>
                {move || projects.get().flatten().map(|all| {
                    let children: Vec<ProjectSummary> = all
                        .iter()
                        .filter(|p| parent(p) == Some(handle.as_str()))
                        .cloned()
                        .collect();
                    let rows: Vec<Branch> = children.iter().filter(|c| kind(c).is_some()).map(|c| branch(c, &all)).collect();
                    let articles: Vec<ProjectSummary> = children.into_iter().filter(|c| kind(c).is_none()).collect();
                    view! {
                        {(!rows.is_empty()).then(|| view! {
                            <div class="flex flex-col gap-3">
                                <h2 class=h2>{move || format!("{} · {}", t.get().projects_chantiers, t.get().projects_tools)}</h2>
                                <Card>
                                    <ul>
                                        {rows.into_iter().map(|b| {
                                            let (href, _) = quest_target(&b.node);
                                            view! {
                                                <li class="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 py-4 border-b border-primary/15 last:border-b-0">
                                                    <h3 class="font-mono text-lg font-bold basis-40 shrink-0"><a href=loc(&href) class="hover:text-primary">{b.node.title.clone()}</a></h3>
                                                    <ul class="flex-[1_1_18rem] flex flex-col">
                                                        {b.articles.into_iter().map(|a| view! {
                                                            <li><ArticleItem article=a class=format!("flex items-center min-h-11 {link}") /></li>
                                                        }).collect_view()}
                                                    </ul>
                                                    <Stamp status=b.status />
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                </Card>
                            </div>
                        })}
                        {(!articles.is_empty()).then(|| view! {
                            <div class="flex flex-col gap-3">
                                <h2 class=h2>{move || t.get().projects_articles}</h2>
                                <ul class="flex flex-col">
                                    {articles.into_iter().map(|a| view! {
                                        <li><ArticleItem article=a class=format!("flex items-center min-h-11 {link}") /></li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        })}
                    }
                })}
            </Suspense>

            {(!timeline.is_empty()).then(|| view! {
                <div class="flex flex-col gap-4">
                    <h2 class=h2>{move || t.get().quest_timeline}</h2>
                    <ol class="relative before:absolute before:left-[7px] before:top-2 before:bottom-2 before:w-[2px] before:bg-accent/50">
                        {timeline.into_iter().map(|step| {
                            let heading = if step.date.is_empty() { step.label.clone() } else { format!("{} · {}", step.date, step.label) };
                            view! {
                                <li class="relative pl-10 pb-7 last:pb-0">
                                    <span aria-hidden="true" class=if step.current {
                                        "absolute left-0 top-1 size-3 rounded-full border-2 border-primary bg-primary shadow-[0_0_0_4px_color-mix(in_oklch,var(--primary)_25%,transparent)]"
                                    } else {
                                        "absolute left-0 top-1 size-3 rounded-full border-2 border-accent bg-background"
                                    }></span>
                                    <h3 class=if step.current { "font-mono text-base font-normal text-primary" } else { "font-mono text-base font-normal text-accent" }>
                                        {heading}
                                        {step.current.then(|| view! { <span class="sr-only">" " {move || t.get().quest_current_marker}</span> })}
                                    </h3>
                                    <p class="mt-1 text-muted-foreground leading-relaxed">{step.text}</p>
                                </li>
                            }
                        }).collect_view()}
                    </ol>
                </div>
            })}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::QuestMeta;

    fn p(handle: &str, kind: Option<QuestKind>, parent: Option<&str>) -> ProjectSummary {
        ProjectSummary {
            handle: handle.to_string(),
            title: handle.to_string(),
            quest: Some(QuestMeta {
                kind,
                parent: parent.map(str::to_string),
                ..QuestMeta::default()
            }),
            ..ProjectSummary::default()
        }
    }

    #[test]
    fn builds_tree_and_derives_statuses() {
        let all = vec![
            p("weebo", Some(QuestKind::Main), None),
            p("git", Some(QuestKind::Side), Some("weebo")),
            p("forgejo", None, Some("git")),
            p("secu", Some(QuestKind::Side), Some("weebo")),
            p("batlehub", Some(QuestKind::Product), Some("weebo")),
            p("monofolio", Some(QuestKind::Side), None),
            p("orphan", None, Some("missing")),
            ProjectSummary {
                handle: "legacy".into(),
                ..ProjectSummary::default()
            },
        ];
        let j = build_journal(&all);
        assert_eq!(j.mains.len(), 1);
        let main = &j.mains[0];
        assert_eq!(main.status, QuestStatus::Active);
        assert_eq!(main.chantiers.len(), 2);
        assert_eq!(main.chantiers[0].status, QuestStatus::Done);
        assert_eq!(main.chantiers[0].articles[0].handle, "forgejo");
        assert_eq!(main.chantiers[1].status, QuestStatus::Planned);
        assert_eq!(main.tools[0].node.handle, "batlehub");
        let sides: Vec<_> = j.sides.iter().map(|s| s.handle.as_str()).collect();
        assert_eq!(sides, vec!["monofolio", "orphan", "legacy"]);
    }

    #[test]
    fn planned_articles_make_a_chantier_in_progress() {
        let mut todo = p("todo", None, Some("git"));
        if let Some(q) = todo.quest.as_mut() {
            q.status = Some(QuestStatus::Planned);
        }
        let all = vec![
            p("git", Some(QuestKind::Side), None),
            p("done", None, Some("git")),
            todo.clone(),
        ];
        assert_eq!(branch(&all[0], &all).status, QuestStatus::Active);
        let only_todo = vec![p("git", Some(QuestKind::Side), None), todo];
        assert_eq!(
            branch(&only_todo[0], &only_todo).status,
            QuestStatus::Planned
        );
    }

    #[test]
    fn planned_main_is_upcoming_and_redirect_wins() {
        let mut homelab = p("homelab", Some(QuestKind::Main), None);
        if let Some(q) = homelab.quest.as_mut() {
            q.status = Some(QuestStatus::Planned);
            q.redirect = Some("https://example.org/doc".into());
        }
        let j = build_journal(std::slice::from_ref(&homelab));
        assert!(j.mains.is_empty());
        assert_eq!(j.upcoming.len(), 1);
        assert_eq!(
            quest_target(&homelab),
            ("https://example.org/doc".into(), true)
        );
        assert_eq!(quest_target(&p("a/b", None, None)), ("/a/b".into(), false));
    }
}
