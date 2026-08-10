// use std::fmt;

// /// Expected failures produced by transaction validation and coin selection.
// #[derive(Debug, PartialEq, Eq)]
// pub enum TransactionError {
//     NoInputs,
//     NoOutputs,
//     ZeroValueOutput,
//     OutputsExceedInputs {
//         total_inputs: u64,
//         total_outputs: u64,
//     },
//     CoinbaseMixedWithRegularInputs,
//     MultipleCoinbaseInputs,
//     InvalidTxid,
//     InsufficientFunds {
//         available: u64,
//         required: u64,
//     },
// }

// impl fmt::Display for TransactionError {
//     fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
//         // TODO(Part 4): return a useful message for every error variant.
//         todo!("implement Display for TransactionError")
//     }
// }

// impl std::error::Error for TransactionError {}

use std::fmt;

/// Expected failures produced by transaction validation and coin selection.
#[derive(Debug, PartialEq, Eq)]
pub enum TransactionError {
    NoInputs,

    NoOutputs,

    ZeroValueOutput,

    OutputsExceedInputs {
        total_inputs: u64,
        total_outputs: u64,
    },

    CoinbaseMixedWithRegularInputs,

    MultipleCoinbaseInputs,

    InvalidTxid,

    InsufficientFunds {
        available: u64,
        required: u64,
    },
}

impl fmt::Display for TransactionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransactionError::NoInputs => {
                write!(formatter, "transaction must contain at least one input")
            }

            TransactionError::NoOutputs => {
                write!(formatter, "transaction must contain at least one output")
            }

            TransactionError::ZeroValueOutput => {
                write!(
                    formatter,
                    "non-OP_RETURN outputs must have a value greater than zero"
                )
            }

            TransactionError::OutputsExceedInputs {
                total_inputs,
                total_outputs,
            } => {
                write!(
                    formatter,
                    "outputs exceed inputs: {} sats in, {} sats out",
                    total_inputs, total_outputs
                )
            }

            TransactionError::CoinbaseMixedWithRegularInputs => {
                write!(
                    formatter,
                    "coinbase inputs cannot be mixed with regular inputs"
                )
            }

            TransactionError::MultipleCoinbaseInputs => {
                write!(
                    formatter,
                    "a transaction cannot contain multiple coinbase inputs"
                )
            }

            TransactionError::InvalidTxid => {
                write!(
                    formatter,
                    "regular input must contain a non empty transaction ID"
                )
            }

            TransactionError::InsufficientFunds {
                available,
                required,
            } => {
                write!(
                    formatter,
                    "insufficient funds: {} sats available, {} sats required",
                    available, required
                )
            }
        }
    }
}

impl std::error::Error for TransactionError {}
