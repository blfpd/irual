use crate::i18n::I18nProvider;
use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_meta::{provide_meta_context, Body, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <I18nProvider>
            <!DOCTYPE html>
            <html lang="eo" data-theme="emerald">
                <head>
                    <meta charset="utf-8" />
                    <meta name="viewport" content="width=device-width, initial-scale=1" />
                    <AutoReload options=options.clone() />
                    <HydrationScripts options />
                    <MetaTags />
                </head>
                <body>
                    <App />
                </body>
            </html>
        </I18nProvider>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/static/irual.css" />

        // sets the document title
        <Title text="Iru Al" />

        // content for this welcome page
        <nav class="navbar px-4">
            <div class="navbar-start">
                <p id="logo" class="text-center text-4xl">
                    <a href="/">"IRU ➜ AL"</a>
                </p>
            </div>
            <div class="navbar-end">
                <a href="/ensaluti" class="btn btn-primary">
                    "Ensaluti"
                </a>
            </div>
        </nav>
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=path!("") view=HomePage />
                    <Route path=path!("/ensaluti") view=LoginPage />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <Body {..} class="homepage" />
        <h1></h1>
    }
}

#[component]
fn LoginPage() -> impl IntoView {
    view! {
        <Body {..} class="" />
        <h1>Ensaluti</h1>
    }
}
