use icons::common::icon_registry_getter::get_icon_elements;
use icons::common::IconType;
use icons::leptos::SvgIcon;
use leptos::prelude::*;

/// Decorative icon from the `icons` registry. Its own `LeptosIcon` adds a
/// `<title>Rust/UI Icons - …</title>` that screen readers announce; here the label
/// comes from the surrounding text or the parent's `aria-label`.
#[component]
pub fn UiIcon(icon: IconType, #[prop(into, optional)] class: String) -> impl IntoView {
    let elements = get_icon_elements(icon).unwrap_or(&[]);
    view! {
        <SvgIcon class=class attr:aria-hidden="true">
            {elements.iter().map(|element| element.to_leptos_view()).collect::<Vec<_>>()}
        </SvgIcon>
    }
}
