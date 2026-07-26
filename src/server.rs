#[cfg(feature = "web")]
mod main_web {
    use axum::Router;
    use leptos::prelude::{view, LeptosOptions};
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use quraan_cli::App;

    pub async fn run() {
        let leptos_options = LeptosOptions::builder()
            .output_name("quraan-cli")
            .site_root("target/site")
            .site_pkg_dir("pkg")
            .build();

        let routes = generate_route_list(|| view! { <App /> });

        let app = Router::new()
            .leptos_routes(&leptos_options, routes, || view! { <App /> })
            .fallback(leptos_axum::file_and_error_handler(|_| "Not found".to_string()))
            .with_state(leptos_options);

        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
        println!("Server running at http://127.0.0.1:3000");

        axum::serve(listener, app).await.unwrap();
    }
}

#[tokio::main]
async fn main() {
    #[cfg(feature = "web")]
    main_web::run().await;

    #[cfg(not(feature = "web"))]
    eprintln!("Build dengan --features web untuk menjalankan server.");
}
