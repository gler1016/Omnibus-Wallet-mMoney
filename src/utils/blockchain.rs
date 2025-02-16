use bip32::XPrv;
use bip39::Mnemonic;
use solana_derivation_path::DerivationPath;
use solana_sdk::{
    signature::{Keypair, Signer},
    signer::SeedDerivable,
};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum KeygenError {
    #[error("Failed to generate mnemonic: {0}")]
    MnemonicGeneration(#[from] bip39::Error),

    #[error("Invalid derivation path: {0}")]
    DerivationPath(#[from] solana_derivation_path::DerivationPathError),
    #[error("Failed to generate keypair: {0}")]
    KeypairGeneration(String),
}

/// Generates a BIP-44 hardened keypair for Solana.
pub fn generate_keypair(account: i32, index: u32) -> Result<String, KeygenError> {
    // Convert mnemonic to seed
    // let mnemonic =
    //     Mnemonic::generate_in(Language::English, 12).map_err(KeygenError::MnemonicGeneration)?;
    let mnemonic =
        Mnemonic::parse("join stock rally gentle emerge box omit repair know zero twice roof")
            .map_err(KeygenError::MnemonicGeneration)?;

    //passphrase the seed with an env password
    let seed = mnemonic.to_seed("");

    // Solana BIP-44 path: m/44'/501'/account_index'/0'
    let derivation_path =
        DerivationPath::from_absolute_path_str(&format!("m/44'/501'/{}'/0'/{}'", account, index))
            .map_err(KeygenError::DerivationPath)?;

    println!("{}", derivation_path.get_query());

    let keypair = Keypair::from_seed_and_derivation_path(&seed, Some(derivation_path))
        .map_err(|e| KeygenError::KeypairGeneration(format!("Invalid keypair: {}", e)))?;

    // Derive the hardened private key
    // let derived_xprv = XPrv::derive_from_path(&seed, &derivation_path)?;

    // Get the raw private key (first 32 bytes)
    // let secret_bytes = derived_xprv..private_key().to_bytes();

    // if secret_bytes.len() != 32 {
    //     return Err(KeygenError::KeypairGeneration(
    //         "Invalid secret key length".into(),
    //     ));
    // }
    // // Generate the Ed25519 keypair
    // let keypair = Keypair::from_seed(&secret_bytes)
    //     .map_err(|e| KeygenError::KeypairGeneration(format!("Invalid keypair: {}", e)))?;

    // Return the base58-encoded Solana private key and public key
    Ok(
        // bs58::encode(keypair.secret().to_bytes()).into_string(), // Private Key)
        bs58::encode(keypair.pubkey().to_bytes()).into_string(), // Public Key
    )
}
