use rfb_labs_week_2::{
    find_outputs_for_recipient, highest_value_output, InputKind, OutPoint, OutputType, Transaction,
    TransactionError, TxOutput,
};

fn regular_input(value: u64) -> InputKind {
    InputKind::Regular {
        previous_output: OutPoint {
            txid: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            vout: 0,
        },
        value,
        sequence: u32::MAX,
    }
}

fn output(value: u64, recipient: &str) -> TxOutput {
    TxOutput {
        value,
        recipient: recipient.into(),
        output_type: OutputType::P2wpkh,
    }
}

#[test]
fn valid_regular_transaction_passes_validation() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(120_000));
    transaction.add_output(output(90_000, "bc1qreceiver"));
    transaction.add_output(output(28_000, "bc1qsender"));

    assert_eq!(transaction.validate(), Ok(()));
    assert_eq!(transaction.total_input_value(), 120_000);
    assert_eq!(transaction.total_output_value(), 118_000);
    assert_eq!(transaction.fee(), Ok(2_000));
}

#[test]
fn outputs_cannot_exceed_inputs() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(50_000));
    transaction.add_output(output(60_000, "bc1qreceiver"));

    assert_eq!(
        transaction.validate(),
        Err(TransactionError::OutputsExceedInputs {
            total_inputs: 50_000,
            total_outputs: 60_000,
        })
    );
}

#[test]
fn transaction_without_inputs_is_rejected() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_output(output(10_000, "bc1qreceiver"));

    assert_eq!(transaction.validate(), Err(TransactionError::NoInputs));
}

#[test]
fn transaction_without_outputs_is_rejected() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(10_000));

    assert_eq!(transaction.validate(), Err(TransactionError::NoOutputs));
}

#[test]
fn zero_value_regular_output_is_rejected() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(10_000));
    transaction.add_output(output(0, "bc1qreceiver"));

    assert_eq!(
        transaction.validate(),
        Err(TransactionError::ZeroValueOutput)
    );
}

#[test]
fn coinbase_and_regular_inputs_cannot_be_mixed() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(10_000));

    transaction.add_input(InputKind::Coinbase {
        block_height: 100,
        reward: 50_000,
    });

    transaction.add_output(output(60_000, "bc1qreceiver"));

    assert_eq!(
        transaction.validate(),
        Err(TransactionError::CoinbaseMixedWithRegularInputs)
    );
}

#[test]
fn multiple_coinbase_inputs_are_rejected() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(InputKind::Coinbase {
        block_height: 100,
        reward: 50_000,
    });

    transaction.add_input(InputKind::Coinbase {
        block_height: 101,
        reward: 50_000,
    });

    transaction.add_output(output(90_000, "bc1qreceiver"));

    assert_eq!(
        transaction.validate(),
        Err(TransactionError::MultipleCoinbaseInputs)
    );
}

#[test]
fn regular_input_with_empty_txid_is_rejected() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(InputKind::Regular {
        previous_output: OutPoint {
            txid: String::new(),
            vout: 0,
        },
        value: 10_000,
        sequence: u32::MAX,
    });

    transaction.add_output(output(9_000, "bc1qreceiver"));

    assert_eq!(transaction.validate(), Err(TransactionError::InvalidTxid));
}

#[test]
fn highest_value_output_is_found() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(100_000));
    transaction.add_output(output(20_000, "bc1qone"));
    transaction.add_output(output(70_000, "bc1qtwo"));
    transaction.add_output(output(10_000, "bc1qthree"));

    let highest = highest_value_output(&transaction).unwrap();

    assert_eq!(highest.value, 70_000);
    assert_eq!(highest.recipient, "bc1qtwo");
}

#[test]
fn outputs_can_be_found_for_a_recipient() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(regular_input(100_000));
    transaction.add_output(output(20_000, "bc1qreceiver"));
    transaction.add_output(output(30_000, "bc1qsender"));
    transaction.add_output(output(40_000, "bc1qreceiver"));

    let outputs = find_outputs_for_recipient(&transaction, "bc1qreceiver");

    assert_eq!(outputs.len(), 2);
    assert_eq!(outputs[0].value, 20_000);
    assert_eq!(outputs[1].value, 40_000);
}
#[test]
fn valid_coinbase_transaction_passes_validation() {
    let mut transaction = Transaction::new(2, 0);

    transaction.add_input(InputKind::Coinbase {
        block_height: 100,
        reward: 50_000,
    });

    transaction.add_output(output(50_000, "bc1qminer"));

    assert_eq!(transaction.validate(), Ok(()));
    assert_eq!(transaction.total_input_value(), 50_000);
    assert_eq!(transaction.total_output_value(), 50_000);
    assert_eq!(transaction.fee(), Ok(0));
}
