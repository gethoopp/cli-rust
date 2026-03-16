pub mod compound;
pub mod models;
pub mod quraan;

use leptos::prelude::*;

use crate::compound::demos::demo_field_input::DemoFieldInput;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
                <title>Quraan CLI - Demo</title>
                <script src="https://cdn.tailwindcss.com"></script>
            </head>
            <body>
                <div class="min-h-screen bg-gray-100 flex items-center justify-center p-4">
                    <DemoFieldInput />
                </div>
            </body>
        </html>
    }
}
