# Recovering from a Lost Database

If you lose the wallet database but still have the original descriptors, you can
rebuild the transaction history that your chain source knows about. The
descriptors reproduce the same addresses on the same network. The database also
records facts that a chain source cannot tell you, such as how many unused
addresses the wallet has already given out.

For example, suppose you gave out receive addresses 0 through 8, but only
address 1 received a payment. Loading the saved database lets the wallet hand
out address 9 next. A fresh wallet that discovers only the payment to address 1
can hand out address 2 next, even though someone may already have an invoice
for it.

## Rebuild the wallet

1. If you have a database backup, [load it](sqlite.md) to recover the state
   saved at that point. Otherwise, create a new database with the original
   receive and change descriptors and network.
2. With Electrum or Esplora, run a [full scan](../syncing/full-scan-vs-sync.md)
   and apply the update. Choose a stop gap that covers the unused runs you
   expect on each keychain. If enough consecutive addresses have no history,
   the scan can stop before a later payment. A regular sync covers only scripts
   the wallet already knows to check.
3. If you recorded the highest address index issued on each keychain, reveal
   addresses through those indexes with `Wallet::reveal_addresses_to`. Sync
   the revealed scripts if the scan may have stopped short. Persist the updated
   wallet before issuing more addresses. The highest index found in a scan
   identifies a script with activity. The wallet may have issued additional
   addresses beyond that index.

The same distinction applies to transaction history. A scan can find a payment
that has since been spent because the script still has a history even though
its balance is zero. An unconfirmed transaction can be rediscovered if the source
still knows it. A transaction you added only to the wallet's transaction graph
and never broadcast must come from a backup or another copy. Scanning also
cannot reconstruct application records such as which invoice an address was
issued for.
