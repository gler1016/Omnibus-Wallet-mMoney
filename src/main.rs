// Import project modules
mod config;
mod db;
mod error;
mod handlers;
mod models;
mod schema;
mod services;
mod utils;

// Import external dependencies
use axum::{
    routing::{get, post, put},
    Router,
};
use config::Config;
use db::{create_pool, init_db};
use dotenvy::dotenv;
use handlers::AppState;
use services::{BlockchainService, TransactionService, UserService, WalletService};
use solana_client::rpc_client::RpcClient;
use std::sync::Arc;
use tokio;
use tokio::signal;
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Application entry point
/// Sets up logging, configuration, database connection, services, and API routes
/// Manages graceful shutdown on termination signals
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenv().ok();

    // Initialize structured logging with pretty formatting and ANSI colors
    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_ansi(true)
                .with_writer(std::io::stdout)
                .with_timer(fmt::time::uptime())
                .with_span_events(fmt::format::FmtSpan::CLOSE)
                .pretty(),
        )
        .with(EnvFilter::from_default_env())
        .init();

    info!("Starting application...");

    // Load application configuration from environment variables
    let config = Config::init();
    info!("Loaded configuration");

    // Connect to PostgreSQL database
    let db_pool = create_pool(&config.database_url).await?;
    info!("Connected to database");

    // Initialize Solana RPC client (default to devnet)
    let rpc_client = Arc::new(RpcClient::new(&config.blockchain_config.solana_rpc_url));
    info!(
        "Connected to Solana RPC at {}",
        config.blockchain_config.solana_rpc_url
    );

    // Initialize database schema if needed
    init_db(&db_pool).await?;
    info!("Database initialized");

    // Initialize services with thread-safe sharing using Arc
    let wallet_service = Arc::new(WalletService::new(db_pool.clone(), &config.kms_url));
    let blockchain_service = Arc::new(BlockchainService::new(
        &config.blockchain_config.solana_rpc_url,
    ));
    let transaction_service = Arc::new(TransactionService::new(db_pool.clone()));
    let user_service = Arc::new(UserService::new(db_pool.clone()));

    // Create application state to share across handlers
    let app_state = AppState {
        pool: Arc::new(db_pool),
        config: Arc::new(config.clone()),
        rpc_client,
        wallet_service,
        blockchain_service,
        transaction_service,
        user_service,
    };

    // Define API routes
    let app = Router::new()
        // WALLET ROUTES
        .route(
            "/wallets",
            get(handlers::list_wallets).post(handlers::create_wallet),
        )
        .route(
            "/wallets/{wallet_id}",
            get(handlers::get_wallet).delete(handlers::delete_wallet),
        )
        .route(
            "/blockchain_wallets",
            get(handlers::list_blockchain_wallets),
        )
        .route(
            "/blockchain_wallets/{id}",
            get(handlers::get_blockchain_wallet).delete(handlers::delete_blockchain_wallet),
        )
        .route(
            "/blockchain_wallets/{currency}/{address}/balances",
            get(handlers::get_blockchain_balance),
        )
        // USER ROUTES
        .route("/users/{user_id}/balances", get(handlers::get_balance))
        .route(
            "/users/{user_id}/wallets",
            get(handlers::get_user_wallets)
                .put(handlers::update_user_balance)
                .post(handlers::create_user_wallet),
        )
        .route(
            "/users/{user_id}/blockchain_wallets/{currency}",
            get(handlers::get_user_blockchain_wallet),
        )
        .route("/transactions", post(handlers::create_transaction))
        .route(
            "/transactions/wallets/{wallet_id}",
            get(handlers::get_wallet_transactions),
        )
        .with_state(app_state);

    // Configure HTTP server
    let port = &config.port;
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("Server is running on http://{}", addr);

    // Setup HTTP server with graceful shutdown
    let server = axum::serve(listener, app);

    // Run the server with graceful shutdown
    server.with_graceful_shutdown(shutdown_signal()).await?;

    info!("Server shutdown complete");
    Ok(())
}

/// Waits for OS signals to initiate graceful shutdown
/// Handles CTRL+C for all platforms and SIGTERM for Unix platforms
async fn shutdown_signal() {
    // Handle CTRL+C for all platforms
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
        info!("Received Ctrl+C, starting graceful shutdown");
    };

    #[cfg(unix)]
    {
        // Unix-specific signal handling
        use signal::unix::{signal, SignalKind};

        let mut sigterm =
            signal(SignalKind::terminate()).expect("Failed to install SIGTERM handler");

        tokio::select! {
            _ = ctrl_c => {},
            _ = sigterm.recv() => {
                info!("Received SIGTERM, starting graceful shutdown");
            },
        }
    }

    #[cfg(not(unix))]
    {
        // For non-Unix platforms, just wait for Ctrl+C
        ctrl_c.await;
    }
}
