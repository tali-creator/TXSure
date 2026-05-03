use serde_json::json;
use tx_sure::verify::extract_transfers;

#[test]
fn test_extract_valid_sol_transfer() {
    let tx = json!({
        "meta": { "err": null },
        "transaction": {
            "message": {
                "instructions": [{
                    "program": "system",
                    "parsed": {
                        "type": "transfer",
                        "info": {
                            "source": "AAAA",
                            "destination": "BBBB",
                            "lamports": 5000
                        }
                    }
                }]
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert_eq!(transfers.len(), 1);
    assert_eq!(transfers[0].from, "AAAA");
    assert_eq!(transfers[0].to, "BBBB");
    assert_eq!(transfers[0].lamports, 5000);
    assert!(transfers[0].success);
}

#[test]
fn test_extract_no_transfers() {
    let tx = json!({
        "meta": { "err": null },
        "transaction": {
            "message": {
                "instructions": []
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert!(transfers.is_empty());
}

#[test]
fn test_extract_failed_transaction() {
    let tx = json!({
        "meta": { "err": { "InsufficientFunds": {} } },
        "transaction": {
            "message": {
                "instructions": [{
                    "program": "system",
                    "parsed": {
                        "type": "transfer",
                        "info": {
                            "source": "AAAA",
                            "destination": "BBBB",
                            "lamports": 5000
                        }
                    }
                }]
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert_eq!(transfers.len(), 1);
    assert!(!transfers[0].success);
}

#[test]
fn test_extract_ignore_non_system_program() {
    let tx = json!({
        "meta": { "err": null },
        "transaction": {
            "message": {
                "instructions": [{
                    "program": "spl-token",
                    "parsed": {
                        "type": "transfer",
                        "info": {
                            "source": "AAAA",
                            "destination": "BBBB",
                            "lamports": 5000
                        }
                    }
                }]
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert!(transfers.is_empty());
}

#[test]
fn test_extract_missing_fields_graceful() {
    let tx = json!({
        "meta": { "err": null },
        "transaction": {
            "message": {
                "instructions": [{
                    "program": "system",
                    "parsed": {
                        "type": "transfer",
                        "info": {}
                    }
                }]
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert_eq!(transfers.len(), 0);
}

#[test]
fn test_extract_multiple_transfers() {
    let tx = json!({
        "meta": { "err": null },
        "transaction": {
            "message": {
                "instructions": [
                    {
                        "program": "system",
                        "parsed": {
                            "type": "transfer",
                            "info": {
                                "source": "AAAA",
                                "destination": "BBBB",
                                "lamports": 1000
                            }
                        }
                    },
                    {
                        "program": "system",
                        "parsed": {
                            "type": "transfer",
                            "info": {
                                "source": "CCCC",
                                "destination": "DDDD",
                                "lamports": 2000
                            }
                        }
                    }
                ]
            }
        }
    });

    let transfers = extract_transfers(&tx);
    assert_eq!(transfers.len(), 2);
    assert_eq!(transfers[0].lamports, 1000);
    assert_eq!(transfers[1].lamports, 2000);
}
