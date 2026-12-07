use std::{path::PathBuf, process::ExitCode};

use skilj::local::{LocalConfig, LocalPostgres};
use skilj_shop::{
    demo::{inspector_command, Demo},
    Error,
};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Error> {
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|error| format!("could not bind HTTP listener at 127.0.0.1:{port}: {error}"))?;
    let address = listener.local_addr()?;

    let local = if std::env::var_os("DATABASE_URL").is_none() {
        let mut config = LocalConfig::from_env()?;
        if std::env::var_os("SKILJ_LOCAL_DATA_DIR").is_none() {
            config.data_dir = PathBuf::from(".demo/postgres");
        }
        println!("Starting embedded PostgreSQL. The first run downloads the database binaries.");
        Some(LocalPostgres::start(config).await.inspect_err(|_| {
            eprintln!(
                "See the embedded PostgreSQL troubleshooting and DATABASE_URL fallback in README.md."
            );
        })?)
    } else {
        None
    };
    let database_url = match &local {
        Some(postgres) => postgres.database_url().to_string(),
        None => std::env::var("DATABASE_URL")?,
    };
    let demo = Demo::start(&database_url, &PathBuf::from(".demo/keys.json")).await?;
    println!("Storefront is ready at http://{address}/");
    println!("GraphQL is ready at http://{address}/graphql");
    println!("Copy these exports into another terminal, then run the seller query in the README walkthrough.");
    println!("export GRAPHQL_URL='http://{address}/graphql'");
    println!("export SELLER_TOKEN='{}'", demo.seller.token);
    println!("export OTHER_SELLER_TOKEN='{}'", demo.other_seller.token);
    println!("export FINANCE_TOKEN='{}'", demo.finance.token);
    println!("export OPERATOR_TOKEN='{}'", demo.operator.token);
    println!("Demo tokens expire after 8 hours. Copy the new tokens after each restart.");
    match &local {
        Some(postgres) => {
            let password_file = skilj::local::password_file(postgres.data_dir());
            let password_file = std::fs::canonicalize(&password_file).unwrap_or(password_file);
            println!("Browse the database with skilj-inspector while the demo runs. The port changes on each restart unless SKILJ_LOCAL_PORT is set.");
            println!("The command reads the superuser password from its file. Keep the URL out of exports and tracked files.");
            println!(
                "{}",
                inspector_command(postgres.display_url(), &password_file)
            );
        }
        None => println!("For skilj-inspector, pass the DATABASE_URL that started the demo."),
    }
    let result = axum::serve(listener, demo.router.clone())
        .with_graceful_shutdown(shutdown_signal())
        .await;
    demo.shutdown().await;
    if let Some(postgres) = local {
        postgres.shutdown().await?;
    }
    result?;
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("could not install SIGTERM handler");
        tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}
