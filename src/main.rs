// mod components;
mod models;
mod quraan;
mod tui;

use clap::{Command, Parser, Subcommand};
use quraan::surah::QuranService;
use quraan_cli::models::surah_models::AyahResponse;

// use crate::components::demos::demo_field_input;

#[derive(Parser)]
#[command(name = "quraan")]
#[command(about = "Quran CLI reader")]

struct CliCommand {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Surah {
        number: u32
    },
    Ayah {
        surah: u32,
        ayah: u32
    },
    Search {
        keyword: String
    },

    Version {
        keyword: String
    },
    
    Tui,

    /// AI Agent chat interface
    Agent
}

#[tokio::main]
async fn main() {
    let cli: CliCommand = CliCommand::parse();
    let service = QuranService::new();

    match cli.command {
        Commands::Surah { number } => {
            match service.get_surah(number).await {
                Ok(response) => {
                    println!("=== {} ({}) ===", response.data.name, response.data.english_name);
                    println!("Total Ayah: {}\n", response.data.number_of_ayahs);
                    for ayah in &response.data.ayahs {
                        println!("{}. {}", ayah.text,ayah.number);
                    }
                }
                Err(e) => println!("Error: {}", e),
            }
        },
        Commands::Ayah { surah, ayah } => {
            match service.get_ayah(surah, ayah).await {
                Ok(response) => {
                    println!("=== {} : {} ===", response.data.surah.name, response.data.number_in_surah);
                    println!("{}", response.data.text);
                    println!("{}", response.data.surah.english_name);
                }
                Err(e) => println!("Error: {}", e),
            }
        },
        Commands:: Search { keyword } => {
            println!("Search functionality coming soon!");
        },

        Commands::Version { keyword } => {
            println!("Version keyword: {}", keyword);
        },
        Commands::Tui => {
            if let Err(e) = tui::run_tui().await {
                eprintln!("Error running TUI: {}", e);
            }
        },
        Commands::Agent => {
            if let Err(e) = tui::agent::run_agent_ui().await {
                eprintln!("Error running Agent UI: {}", e);
            }
        }
    }
}



// use axum::Router;
// use leptos::prelude::*;
// use leptos_axum::{LeptosRoutes, generate_route_list};
// use quraan_cli::App;

// #[tokio::main]
// async fn main() {
//     let leptos_options = LeptosOptions::builder()
//         .output_name("quraan-cli")
//         .site_root("target/site")
//         .site_pkg_dir("pkg")
//         .build();

//     let routes = generate_route_list(App);

//     let app = Router::new()
//         .leptos_routes(&leptos_options, routes, App)
//         .with_state(leptos_options);

//     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();

//     println!("Server running at http://127.0.0.1:3000");

//     axum::serve(listener, app).await.unwrap();
// }
