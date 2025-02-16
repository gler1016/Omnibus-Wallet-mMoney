mod config;
mod db;
mod error;
mod handlers;
mod models;
mod schema;
mod services;
mod utils;
use axum::{
    routing::{get, post, put},
    Router,
};
use deadpool_lapin::{Manager, Pool as RMQPool};
use handlers::{
    create_transaction, create_user_wallet, create_wallet, delete_blockchain_wallet, delete_wallet,
    get_balance, get_blockchain_balance, get_blockchain_wallet, get_user_blockchain_wallet,
    get_user_wallets, get_wallet, get_wallet_transactions, list_blockchain_wallets, list_wallets,
    update_user_balance, AppState,
};

use config::Config;
use db::{create_pool, init_db};
use dotenvy::dotenv;
use services::{BlockchainService, QueueService, TransactionService, UserService, WalletService};
use solana_client::rpc_client::RpcClient;
use std::sync::Arc;
use tokio;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let config = Config::init();
    info!("Loaded configuration");

    let db_pool = create_pool(&config.database_url).await?;

    // Initialize Solana RPC client (default to devnet)
    let rpc_client = Arc::new(RpcClient::new(&config.blockchain_config.solana_rpc_url));

    init_db(&db_pool).await?;

    let manager = Manager::new(&config.rmq_url, lapin::ConnectionProperties::default());
    let rmq_pool = deadpool_lapin::Pool::builder(manager)
        .max_size(10)
        .build()
        .unwrap();

    let wallet_service = Arc::new(WalletService::new(db_pool.clone()));
    let blockchain_service = Arc::new(BlockchainService::new(
        &config.blockchain_config.solana_rpc_url,
    ));
    let transaction_service = Arc::new(TransactionService::new(db_pool.clone()));
    let user_service = Arc::new(UserService::new(db_pool.clone()));
    let queue_service = Arc::new(QueueService::new(
        db_pool.clone(),
        rmq_pool,
        "usdc_queue",
        20,
        5,
    ));

    queue_service.start_processing().await?;

    let app_state = AppState {
        pool: Arc::new(db_pool),
        config: Arc::new(config.clone()),
        rpc_client,
        wallet_service,
        blockchain_service,
        transaction_service,
        user_service,
    };

    let app = Router::new()
        //WALLET ROUTES
        .route("/wallets", get(list_wallets).post(create_wallet))
        .route(
            "/wallets/{wallet_id}",
            get(get_wallet).delete(delete_wallet),
        )
        .route("/blockchain_wallets", get(list_blockchain_wallets))
        .route(
            "/blockchain_wallets/{id}",
            get(get_blockchain_wallet).delete(delete_blockchain_wallet),
        )
        .route(
            "/blockchain_wallets/{currency}/{address}/balances",
            get(get_blockchain_balance),
        )
        //USER ROUTES
        .route("/users/{user_id}/balances", get(get_balance))
        .route(
            "/users/{user_id}/wallets",
            get(get_user_wallets)
                .put(update_user_balance)
                .post(create_user_wallet),
        )
        .route(
            "/users/{user_id}/blockchain_wallets/{currency}",
            get(get_user_blockchain_wallet),
        )
        .route("/transactions", post(create_transaction))
        .route(
            "/transactions/wallets/{wallet_id}",
            get(get_wallet_transactions),
        )
        .with_state(app_state);

    let port = &config.port;
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("Server is running on http://{}", addr);
    axum::serve(listener, app.into_make_service()).await?;

    Ok(())
}
