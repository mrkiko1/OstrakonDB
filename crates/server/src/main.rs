//! `ostrakon public | staff | worker | migrate | staff-add <email> <reviewer|admin> | totp-reset <email> | openapi <public|staff>`

mod config;
mod roles;

use std::process::ExitCode;

use ostrakon_domain::{Email, StaffRole};

const USAGE: &str = "usage: ostrakon public | staff | worker | migrate | staff-add <email> <reviewer|admin> | totp-reset <email> | openapi <public|staff>";

#[tokio::main]
async fn main() -> ExitCode {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if config::optional("OSTRAKON_LOG_FORMAT").as_deref() == Some("json") {
        builder.json().init();
    } else {
        builder.init();
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["public"] => roles::public().await,
        ["staff"] => roles::staff().await,
        ["worker"] => roles::worker().await,
        ["migrate"] => migrate().await,
        ["staff-add", email, role] => staff_add(email, role).await,
        ["totp-reset", email] => totp_reset(email).await,
        ["openapi", "public"] => print(&ostrakon_public::openapi()),
        ["openapi", "staff"] => print(&ostrakon_staff::openapi()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "stopped");
            ExitCode::FAILURE
        }
    }
}

type Error = Box<dyn std::error::Error + Send + Sync>;

async fn migrate() -> Result<(), Error> {
    roles::store().await?.migrate().await?;
    tracing::info!("migrations applied");
    Ok(())
}

/// Makes an existing account staff. The first admin is made this way; later ones too, by whoever
/// runs the server.
async fn staff_add(email: &str, role: &str) -> Result<(), Error> {
    let email = Email::parse(email)?;
    let role: StaffRole = role.parse()?;
    if !roles::store().await?.set_staff(&email, role, None).await? {
        return Err("no account has that address: sign up on the site first".into());
    }
    tracing::info!(%role, "staff added");
    Ok(())
}

/// For a staff member who lost their authenticator: their next sign in sets up a new one.
async fn totp_reset(email: &str) -> Result<(), Error> {
    if !roles::store().await?.reset_totp(&Email::parse(email)?).await? {
        return Err("no account has that address".into());
    }
    tracing::info!("authenticator removed; the next sign in sets up a new one");
    Ok(())
}

fn print(doc: &utoipa::openapi::OpenApi) -> Result<(), Error> {
    println!("{}", serde_json::to_string_pretty(doc)?);
    Ok(())
}
