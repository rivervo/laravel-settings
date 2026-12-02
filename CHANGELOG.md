# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

## 0.1.1 — 2026-12-02

- Settings load on MySQL and PostgreSQL: the `payload` column is `json`, which those drivers don't read as text, so every load failed with a `500` ("mismatched types ... SQL type `JSON`"). The payload now reads as JSON there (and as text on SQLite or a text column), and writes bind as JSON, which PostgreSQL's `json` column needs.
- The tests run on MySQL and PostgreSQL too: set `DATABASE_URL` and enable the `mysql` or `postgres` feature.

## 0.1.0 — 2026-12-02

First release.
