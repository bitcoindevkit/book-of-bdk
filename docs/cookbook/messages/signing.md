# Signing Messages

A signed message proves that you control an address without spending from it. [BIP-322](https://github.com/bitcoin/bips/blob/master/bip-0322.mediawiki) defines one way to do this for every address type, including segwit, taproot and multisig.

The [`bdk_message_signer`](https://github.com/bitcoindevkit/bdk-message-signer) crate adds BIP-322 signing to a `Wallet` through the `MessageSigner` trait. It builds on the [`bip322`](https://github.com/rust-bitcoin/bip322) crate from rust-bitcoin.

!!! warning
    `bdk_message_signer` is an [experimental](../../getting-started/tiers.md) library. Its API may change between releases.

!!! danger
    The keys and descriptors used in **The Book of BDK** are for illustration purposes only; **UNDER NO CIRCUMSTANCES** should any of the keys or descriptors containing private data be used for real money.

## Signature formats

| Format | Prefix | Use it for |
|---|---|---|
| `SignatureFormat::Simple` | `smp` | Native segwit addresses (P2WPKH, P2WSH, P2TR) with no timelocks. The shortest signature. |
| `SignatureFormat::Full(locks)` | `ful` | Any wallet address, including P2PKH and P2SH. |
| `SignatureFormat::ProofOfFunds { utxos, locks }` | `pof` | Any wallet address, and also proves the wallet controls the listed UTXOs. |

Legacy (BIP-137) signing is not supported, but `verify_message` still verifies legacy signatures.

## Sign a message

As with [signing transactions](../../design/signing.md), you pass the private keys yourself, so the wallet never needs to hold them. Split a private descriptor into a public descriptor for the wallet and a `KeyMap` for signing:

```rust
--8<-- "examples/rust/message-signing/src/main.rs:keys"
```

Then sign. `sign_message` returns a `MessageProof`: either the encoded signature, or a PSBT when the keys you passed cannot finalize it on their own.

```rust
--8<-- "examples/rust/message-signing/src/main.rs:sign"
```

`sign_message` checks every signature and never returns an invalid one. If the address always needs a timelock, it returns `Error::TimelockNeeded` with the timelocks to pass to `SignatureFormat::Full`.

## Verify a message

Verification needs no wallet, only the address, the message and the signature. `verify_message` detects the format from the signature:

```rust
--8<-- "examples/rust/message-signing/src/main.rs:verify"
```

The result is one of three states:

- **Valid**: the signature is correct. `is_valid` also accepts one with a future timelock. Use `is_valid_unconstrained` to reject those.
- **Invalid**: the signature is wrong, or is not for this address and message.
- **Inconclusive**: the signature could not be fully checked, for example for a timelocked script or a Taproot `multi_a`.

## Multisig and hardware signers

When the keys you pass cannot finalize the signature, `sign_message` returns `MessageProof::Psbt`. Pass an empty `KeyMap` to get the unsigned PSBT, for example for a hardware signer. The PSBT carries the message, so a signer can show it to the user before signing.

A cosigner completes it with `sign_message_psbt`. That method refuses any PSBT that is not a BIP-322 signing request for one of the wallet's addresses, so it cannot be used to sign a transaction.

```rust
--8<-- "examples/rust/message-signing/src/main.rs:multisig"
```

## Proof of funds

`SignatureFormat::ProofOfFunds` also signs for the wallet UTXOs you list, which proves the wallet can spend them. `verify_message` checks the signatures offline, so it cannot tell whether those UTXOs exist or are unspent.

Use `verify_funds` to check that too. You give it a function that looks up each UTXO on chain, and it returns the total amount proven.
