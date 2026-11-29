use leptos::prelude::*;
use tw_merge::IntoTailwindClass;

use crate::components::ui::{
    ButtonClass, ButtonSize, ButtonVariant, Card, PageTitle, SectionInner,
};
use crate::i18n::use_translations;

/// Custom 418 page (I'm a teapot).
#[component]
pub fn TeapotPage() -> impl IntoView {
    let loc = crate::i18n::use_localize();
    let t = use_translations();

    let title = move || t.get().teapot_title;

    let description = move || t.get().teapot_description;

    let home_label = move || t.get().back_home_label;

    let not_found_label = move || t.get().teapot_not_found_label;

    let outline_btn_class = ButtonClass {
        variant: ButtonVariant::Outline,
        size: ButtonSize::Default,
    }
    .to_class();

    let ghost_btn_class = ButtonClass {
        variant: ButtonVariant::Ghost,
        size: ButtonSize::Default,
    }
    .to_class();

    view! {
        <section class="min-h-[calc(100svh-3.5rem)] cyber-grid-bg">
            <SectionInner>
                <div class="max-w-2xl mx-auto pt-12">
                    <PageTitle>{title}</PageTitle>
                    <Card class="p-6 sm:p-8">
                        <p class="text-6xl leading-none mb-4" aria-hidden="true">
                            "(  )"
                        </p>
                        <p class="text-muted-foreground mb-6">{description}</p>
                        <div class="flex flex-wrap items-center gap-3">
                            <a href=loc("/") class=outline_btn_class>
                                {home_label}
                            </a>
                            <a href=loc("/404") class=ghost_btn_class>
                                {not_found_label}
                            </a>
                        </div>
                    </Card>
                </div>
            </SectionInner>
        </section>
    }
}
