use sqlx::PgPool;
use tracing::info;

pub async fn init_db(pool: &PgPool) -> Result<(), sqlx::Error> {
    info!("Initializing database...");

    // Create extension
    sqlx::query!("CREATE EXTENSION IF NOT EXISTS \"uuid-ossp\"")
        .execute(pool)
        .await?;

    // Create wallets table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS wallets (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id VARCHAR(20) NOT NULL,
            account_id INTEGER NOT NULL,
            currency VARCHAR(10) NOT NULL,
            balance NUMERIC(39,0) DEFAULT 0 NOT NULL,
            frozen_balance NUMERIC(39,0) DEFAULT 0 NOT NULL,
            wallet_type VARCHAR(20) DEFAULT 'USER' NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(user_id, currency)
        )"#
    )
    .execute(pool)
    .await?;

    // Create blockchain_wallets table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS blockchain_wallets (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            omnibus_wallet_id UUID REFERENCES wallets(id),
            blockchain VARCHAR(20) NOT NULL,
            public_key VARCHAR(255) NOT NULL,
            private_key_encrypted VARCHAR(512),
            key_index INTEGER NOT NULL,
            is_active BOOLEAN DEFAULT true,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(blockchain, public_key)
        )"#
    )
    .execute(pool)
    .await?;

    // Create transactions table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS transactions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            from_wallet_id UUID REFERENCES wallets(id),
            to_wallet_id UUID REFERENCES wallets(id),
            amount DECIMAL(20,8) NOT NULL,
            currency VARCHAR(10) NOT NULL,
            transaction_type VARCHAR(20) NOT NULL,
            status VARCHAR(20) DEFAULT 'PENDING',
            reference_id VARCHAR(255),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
        )"#
    )
    .execute(pool)
    .await?;

    // Create transaction_status_history table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS transaction_status_history (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            transaction_id UUID REFERENCES transactions(id),
            status VARCHAR(20) NOT NULL,
            notes TEXT,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
        )"#
    )
    .execute(pool)
    .await?;

    // Create blockchain_transactions table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS blockchain_transactions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            transaction_id UUID REFERENCES transactions(id),
            blockchain VARCHAR(20) NOT NULL,
            from_address VARCHAR(255) NOT NULL,
            to_address VARCHAR(255) NOT NULL,
            amount DECIMAL(20,8) NOT NULL,
            fee DECIMAL(20,8),
            tx_hash VARCHAR(255),
            block_number BIGINT,
            status VARCHAR(20) DEFAULT 'PENDING',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
        )"#
    )
    .execute(pool)
    .await?;

    // Create balance_snapshots table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS balance_snapshots (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            wallet_id UUID REFERENCES wallets(id),
            balance DECIMAL(20,8) NOT NULL,
            snapshot_time TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
            reconciled BOOLEAN DEFAULT false
        )"#
    )
    .execute(pool)
    .await?;

    // Create audit_logs table
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS audit_logs (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID REFERENCES users(id),
            action VARCHAR(50) NOT NULL,
            entity_type VARCHAR(50) NOT NULL,
            entity_id UUID NOT NULL,
            old_value JSONB,
            new_value JSONB,
            ip_address VARCHAR(45),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
        )"#
    )
    .execute(pool)
    .await?;

    // Create indexes
    sqlx::query!(
        "CREATE INDEX IF NOT EXISTS idx_transactions_from_wallet ON transactions(from_wallet_id)"
    )
    .execute(pool)
    .await?;
    sqlx::query!(
        "CREATE INDEX IF NOT EXISTS idx_transactions_to_wallet ON transactions(to_wallet_id)"
    )
    .execute(pool)
    .await?;
    sqlx::query!(
        "CREATE INDEX IF NOT EXISTS idx_blockchain_tx_hash ON blockchain_transactions(tx_hash)"
    )
    .execute(pool)
    .await?;
    sqlx::query!(
        "CREATE INDEX IF NOT EXISTS idx_wallet_user_currency ON wallets(user_id, currency)"
    )
    .execute(pool)
    .await?;
    sqlx::query!("CREATE INDEX IF NOT EXISTS idx_audit_logs_user ON audit_logs(user_id)")
        .execute(pool)
        .await?;
    sqlx::query!(
        "CREATE INDEX IF NOT EXISTS idx_audit_logs_entity ON audit_logs(entity_type, entity_id)"
    )
    .execute(pool)
    .await?;

    info!("Database initialization completed");
    Ok(())
}
