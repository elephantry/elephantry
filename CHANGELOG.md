# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- Custom comparison function for testring macro;
- Support [temporal](https://crates.io/crates/temporal) crate for date and time types;
- `pg19` feature;

### Changed

- rocket_sync_db_pools 0.2;
- `Connection::escape_identifier` is now public;

## [6.0.0] - 2026-11-16

### Added

- `#[elephantry::test]`;
- Retreives columns for constraints and indexes;
- `Pager::rows` also serialize as `rows`;

### Changed

- jiff 1.0;
- jiff is now the default crate for date feature;
- Testing macros are public;

### Fixed

- `config::Builder` is now public;

## [5.3.1] - 2026-06-07

### Fixed

- Docs.rs build;

## [5.3.0] - 2026-06-06

### Added

- Impl `Eq` for `Config`;
- `Config` builder;
- Impl `FromStr` for `Config`;
- `Config::from_env`;
- `inspect::databases()`;

### Changed

- Derive `FromSql`/`ToSql` for enums instead of `FromText`/`ToText`;

### Fixed

- `Tuple::try_nth` returns an error when nth is out of bounds;
- `#[elephantry(default)]` no longer silents conversion error;

## [5.2.0] - 2026-04-28

### Added
- `value` field attribute form `Enum` derive macro;
- Supports escape bytea_output format;

### Changed
- bit-vec 0.9;
- `serde` feature also enable optionnal dependencies `serde` feature;

## [5.1.0] - 2025-10-29

### Changed
- xmltree 0.12;
- darling 0.22;

### Added
- `Connection::exist_by_pk`;
- `Connection::exist_one`;
- Improve `Bytea` usability;

## [5.0.0] - 2025-10-26

### Fixed
- Fixes pk claused field order;

### Added
- `pg16` feature with new connection options;
- Foreign types alias;
- Support [jiff](https://crates.io/crates/jiff) crate for date and time types;
- Impl `FromSql`/`ToSql` for `chrono::NaiveTime`;
- Impl `FromSql`/`ToSql` for `(chrono::NaiveTime, chrono::FixedOffset)`;
- `inspect::Constraint::NotNull` variant;
- `Notify` type;

### Changed
- `from_sql::read_*` and `from_sql::not_null` public;
- `to_sql::write_*`public;
- bit-vec 0.8;
- xmltree 0.11;
- postgres_money 0.4;

## [4.0.1] - 2024-03-18

### Fixed
- [Broken enum derive macro](https://github.com/elephantry/elephantry/pull/37).

## [4.0.0] - 2024-03-14

### Added
- `inspect::functions` function;
- `inspect::triggers` function;
- Impl `From<u64>` for `Interval`;
- Impl `From<std::time::Duration>` for `Interval`;
- `Projectable` trait;
- The inspect feature.

### Changed
- Updates Rocket to 0.5;
- Makes `inspect::Column.ty` private;
- `ToSql::to_text` returns a String.

### Removed
- Remove `inspect::Domain::constraint` deprecated field;
- Removes `inspect::Relation::ty` deprecated field;
- Removes `ToSql::to_sql` function;
- Removes `ToSql::format` function.

## [3.3.0] - 2023-05-28

### Added
- New `inspect` feature;
- Adds `ltree`, `lquery` and `ltxtquery` types;
- Impl `Copy` for `inspect::Type`;
- The `Composite` proc macro now supports unnamed struct.

### Changed
- `Box::new` and `Segment::new` takes references;

### Fixed
- Bit type inspection.

## [3.2.0] - 2023-03-17

### Added
- #[must_use] attribute;
- Impl `Clone`, `Copy`, `Debug`, `Eq` and `PatialEq` for `transaction::*` enums;
- bitflags 2.0.

## [3.1.1] - 2023-02-14

### Fixed
- [Fix c_char type error (i8 vs u8) when building on linux arm64](https://github.com/elephantry/elephantry/pull/25)

### Changed
- Removes `inspect::Relation::ty` field;
- Removes `inspect::Domain::constraint` field;

## [3.1.0] - 2023-02-11
### Added
- `pg14` feature;
- Impl `Eq` for `Bytea`, `Jsonb` and `Hstore`;
- Impl `FromSql`/`ToSql` for `[u8; N]`;
- Impl `TryFrom<elephantry::Interval>` for `std::time::Duration`;
- Impl `TryFrom<elephantry::Interval>` for `chrono::Duration`;
- New `FromText`/`ToText` to easily convert type from/to text.
- Major inspector improvemnts:
    - Inspect constraints and indexes;
    - Inspect extensions;
    - Impl `Clone` for `inspect::*` types;
    - New `inspect::Relation::kind` field;
    - New `inspect::Relation::persistence` field;
    - New `inspect::Domain::constraints` field.

### Changed
- `inspect::Relation::ty` is deprecated;
- `inspect::Domain::constraint` is deprecated.

### Fixed
- `u8` conversion.

## [3.0.0] - 2022-04-27
### Added
- Multirange support (pg >= 14);
- Arbitrary crate support;
- Makes pq::Result thread safe;
- `Connection::copy`.

### Changed
- `Entity` trait is no longer automatically impl for type impl `FromSql` +
    `ToSql`. You need to impl the `entity::Simple` empty trait. As a
    counterpart, you can use nested entity, see the `07-relation` example;
- Better derive error;
- Removes Model lifetime.
- libpq 3.0;
- config 0.13;
- ipnetwork 0.19;
- time 0.3;
- uuid 1.0.

### Removed
-  `Composite` and `Enum` traits, in flavor of implementing `FromSql`/`ToSql`
    traits directly.

### Fixed
- Update query without field.

## [2.1.0] - 2021-04-15
### Added
- Derive proc_macro can generates structure and model;
- Impl bit asign for Where.

## [2.0.0] - 2021-03-19
### Added
- `Config` supports all parameters.

### Changed
- Removes deprecated code;

## [1.7.0] - 2021-03-18
### Added
- `all-types` feature;
- [config](https://crates.io/crates/config) support via the
    `config-support` feature;
- `elephantry::Connection::ping` function;
- Derive macros support generic.

### Deprecated
- `serde-support` feature in favour of `serde`.

## [1.6.0] - 2021-02-19
### Added
- Checks features at compilation time for `Entity` derive.
- Cli displays error if schema/relation doesn’t exist.

### Fixed
- Cli correctly handles array types;
- cli prefix reserved rust keyword;
- Cli generates mod.rs files.

### Deprecated
- `elephantry::inspect` functions will returns `crate::Result` in next major
    version.


## [1.5.0] - 2121-02-02
### Added
- Impl `Clone` for `Connection` and `Pool`.

## [1.4.0] - 2121-01-22
### Added
- `values` macro;
- `Rows::into_vec` function.

## [1.3.0] - 2020-12-03
### Added
- Impl `Default` for `where::Builder`;
- `Connection::upset` function;
- `Connection::unlisten` function.

## [1.2.0] - 2020-12-02
### Added
- `Where` and `where::Builder` structs to dynamically create where clause;
- Impl FromSql/ToSql for `()`.
- `Pager::new()` is now public;
- New `Pager::rows()` function;
- `Pager` now implements `IntoIterator`.

## [1.1.1] - 2020-11-15
### Changed
- `Option::None` is now cast as Unknow type in SQL.

### Fixed
- Correctly type array in SQL.

## [1.1.0] - 2020-11-15
### Fixed
- Empty vec to sql convertion.

## [1.0.0] - 2020-10-05

First stable release.
