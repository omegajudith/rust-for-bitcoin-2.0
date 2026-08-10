# Rust for Bitcoin 2.0, Week 2

## Modelling a Bitcoin Transaction

This assignment models a simplified Bitcoin transaction in Rust.

The transaction uses integer satoshis for monetary values. It does not serialize,
sign, or broadcast a real Bitcoin transaction.

The main Rust concepts used in this assignment are structs, enums, traits,
ownership, borrowing, collections, and `Result` based error handling.

## Written answers

### 1. What is a Bitcoin transaction input?

A transaction input points to a previous unspent transaction output and provides
the value that the new transaction is spending.

In this simplified model, a regular input contains an `OutPoint`, a value, and a
sequence number.

### 2. What is a Bitcoin transaction output?

A transaction output specifies an amount of bitcoin and where that amount can be
spent.

In this assignment, a `TxOutput` contains a value, a recipient, and an
`OutputType`.

### 3. What is a UTXO?

UTXO means Unspent Transaction Output.

It is an output from an earlier transaction that has not yet been spent. A new
transaction uses an existing UTXO as one of its inputs.


### 4. What does an outpoint identify?

An outpoint identifies a specific output from a previous transaction.

It contains the previous transaction ID and the output index, called `vout`.

It is displayed as:

txid:vout


5. How is a transaction fee calculated?

The transaction fee is calculated by subtracting the total output value from the total input value.

fee = total inputs - total outputs

For example, this transaction has 120,000 sats in inputs and 118,000 sats in outputs, giving a fee of 2,000 sats.

6. Why use integers rather than floating point numbers for bitcoin amounts?


Bitcoin amounts are represented using integer satoshis because satoshis are exact units.

Using floating point numbers can introduce rounding errors. Using integer satoshis keeps bitcoin calculations exact.



7. Why does total_input_value() borrow self?

The method only needs to read the transaction's inputs. It does not need to change or take ownership of the transaction.

Borrowing self allows the method to calculate the total while keeping the transaction available for further use.



8. Why does add_input() take &mut self?

add_input() changes the transaction by adding an input to its inputs collection.

Because the transaction is being modified, the method needs a mutable reference to self.

The input is then moved into the transaction, so the transaction owns that input.



9. What happens when an input is moved into a transaction?

When an input is passed to add_input(), ownership of the input is moved into the transaction.

The original variable cannot be used again after the move unless the value was copied or cloned.

This is part of Rust's ownership system and prevents multiple parts of a program from incorrectly owning the same value.



10. Why is Result preferable to panic! for validation failures?

Result allows an expected failure to be returned to the caller and handled properly.

For example, if a transaction has more outputs than inputs, validate() can return an OutputsExceedInputs error.

Using panic! would stop the program instead of allowing the caller to decide how to handle the invalid transaction.



11. How do enums help model regular and coinbase inputs?

The InputKind enum allows the transaction model to represent different kinds of inputs.

A regular input contains an OutPoint, value, and sequence number.

A coinbase input contains a block height and reward.

Using an enum makes these different cases explicit. Rust's match expression also requires the code to handle the different variants.


12. How does the BitcoinValue trait reduce duplication?

The BitcoinValue trait provides a common value() method for types that have a bitcoin value.

Both TxOutput and InputKind implement the trait.

This allows the transaction code to calculate input and output totals using the same logic instead of creating separate value extraction methods for each type.

The trait also provides value_in_btc(), which converts a value from satoshis to bitcoin.






## Part 7, Ownership Experiment

The ownership experiment showed what happens when a value is moved into a transaction and then used again.

For example:


error[E0382]: borrow of moved value


The value was moved when it was passed into the transaction. Rust then prevented the original variable from being used again because it no longer owned the value.

This is Rust's ownership system preventing the program from using data after ownership has been transferred.

## Design Notes

The transaction uses integer satoshis instead of floating point numbers so bitcoin amounts can be handled exactly.

The UTXO selection algorithm processes available UTXOs in their existing order and keeps selecting them until the target amount is reached. This keeps the implementation simple and demonstrates borrowing.

The selected UTXOs are returned as borrowed references, so the original UTXO collection is not copied or moved.

The transaction validation returns `Result` and `TransactionError` instead of panicking when invalid transaction data is provided.

The optional transaction state extension was not implemented because it was not required for the core assignment.

## Example Output

The output from `cargo run` is:

Transaction
Version: 2
Locktime: 0
Inputs: 2
Outputs: 2
Total input: 120000 sats
Total output: 118000 sats
Fee: 2000 sats


