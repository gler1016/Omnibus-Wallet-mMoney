# Crypto Wallet Management Service

A backend service for cryptocurrency wallet management with Solana blockchain integration.

## Overview

This service provides a comprehensive API for managing cryptocurrency wallets, handling transactions, and interacting with the Solana blockchain. Built with Rust and Axum, it offers high performance, type safety, and scalability for blockchain applications.

## Features

- **Wallet Management**: Create, retrieve, update, and delete both virtual and blockchain wallets
- **User Management**: Associate wallets with users and manage user balances
- **Transaction Processing**: Create and track financial transactions between wallets
- **Blockchain Integration**: Interact with Solana blockchain for balance checking and wallet creation
- **Balance Reconciliation**: Track and reconcile on-chain and off-chain balances
- **Secure Key Management**: Integration with an external KMS for key derivation and management

## Technology Stack

- **Language**: Rust
- **Web Framework**: Axum
- **Database**: PostgreSQL with SQLx
- **Blockchain**: Solana SDK
- **Configuration**: dotenv for environment variables
- **Logging**: tracing and tracing-subscriber
- **Error Handling**: thiserror

## API Endpoints

### Wallet Operations
- `GET /wallets` - List all wallets
- `POST /wallets` - Create a new wallet
- `GET /wallets/{wallet_id}` - Get a specific wallet
- `DELETE /wallets/{wallet_id}` - Delete a wallet

### Blockchain Wallet Operations
- `GET /blockchain_wallets` - List all blockchain wallets
- `GET /blockchain_wallets/{id}` - Get a specific blockchain wallet
- `DELETE /blockchain_wallets/{id}` - Delete a blockchain wallet
- `GET /blockchain_wallets/{currency}/{address}/balances` - Get on-chain balance

### User Operations
- `GET /users/{user_id}/balances` - Get user's balance across all wallets
- `GET /users/{user_id}/wallets` - Get user's wallets
- `PUT /users/{user_id}/wallets` - Update user's balance
- `POST /users/{user_id}/wallets` - Create a wallet for a user
- `GET /users/{user_id}/blockchain_wallets/{currency}` - Get user's blockchain wallet for a specific currency

### Transaction Operations
- `POST /transactions` - Create a new transaction
- `GET /transactions/wallets/{wallet_id}` - Get transactions for a specific wallet

## Setup and Installation

### Prerequisites

- Rust (latest stable)
- PostgreSQL
- Solana CLI tools (for development and testing)
- Docker (optional, for containerization)

### Environment Variables

Create a `.env` file with the following variables:

```
DATABASE_URL=postgres://user:password@localhost:5432/wallet_db
PORT=3000
SOLANA_RPC_URL=https://api.devnet.solana.com
KMS_URL=http://your-key-management-service
```

### Database Setup

1. Create the database:
```bash
createdb wallet_db
```

2. The application will automatically initialize the database schema when it starts.

### Running the Service

```bash
# Build the project
cargo build --release

# Run the service
cargo run --release
```

## Development

### Running Tests

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test
```

### Adding New Features

1. Add model definitions in `models/`
2. Implement service logic in `services/`
3. Create handlers in `handlers/`
4. Add routes in `main.rs`

## Security Considerations

- The service uses an external KMS service for key generation
- Private keys are encrypted before storage
- User balances are reconciled against blockchain state
- All transactions are tracked with status history

## License

This project is licensed under the [MIT License](LICENSE).

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
