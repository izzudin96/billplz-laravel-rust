use hmac::{Hmac, Mac};
use sha2::{Sha256, Sha512};

/// Parameters used by Billplz for the redirect X-Signature, in order.
pub const REDIRECT_SIGNATURE_FIELDS: [&str; 5] = [
    "billplzid",
    "billplzpaid_at",
    "billplzpaid",
    "billplztransaction_id",
    "billplztransaction_status",
];

/// Parameters used by Billplz for the webhook X-Signature, in order.
pub const WEBHOOK_SIGNATURE_FIELDS: [&str; 14] = [
    "amount",
    "collection_id",
    "due_at",
    "email",
    "id",
    "mobile",
    "name",
    "paid_amount",
    "paid_at",
    "paid",
    "state",
    "transaction_id",
    "transaction_status",
    "url",
];

const REDIRECT_FIELDS: [(&str, &str); 5] = [
    ("billplzid", "id"),
    ("billplzpaid_at", "paid_at"),
    ("billplzpaid", "paid"),
    ("billplztransaction_id", "transaction_id"),
    ("billplztransaction_status", "transaction_status"),
];

pub fn hmac_sha256(key: &str, message: &str) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC accepts keys of every length");
    mac.update(message.as_bytes());

    hex(&mac.finalize().into_bytes())
}

pub fn hmac_sha512(key: &str, message: &str) -> String {
    let mut mac =
        Hmac::<Sha512>::new_from_slice(key.as_bytes()).expect("HMAC accepts keys of every length");
    mac.update(message.as_bytes());

    hex(&mac.finalize().into_bytes())
}

/// Build the `key + value | key + value` source string Billplz signs.
pub fn source_string(
    fields: &[&str],
    values: &std::collections::HashMap<String, String>,
) -> String {
    fields
        .iter()
        .map(|field| {
            format!(
                "{field}{}",
                values.get(*field).map(String::as_str).unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// Build the redirect source string from the unprefixed `billplz[...]` values.
pub fn redirect_source_string(values: &std::collections::HashMap<String, String>) -> String {
    REDIRECT_FIELDS
        .iter()
        .map(|(prefix, field)| {
            format!(
                "{prefix}{}",
                values.get(*field).map(String::as_str).unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// Build a webhook source string from the raw POST fields.
pub fn webhook_source_string(values: &std::collections::HashMap<String, String>) -> String {
    source_string(&WEBHOOK_SIGNATURE_FIELDS, values)
}

/// Constant-time comparison of two lowercase hex digests.
pub fn verify(expected: &str, given: &str) -> bool {
    let expected = expected.as_bytes();
    let given = given.as_bytes();

    if expected.len() != given.len() {
        return false;
    }

    expected
        .iter()
        .zip(given)
        .fold(0u8, |acc, (left, right)| acc | (left ^ right))
        == 0
}

/// V5/V6 checksum: HMAC-SHA512 over the endpoint-specific values in order.
///
/// Pass the values exactly as Billplz lists them in the endpoint's `checksum`
/// row (usually ending with `epoch`), without separators.
pub fn checksum(key: &str, parts: &[&str]) -> String {
    hmac_sha512(key, &parts.concat())
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn checksum_matches_billplz_documentation_vector() {
        assert_eq!(
            checksum("S-R5t3Uw6SrwXNWyZV-naVHg", &["My payment order title", "1681724303"]),
            "575c35c13ba37ccc2a434529e5082a71a574d304ba007592af44339d4436467d6a49107c95e51905cd80dce0f745760bd42fe73e2bc3bcd7ab79d07cc7fb4fa4"
        );
    }

    #[test]
    fn redirect_source_uses_prefixed_keys() {
        let mut values = HashMap::new();
        values.insert("id".to_owned(), "bill-1".to_owned());
        values.insert("paid".to_owned(), "true".to_owned());

        assert_eq!(
            redirect_source_string(&values),
            "billplzidbill-1|billplzpaid_at|billplzpaidtrue|billplztransaction_id|billplztransaction_status"
        );
    }
}
