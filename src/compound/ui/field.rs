use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::compound::ui::label::Label;
use crate::compound::ui::separator::Separator;

#[component]
pub fn FieldSet(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let merged_class = tw_merge!("flex flex-col gap-6 w-full", &class);
    view! {
        <fieldset class=merged_class>
            {children()}
        </fieldset>
    }
}

#[component]
pub fn FieldGroup(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let merged_class = tw_merge!("flex flex-col gap-7 w-full", &class);
    view! {
        <div class=merged_class>
            {children()}
        </div>
    }
}

#[component]
pub fn Field(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let merged_class = tw_merge!("flex flex-col gap-3 w-full", &class);
    view! {
        <div class=merged_class>
            {children()}
        </div>
    }
}

#[component]
pub fn FieldLabel(
    #[prop(into, optional)] class: String,
    #[prop(into, optional)] html_for: String,
    children: Children,
) -> impl IntoView {
    let merged_class = tw_merge!("text-sm font-medium text-gray-700", &class);

    view! {
        <Label class=merged_class html_for=html_for>
            {children()}
        </Label>
    }
}

#[component]
pub fn FieldDescription(
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    let merged_class = tw_merge!("text-sm text-gray-500", &class);
    view! {
        <p class=merged_class>
            {children()}
        </p>
    }
}
