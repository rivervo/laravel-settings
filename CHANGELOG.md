# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

## 0.6.0 — 2026-12-30

- Requires laravel-rust 0.7 (no code changes). Applications on laravel-rust 0.5 stay on the previous release. This release covers both laravel-rust 0.6 and 0.7. Saving settings upserts on `group` and `name`, the columns of the table's only unique index, so laravel-rust 0.6's stricter MySQL/MariaDB upserts don't change it.
- Cargo.lock updated to the latest compatible dependencies.

## 0.5.0 — 2026-12-24

- Requires laravel-rust 0.5 (`laravel-rust = "0.5"`). The crate uses none of the APIs 0.5 changed (job dispatch returning `Option`, the removed `retry_on_lost_connection`, the new `locale` fields on `config::app::App`), so there are no code changes. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.5.0/docs/upgrade.md).
- Dependencies: tokio 1.55.0, libc 0.2.192, thiserror 2.0.24, uuid 1.30.0 (lockfile).

## 0.4.0 — 2026-12-17

- Requires laravel-rust 0.4 (no code changes; thanks @MElkmeshi, #1). Applications on laravel-rust 0.3 stay on the previous release.
- Dependencies updated (`cargo update`): tokio 1.54.2, indexmap 2.15.0, rand 0.10.5, rustls 0.23.49 and others.

## 0.3.0 — 2026-12-09

- Requires laravel-rust 0.3 (unified database API without sqlx; migrations take `laravel::db::Transaction` instead of `AnyTransaction`). Applications on laravel-rust 0.2 stay on the previous release.
- The `payload` column decodes from laravel-rust 0.3's `laravel::db::Row`.

## 0.2.0 — 2026-12-04

- Requires laravel-rust 0.2. Its `laravel::db::migrations!` macro is now declared at module level (`laravel::db::migrations!(fn migrations = "...");`), so applications on laravel-rust 0.1 stay on the previous release.

## 0.1.1 — 2026-12-02

- Settings load on MySQL and PostgreSQL: the `payload` column is `json`, which those drivers don't read as text, so every load failed with a `500` ("mismatched types ... SQL type `JSON`"). The payload now reads as JSON there (and as text on SQLite or a text column), and writes bind as JSON, which PostgreSQL's `json` column needs.
- The tests run on MySQL and PostgreSQL too: set `DATABASE_URL` and enable the `mysql` or `postgres` feature.

## 0.1.0 — 2026-12-02

First release.
