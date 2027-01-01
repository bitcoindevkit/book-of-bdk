use bdk_message_signer::{
    detect_bip322_psbt, verify_message, MessageProof, MessageSigner, SignatureFormat,
};
use bdk_wallet::bitcoin::secp256k1::Secp256k1;
use bdk_wallet::bitcoin::{Address, Network, NetworkKind, Psbt};
use bdk_wallet::descriptor::IntoWalletDescriptor;
use bdk_wallet::keys::KeyMap;
use bdk_wallet::{KeychainKind, Wallet};

const SINGLE_SIG: &str = "tr(tprv8ZgxMBicQKsPd3EupYiPRhaMooHKUHJxNsTfYuScep13go8QFfHdtkG9nRkFGb7busX4isf6X9dURGCoKgitaApQ6MupRhZMcELAxTBRJgS/86'/1'/0'/0/*)";
const ALICE: &str = "wsh(multi(2,tprv8ZgxMBicQKsPd3EupYiPRhaMooHKUHJxNsTfYuScep13go8QFfHdtkG9nRkFGb7busX4isf6X9dURGCoKgitaApQ6MupRhZMcELAxTBRJgS/0/*,tpubD6NzVbkrYhZ4XS88FM9UegpoPq8MHbNzz5Y8imrsHPVV5Uyhfqe3skHVAaziMyehys4CPCzsB8KQZuYEbmJJ3NQgnhSkfDuAqkW2PGyewpB/0/*))";
const BOB: &str = "wsh(multi(2,tpubD6NzVbkrYhZ4WWGhiCNyq7EUNpoFdcVrxB4SqRUv55oSXHPAt47E5Et1xYM8S5ZqtwPuPZ5j2s1pFALLGg9uK5emMbKqdi8r2B2SRx9oQSk/0/*,tprv8ZgxMBicQKsPdy6LMhUtFHAgpocR8GC6QmwMSFpZs7h6Eziw3SpThFfczTDh5rW2krkqffa11UpX3XkeTTB2FvzZKWXqPY54Y6Rq4AQ5R8L/0/*))";

fn main() {
    single_sig();
    multisig();
}

// --8<-- [start:keys]
fn wallet_and_keys(private_descriptor: &str) -> (Wallet, KeyMap) {
    let (public_descriptor, keys) = private_descriptor
        .into_wallet_descriptor(&Secp256k1::new(), NetworkKind::Test)
        .unwrap();
    let wallet = Wallet::create_single(public_descriptor)
        .network(Network::Signet)
        .create_wallet_no_persist()
        .unwrap();
    (wallet, keys)
}
// --8<-- [end:keys]

fn single_sig() {
    // --8<-- [start:sign]
    let (mut wallet, keys) = wallet_and_keys(SINGLE_SIG);
    let address = wallet.reveal_next_address(KeychainKind::External).address;
    let message = "Hello Bitcoin";

    let proof = wallet
        .sign_message(&address, message, SignatureFormat::Simple, &keys)
        .unwrap();
    let MessageProof::Signature(signature) = proof else {
        panic!("expected a signature: a single-key wallet finalizes its own");
    };
    println!("Signature: {signature}");
    // --8<-- [end:sign]

    // --8<-- [start:verify]
    let verification = verify_message(&address, message, &signature);
    println!("Valid: {}", verification.is_valid());
    // --8<-- [end:verify]
    assert!(verification.is_valid());
}

fn multisig() {
    // --8<-- [start:multisig]
    let (mut alice, alice_keys) = wallet_and_keys(ALICE);
    let (bob, bob_keys) = wallet_and_keys(BOB);
    let address = alice.reveal_next_address(KeychainKind::External).address;
    let message = "Hello Bitcoin";
    let format = SignatureFormat::Simple;

    // Alice signs. One key cannot finalize a 2-of-2, so she gets the PSBT back.
    let proof = alice
        .sign_message(&address, message, format.clone(), &alice_keys)
        .unwrap();
    let MessageProof::Psbt(psbt) = proof else {
        panic!("expected a PSBT: one key cannot finalize a 2-of-2");
    };
    let sent: String = psbt.to_string();

    // Bob checks the message and the address before he signs.
    let psbt: Psbt = sent.parse().unwrap();
    let request = detect_bip322_psbt(&psbt).expect("not a BIP-322 signing request");
    let challenge = Address::from_script(&request.message_challenge, Network::Signet).unwrap();
    println!("Sign \"{}\" for {challenge}?", request.message);

    let proof = bob.sign_message_psbt(psbt, &format, &bob_keys).unwrap();
    let MessageProof::Signature(signature) = proof else {
        panic!("expected a signature: both cosigners have signed");
    };
    // --8<-- [end:multisig]

    println!("Signature: {signature}");
    assert!(verify_message(&address, message, &signature).is_valid());
}
