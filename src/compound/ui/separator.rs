use leptos::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Default)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[component]
pub fn Separator(
    #[prop(default = SeparatorOrientation::Horizontal)] orientation: SeparatorOrientation,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let orientation_class = match orientation {
        SeparatorOrientation::Horizontal => "h-[1px] w-full",
        SeparatorOrientation::Vertical => "h-full w-[1px]",
    };

    let merged_class = tw_merge!("shrink-0 bg-gray-300", orientation_class, &class);

    view! { <div class=merged_class role="separator" /> }
}
