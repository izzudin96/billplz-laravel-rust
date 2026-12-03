//! A typed Billplz client for Rust, built to slot into Laravel Rust.
//!
//! The crate covers the money-in side of Billplz:
//!
//! - Bills (create, get, delete, transactions) on `v3`, the only version
//!   Billplz documents Bills under.
//! - Collections, payment methods, FPX banks, Webhook Rank, payment gateways,
//!   and customer receipt delivery on `v3`/`v4`.
//! - Redirect and webhook X Signature verification (HMAC-SHA256).
//! - V5/V6-style checksum signing (HMAC-SHA512) as a building block.
//!
//! Payment Orders (money out) and Agreements/Auto-Deduct live under `v5` and
//! `v6`; see the README for why they are a separate scope.

mod client;
mod config;
mod dto;
mod error;
pub mod signature;

#[cfg(feature = "laravel")]
pub mod laravel;

pub use client::{Client, CollectionStatus, TransactionStatus};
pub use config::{ApiVersion, Config};
pub use dto::{
    Bill, BillOptions, Collection, CollectionPage, CreateBill, CreateCollection,
    CustomerReceiptDelivery, FpxBank, FpxBanks, Logo, PaymentGateway, PaymentGateways,
    PaymentMethod, PaymentMethods, RedirectPayload, SplitPayment, Transaction, TransactionsPage,
    WebhookPayload, WebhookRank,
};
pub use error::Error;
