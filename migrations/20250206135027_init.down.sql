-- Add down migration script here
-- Drop indexes first
DROP INDEX IF EXISTS idx_audit_logs_entity;
DROP INDEX IF EXISTS idx_audit_logs_user;
DROP INDEX IF EXISTS idx_wallet_user_currency;
DROP INDEX IF EXISTS idx_blockchain_tx_hash;
DROP INDEX IF EXISTS idx_transactions_to_wallet;
DROP INDEX IF EXISTS idx_transactions_from_wallet;
DROP INDEX IF EXISTS idx_blockchain_wallets_address;

-- Drop tables in reverse order of creation to handle dependencies
DROP TABLE IF EXISTS audit_logs;
DROP TABLE IF EXISTS balance_snapshots;
DROP TABLE IF EXISTS blockchain_transactions;
DROP TABLE IF EXISTS transaction_status_history;
DROP TABLE IF EXISTS transactions;
DROP TABLE IF EXISTS blockchain_wallets;
DROP TABLE IF EXISTS wallets;
DROP TABLE IF EXISTS users;

-- Drop extension
DROP EXTENSION IF EXISTS "uuid-ossp";