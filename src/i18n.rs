use leptos::prelude::*;
use leptos_fluent::leptos_fluent;

#[component]
pub fn I18nProvider(children: Children) -> impl IntoView {
    // See all options in the reference at
    // https://mondeja.github.io/leptos-fluent/latest/leptos_fluent.html
    leptos_fluent! {
            children: children(),
            // Path to the locales directory, relative to Cargo.toml.
            locales: "./locales",
            // Initial language when the user don't load any with
            // the provided configuration.
            default_language: "eo",
    }
}
