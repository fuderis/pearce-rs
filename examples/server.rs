#![cfg(feature = "server")]
use pearce::{Headers, Json, Query, Response, Server};
use serde::{Deserialize, Serialize};
use tokio::time;

use std::result::Result as StdResult;
pub type DynError = Box<dyn std::error::Error + Send + Sync + 'static>;
pub type Result<T> = StdResult<T, DynError>;

// The query data
#[derive(Debug, Deserialize)]
struct QueryData {
    #[serde(default)]
    name: Option<String>,
}

impl QueryData {
    fn get_name(&self) -> &str {
        self.name.as_deref().unwrap_or("World")
    }
}

// The response data
#[derive(Debug, Serialize)]
struct ResponseData {
    message: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    Server::new()
        .get("/", home_page)
        .get("/hello", hello_page)
        .post("/test", handle_test)
        .post("/wait", handle_waiter)
        .post("/auth", handle_auth)
        .run(8080)
        .await
}

// --- SIMPLE HANDLERS ---

// API: home page
async fn home_page() -> Response {
    Response::ok().text("Hello, World!")
}

// API: prints "hello world"
async fn hello_page(payload: Query<QueryData>) -> Response {
    Response::ok().text(format!("Hello, {}!", payload.get_name()))
}

// API: prints "hello world" (JSON)
async fn handle_test(payload: Json<QueryData>) -> Response {
    Response::ok().json(&ResponseData {
        message: format!("Hello, {}!", payload.get_name()),
    })
}

// --- EVENT-STREAM ---

// API: returns event-stream
async fn handle_waiter() -> Response {
    Response::ok().stream(async move |tx| {
        for i in (1..=5).rev() {
            time::sleep(time::Duration::from_secs(1)).await;

            let msg = format!("Please, wait {i} seconds...");
            println!("{msg}");

            tx.send(format!("\"{msg}\"")).ok();
        }

        let msg = "\"Finished!\"";
        println!("{msg}");
        tx.send(msg).ok();
    })
}

// --- HEADERS & VALIDATION ---

// The query data
#[derive(Debug, Deserialize)]
struct LoginData {
    email: Option<String>,
    login: Option<String>,
    password: String,
}

impl LoginData {
    fn validate(&self) -> StdResult<(), String> {
        if self.email.is_none() && self.login.is_none() {
            return Err("Provide either email or login".to_string());
        }

        if let Some(email) = &self.email {
            let trimmed = email.trim();
            let valid_email = !trimmed.is_empty()
                && trimmed.split_once('@').is_some_and(|(local, domain)| {
                    !local.is_empty() && domain.contains('.') && !domain.ends_with('.')
                });
            if !valid_email {
                return Err("Invalid E-Mail address".to_string());
            }
        }

        if self.password.chars().count() < 8 {
            return Err("Password too short".to_string());
        }

        Ok(())
    }
}

// API: authorizes the user
async fn handle_auth(headers: Headers, payload: Json<LoginData>) -> Response {
    // check user-agent header
    let user_agent = headers.get("user-agent").unwrap_or("");
    if user_agent.trim().is_empty() || user_agent.contains("Bot") || user_agent.contains("python") {
        return Response::new(403).text("Access denied: automated requests are not allowed.");
    }

    // validate login data
    if let Err(e) = payload.validate() {
        return Response::new(422).json(&format!("Validation failed: {}", e));
    }
    let identity = payload.email.as_ref().or(payload.login.as_ref()).unwrap();

    Response::ok().text(format!("Welcome, {}! Auth successful.", identity))
}
