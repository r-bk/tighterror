<!-- markdownlint-configure-file { "MD024": { "siblings_only": true } } -->

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- the published packages of `tighterror-build` and `cargo-tighterror` contain
  the license files.

## [0.1.3], [b-0.1.3], [c-0.1.3] - 2026-12-26

### Added

- deprecate an error or a category with `deprecated`, so that the compiler
  warns the code that uses it. The warning shows the note, and the docs show
  the optional `since`:

  ```kdl
  category Net {
      error TIMEOUT
      error SLOW_HOST {
          spec { deprecated "use TIMEOUT instead" since="1.2.0" }
      }
  }
  ```

  A deprecated category deprecates its errors and its category type too.

### Fixed

- the generated code compiles when a category is named `A` or `C`, or an error
  is named `A` or `EK`. A generated file kept in source control changes when
  it is regenerated.
- an update of an output file keeps its permissions. Until now it left the
  file readable only by its owner on Unix.
- a failed update no longer leaves a `tighterror.*.rs` file next to the output
  file.

## [0.1.2], [b-0.1.2], [c-0.1.2] - 2026-12-25

### Fixed

- the generated code compiles in a module that defines its own `Result` with
  one type parameter:

  ```rust
  pub mod errors {
      pub type Result<T> = core::result::Result<T, Error>;

      tighterror::include_errors!(errors);
  }
  ```

  Until now this required `result-from-err-kind #false`.

- the generated code compiles in a module that defines or imports names such
  as `None`, `Option` or `core`. It names the items of `core` and `std` by
  their full path, so a generated file kept in source control changes when it
  is regenerated.

  A crate on the 2015 edition has to declare `extern crate tighterror;` and,
  unless it is `#![no_std]`, `extern crate core;` in its root.

## [0.1.1], [b-0.1.1], [c-0.1.1] - 2026-12-25

### Changed

- require Rust 1.95 or newer for all three crates. Until now they required
  Rust 1.99.1.

## [0.1.0], [b-0.1.0], [c-0.1.0] - 2026-12-25

A release that adds fixed numbers and layouts of error kinds, and the
conversion of I/O errors. A specification for 0.0.25 needs no change.

### Added

- set the number of a category or an error with `num`, so that removing
  one no longer renumbers the ones after it. An unset number follows the
  previous one, as the discriminants of a Rust enum do:

  ```kdl
  category Parser {
      error BAD_TOKEN
      error QUEUE_FULL num=3
      error EMPTY
  }
  ```

  `QUEUE_FULL` is 3 and `EMPTY` 4, whether or not an error 2 stands before
  them. A number without an error or a category is rejected by
  `from_value()`.

- set the number of variant bits of a module with `variant-bits`, so that
  new errors no longer change the values of the error kinds. A module that
  sets it and keeps its numbers keeps the values of its own error kinds,
  which `value()` returns:

  ```kdl
  module errors {
      spec { variant-bits 8 }
      category Parser {
          error BAD_TOKEN
      }
  }
  ```

- require a module to spell out the layout of its error kinds with
  `explicit-layout`. The generation fails unless the module sets `repr` and
  `variant-bits`, and every category and error sets its `num`, so that an
  error added without a number never moves the others:

  ```kdl
  module errors {
      spec { explicit-layout #true; repr u16; variant-bits 8 }
      category Parser num=0 {
          error BAD_TOKEN num=1
          error QUEUE_FULL num=3
      }
  }
  ```

- convert a `std::io::Error` into the generated `Error` with `?`. A category
  that sets `io-error` holds an error for every stable `std::io::ErrorKind`,
  with its display text:

  ```kdl
  category Io {
      spec { io-error #true }
  }
  ```

  `ErrorKind::io_kind()` returns the std kind, and a `std::io::ErrorKind`
  converts into `ErrorKind`. The OS error code and the message of the
  `std::io::Error` are not kept.

### Fixed

- the generated unit tests compile in a crate on the 2018 edition.
- the generation no longer panics for a module with more than 128 categories
  that all wrap the errors of other crates.
- an update of an output file that isn't valid UTF-8 reports a failed read.
  Until now it reported a failed write.

## [0.0.25], [b-0.0.25], [c-0.0.25] - 2026-11-30

A backward incompatible release that replaces variant types with category
types, whose variants can carry fields.

### Added

- generate a category type, an enum with a variant per error of the
  category, with the `category-type` setting of a category, or of a module
  for all its categories. A function that fails with the errors of one
  category only can return it, and `?` converts it into `Error`:

  ```kdl
  category Parser {
      spec { category-type #true }
      error BAD_TOKEN display="Decoded an invalid token."
      error QUEUE_FULL
  }
  ```

  `category-type #true` names the enum after the category, e.g.,
  `ParserError`, and `category-type TokenError` names it `TokenError`.

- carry fields in the variants of a category type, and show them in the
  display text of a variant with the `format` setting of its error:

  ```kdl
  error BAD_TOKEN display="Decoded an invalid token." {
      spec { format "invalid token {token:?} at offset {offset}" }
      field token type="&'a str"
      field offset type=usize
  }
  ```

  A field may borrow with a lifetime named by a single lowercase letter,
  e.g., `'a`, which becomes a lifetime parameter of the category type, as
  in `ParserError<'a>`. The conversion into `Error` keeps the error kind
  and drops the fields.

### Removed

- remove variant types: the `variant-type` setting, the generated
  `variant::types` module and the `tighterror::VariantType` trait. A
  specification that sets `variant-type` fails the generation, and code
  generated with variant types no longer compiles. A category type of a
  category with one error takes their place. It derives `Debug` alone,
  while a variant type was `Clone` and `Copy`.

## [0.0.24], [b-0.0.24], [c-0.0.24] - 2026-10-31

A backward incompatible release that moves the specification to KDL, and
adds a build script API, the `repr` setting and wrapped categories.

### Added

- add a `category()` method to the generated `Error`. Until now it came only
  through the `tighterror::Error` trait.

- add `tighterror_build::build()` and `BuildOptions` to generate the code in
  a build script, and `tighterror::include_errors!` to include it. `build()`
  writes the code of every module to `OUT_DIR`, and asks Cargo to run the
  build script again when the specification file changes:

  ```rust
  // build.rs
  fn main() -> Result<(), tighterror_build::errors::TbError> {
      tighterror_build::build()
  }
  ```

  ```rust
  /// Crate errors.
  pub mod errors {
      tighterror::include_errors!(errors);
  }
  ```

  `BuildOptions` sets the specification path and the unit tests. `build()`
  logs to stderr when no logger is set, so a later `env_logger::init()` in
  the same build script panics.

- set the underlying type of the error kinds of a module with the `repr`
  setting, so that `value()` and `from_value()` keep their type as the
  module gains errors. The generation fails when the kinds need more bits
  than the type has:

  ```kdl
  module errors {
      spec { repr u32 }
      // ...
  }
  ```

- wrap the tighterror of another crate in a category, so that `?` converts
  the errors of that crate and callers still match them with its constants:

  ```kdl
  category Text {
      spec {
          wrap-error-type text::errors::Error
          wrap-kind-type text::errors::ErrorKind
      }
  }
  ```

  `ErrorKind::wrapped()` gives a wrapped error kind back by its type, e.g.,
  in a match guard. A wrapped error kind keeps its name and display text.
  The width of the wrapped kinds is known only at compile time, so a `repr`
  too narrow for them fails the compilation.

### Changed

- write specification files in KDL, `tighterror.kdl` by default. YAML and
  TOML specification files are no longer read. A specification names every
  module and category. The settings of a node go in its `spec` node, in
  kebab-case, and an error may also set its `display` on the line of its
  node:

  ```kdl
  module errors {
      spec { err-name MyError }
      category General {
          error BAD_FILE display="File is invalid."
      }
  }
  ```

- move the error kinds of tighterror-build from `kind::parser::` and
  `kind::coder::` to `kind::`, e.g., `kind::BAD_NAME`. Remove the kinds of
  YAML and TOML (`BAD_YAML`, `BAD_TOML`, `BAD_KEYWORD_TYPE` and
  `MUTUALLY_EXCLUSIVE_KEYWORDS`), and add `BAD_KDL`, `BAD_ENUM_VALUE`,
  `REPR_TOO_NARROW` and `OUT_DIR_NOT_SET`.

- put the error kinds of a module in one namespace by default, e.g.,
  `kind::BAD_FILE` and `variant::types::BadFile`. Error names must then be
  unique in the module, so a specification that uses a name in two
  categories needs a module per category, e.g., `kind::general::BAD_FILE`:

  ```kdl
  module errors {
      spec { flat-kinds #false }
      // ...
  }
  ```

- leave the category constant without a doc unless the category sets `doc`.
  Until now the only category of a module was documented as "General error
  category.", so a crate that denies `missing_docs` now has to document it.

- log in the format of `env_logger` in cargo-tighterror, e.g.,
  `[ERROR target] message` in place of ` ERROR target > message`, with
  continuation lines indented. `RUST_LOG` still sets the level, and
  `RUST_LOG_STYLE` now sets the colors.

- implement `core::error::Error` for the generated types in `no_std`
  modules too, unless the module sets `error-trait #false`. Until now a
  `no_std` module had no error trait.

- store the error kind in a `NonZero` integer, so that `Option<Error>` and
  `Result<(), Error>` take no more space than `Error`. The value 0 is never
  an error kind, which gives every error kind a new value, so a raw value
  from 0.0.23 decodes to another kind or to `None`. A module whose largest
  category has a power-of-two number of errors takes one bit more, e.g.,
  256 errors in one category take a `u16`. A `match` on error kind
  constants needs a `_` arm even when they cover every value of the integer.

### Removed

- remove the `yaml` and `toml` cargo features of tighterror-build, and its
  `DEFAULT_SPEC_PATH_YAML` and `DEFAULT_SPEC_PATH_TOML` constants. KDL
  support is always built, and `DEFAULT_SPEC_PATH_KDL` names its default
  file.

### Fixed

- link the docs of the generated `Error`, `ErrorKind` and `ErrorCategory` to
  the `kind` and `category` modules again. The broken links failed
  `cargo doc` with warnings denied, as in the docs.rs build of
  tighterror-build 0.0.23.

- reject a value with bits set above the error kind in `from_value()`.
  Until now a module with more than one category ignored them, and returned
  another error kind.

## [0.0.23], [b-0.0.23], [c-0.0.23] - 2026-10-27

A backward incompatible release that requires Rust 1.99.1 and formats
generated code in the 2024 style.

### Changed

- require Rust 1.99.1 or newer for all three crates. Until now no minimum
  was declared, and the crates were tested with Rust 1.76.

- format generated code in the 2024 style. A generated file kept in source
  control now passes `cargo fmt --check` in a crate on the 2024 edition, and
  fails it in a crate on the 2021 edition, which orders `use` items
  differently. A crate on the 2021 edition keeps the two in agreement with
  this line in its `rustfmt.toml`:

  ```toml
  style_edition = "2021"
  ```

- end multi-line doc comments in generated code with ` */`, the form that
  rustfmt in Rust 1.100 and newer requires and older versions keep

- write a one-line `doc` that ends in a newline, e.g., a YAML `doc: |`
  block, as a `///` line comment instead of a block comment

- reject a spec in which two errors get variant types of the same name,
  within a category, or within a module with `flat_kinds`. Until now such a
  spec generated code that did not compile.

- leave a generated file unformatted when a module is named `gen` or a
  category `Gen`, because `gen` is a reserved keyword in the 2024 edition.
  The generated code itself still compiles under the 2021 edition.

### Fixed

- generated code passes `cargo clippy` with warnings denied again. Since
  Rust 1.83 clippy reported `needless_lifetimes` in it.

- accept an error whose name derives a variant type name equal to the name
  of a module struct, e.g., `ERROR_KIND`, when the error gets no variant
  type

## [0.0.22], [b-0.0.22], [c-0.0.22] - 2024-08-31

A backward incompatible and relatively big release that adds support for
Variant Types.

### Added

- add support for Variant Types.

  Variant Types are ZSTs generated for enabled error kinds. They simplify
  error handling in functions that have a single error condition.
  In such functions returning an `Error` is excessive because this makes a
  caller handle a not exhaustive list of errors. Returning a ZST instead
  simplifies error handling because a caller needs to handle only a single
  error.

### Changed

- disallow underscore `_` in `UpperCamel` case identifiers
- use singular names for public modules, e.g., `kinds` became `kind`

## [0.0.21], [b-0.0.21], [c-0.0.21] - 2024-07-20

A small cleanup release - align documentation and add small code cleanups.

### Changed

- cleanup documentation
  - UPPER_SNAKE error name casing in examples
  - rephrase _separate files_ mode documentation

- ensure category name casing conversions use `UpperCamel` case as the source
  case instead of letting `convert_case` crate guess it

## [0.0.20], [b-0.0.20], [c-0.0.20] - 2024-07-19

### Changed

- update documentation following the reordering of category and variant bits
  in binary representation of _error kind_

## [0.0.19], [b-0.0.19], [c-0.0.19] - 2024-07-19

A backward incompatible release.

### Changed

- reorder the error kind binary representation to put the category bits higher
  in significance order.

- change the required case for error names from `UpperCamel` to `UPPER_SNAKE`.
  This is done to make the error definitions in markup language have the same
  casing as Rust error-kind constants have. This way grepping for an _error
  kind_ returns the error definition together with error usages.

## [0.0.18], [b-0.0.18], [c-0.0.18] - 2024-07-05

A backward incompatible release.

### Added

- add new `CodegenOptions` methods to manipulate the underlying option
  directly. This is done because the signature of the existing methods `spec`
  and `output` was changed (see below):
  - `CodegenOptions::spec_option(&mut self, spec: Option<PathBuf>)`
  - `CodegenOptions::output_option(&mut self, output: Option<PathBuf>)`

### Changed

- rename "interface" traits to a shorter form without the `TightError` prefix:
  - `TightErrorCategory` to `Category`
  - `TightErrorKind` to `Kind`
  - `TightError` to `Error`

- use `PathBuf` for paths where previously a `String` was used.
  This affects `CodegenOptions` methods dealing with paths in a backward
  incompatible way:
  - change `CodegenOptions::spec` method to receive a `impl Into<PathBuf>`
    instead of `impl Into<Option<String>>`
  - change `CodegenOptions::output` method to receive a `impl Into<PathBuf>`
    instead of `impl Into<Option<String>>`

## [0.0.17], [b-0.0.17], [c-0.0.17] - 2024-06-29

### Changed

- `MainObject::output` can be either absolute path, a relative path or hyphen.
  Till now a relative path was calculated relative to the current working
  directory. Starting from this version a relative path is calculated
  relative to the directory containing the specification file.

### Added

- `MainObject::output` path can now point to a directory. When done so,
  and _separate files_ mode is disabled (see below), the output is written to
  file `tighterror.rs` under the directory.

- add support for _separate files_ mode. In this mode every module in
  specification is written into a separate file. `MainObject::output` must point
  to an existing directory. The files are written under the directory and
  the filenames are derived from corresponding module names with addition of the
  `.rs` extension.

## [0.0.16], [b-0.0.16], [c-0.0.16] - 2024-06-21

### Changed

- add support for _multiple modules_

  Now it is possible to maintain more than one _tighterror_ module in the
  same specification file. This allows having dedicated error types
  for different sub-systems in a large codebase.

  ```yaml
  ---
  modules:
    - name: errors
      categories:
        - name: Parser
          errors:
            - BadToken

    - name: internal_errors
      categories:
        - name: Scheduler
          errors:
            - QueueFull: Scheduler queue is full.
            - Timeout: Operation timed out.
  ```

- add fine-grained errors in `tighterror-build`.

  This allows a better unit-testing because error conditions have more specific
  error codes. Hence, it becomes less possible that a unit has returned an error
  code, but the error condition that returned the error code is not the one that
  the unit-test intended to check.

## [0.0.15], [b-0.0.15], [c-0.0.15] - 2024-05-18

A small release on the way to multiple modules.

### Changed

- add a custom implementation of `core::fmt::Debug` for `ErrorKind` and
  `ErrorCategory`. The default implementation only prints the decimal value
  of the underlying Rust type. The new custom implementation prints the name,
  and in case of `ErrorKind` also the category, of the object.

## [0.0.14], [b-0.0.14], [c-0.0.14] - 2024-04-26

A relatively big release with support for multiple categories.

### Added

- add support for multiple categories

  Now it is possible to define multiple custom categories using the new
  `categories` keyword. For example, the following YAML specification defines
  two error categories `Parsing` and `Network`, each with its own set of errors.
  Note that error names are unique only within a category, i.e., they may repeat
  in different categories.

  ```yaml
  ---
  categories:
    - name: Parsing
      errors:
        - BadToken
        - BadOperator
        - Timeout

    - name: Network
      errors:
        - Timeout
        - ConnectionRefused
  ```

- add a new module-level attribute `flat_kinds`

  By default error names are required to be unique on category level only and
  may repeat in different categories. This forces _tighterror_ to place the
  constants within a category-specific sub-module so that repeating error names
  in different categories do not collide. This makes the constant's paths longer
  due to the addition of category-specific module.

  In specifications where error names are unique on module-level, e.g., when
  there is a single category only, the category-specific module in constants'
  paths have no practical function and only make the paths longer.

  When `flat_kinds` is enabled error kind constants are placed directly under
  the `kinds` submodule, e.g. `kinds::ERR`. Error names must be unique on
  module-level.

### Changed

- **(breaking)** error kind constants are now placed within a category-specific
  sub-module. In the following example the error constant path was previously
  `kinds::ERR` and now it is `kinds::general::ERR` (the name of the implicit
  category is `General`):

  ```yaml
  ---
  errors:
    - Err
  ```

  To preserve the old behavior use the new module-level attribute `flat_kinds`:

  ```yaml
  ---
  module:
    flat_kinds: true
  errors:
    - Err
  ```

## [0.0.13], [b-0.0.13], [c-0.0.13] - 2024-03-23

A breaking change to prepare for multiple _tighterror_ modules in a single
specification file.

### Changed

- move module-specific attributes from `[tighterror]` to `[module]` section
- remove `mod_doc` attribute and use `doc` instead
- rename `[tighterror]` section to `[main]`

## [0.0.12], [b-0.0.12], [c-0.0.12] - 2024-03-22

A breaking change to clean the interface traits.

### Changed

- rename `TightErrorCategory::ReprType` to `TightErrorCategory::R`
- rename `TightErrorKind::ReprType` to `TightErrorKind::R`
- rename `TightErrorKind::CategoryType` to `TightErrorKind::Category`
- rename `TightError::ReprType` to `TightError::R`
- rename `TightError::CategoryType` to `TightError::Category`
- rename `TightError::KindType` to `TightError::Kind`
- cleanup documentation

## [0.0.11], [b-0.0.11], [c-0.0.11] - 2024-03-16

Finally, some sufficient documentation.

### Changed

- renamed `MainSpec` to `ModuleSpec` in preparation for supporting
  multiple _tighterror_ modules in a single specification file

### Added

- add `no_std` module spec attribute. This enables code generation for Rust
  `no_std` crates. At this stage this flag implicitly disables the `error_trait`
  flag, because `std::error::Error` trait isn't available in `core`,
  and transitively in `no_std`. Moreover, this flag skips generation of
  some unit tests that require `std`.

- add sufficient framework documentation in all crates, both for docs.rs and
  in README files.

## [0.0.10], [b-0.0.10], [c-0.0.10] - 2024-03-09

More breaking cleanups on the way to stability and documentation.

### Changed

- rename `cat_doc` keyword to `err_cat_doc` in main specification section
- rename `err_into_result` to `result_from_err` in main specification section
- rename `err_kind_into_result` to `result_from_err_kind` in main specification
  section

## [0.0.9], [b-0.0.9], [c-0.0.9] - 2024-03-01

Another breaking change on the way to more stable documented release.

### Changed

- put Category bits before Variant bits. This affects the numeric value
  of all defined errors. However, except for a diff in the output module it
  shouldn't be noticed otherwise.

- rename Destination to Output. This is a breaking change that affects the
  public API, `cargo-tighterror` arguments, and specification file syntax.
  `CodegenOptions::dst` is renamed to `CodegenOptions::output`. The `-d, --dst`
  argument is renamed to `-o, --output`. The `dst` specification file keyword
  is renamed to `output`.

## [0.0.8], [b-0.0.8], [c-0.0.8] - 2024-02-09

This release is a big breaking change. The interfaces of _tighterror_ types are
revised.

### Added

- add _update mode_ in which destination file ins't overwritten if the new
  to-be-written data equals the existing one. This avoids updating destination
  file's modification time, and transitively recompilation of a user crate.

### Changed

- rename `error-kind`, i.e., the unique ID of an error in a category,
  to `error-variant`
- rename `ErrorCode` to `ErrorKind`
- update the public interfaces to have less associated constants

## [0.0.7], [b-0.0.7], [c-0.0.7] - 2024-02-02

### Added

- implement the TOML specification file parser

### Changed

- stop using `__` in global statics to prevent `non_upper_case_globals`
  warning in rust-analyzer

## [0.0.6], [b-0.0.6], [c-0.0.6] - 2024-01-06

This release cleans up dead code and introduces a bug fix.

### Fixed

- fix `cargo-tighterror` to properly conform to cargo plugin specification

### Removed

- remove the `lint` feature. It was planned initially. However, its necessity
  isn't clear at this moment.

## [0.0.5], [b-0.0.5], [c-0.0.5] - 2024-01-05

This release makes `tighterror` self-hosted in `tighterror-build`.

### Added

- implement `PartialEq` for the `Error` struct
- explicitly forbid `unsafe` code in all crates

### Changed

- update the `errors` module in `tighterror-build` to use the `tighterror`
  framework itself
- implement negative compilation tests using [compiletest-rs] instead of
  `compile_fail` doc-tests

[compiletest-rs]: https://crates.io/crates/compiletest_rs

## [0.0.4], [b-0.0.4], [c-0.0.4] - 2023-12-30

This is a small incremental release on the way to self-hosted `tighterror`.

### Added

- add support for a custom name for `Error`, `ErrorCategory` and `ErrorCode`
  structs

### Fixed

- check for invalid characters in identifiers; disallow whitespace

## [0.0.3], [b-0.0.3], [c-0.0.3] - 2023-12-22

This is a small incremental release bringing `tighterror` closer to the first
milestone of being self-hosted in its inner crates.

### Added

- add `From<ErrorCode> for Error`
- add an auto-generated unit-test
- add a new argument `-t/--test` to `cargo-tighterror` to include the unit-test
  in the generated code
- add `err_into_result` setting to enable generation of `From<Error> for Result<T, Error>`
- add `err_code_into_result` setting to enable generation of `From<ErrorCode> for Result<T, Error>`

### Changed

- enhance the Yaml parser unit test
- enhance `CodegenOptions` documentation
- `Display for ErrorCode` now shows the error name. The content of `display`
  attribute is used in `Display for Error`
- update documentation accordingly

## [0.0.2], [b-0.0.2], [c-0.0.2] - 2023-12-09

This is the initial development release with basic implementation. Its goal is
to create a basis for the following incremental updates.

The tagging scheme that will be maintained in the project is as follows:

- `vX.Y.Z` - tracks the changes in the main `tighterror` package
- `b-X.Y.Z` - tracks the changes in the `tighterror-build` package
- `c-X.Y.Z` - tracks the changes in the `cargo-tighterror` package

## [0.0.1] - 2023-10-27

- crates.io placeholder

[0.0.1]: https://github.com/r-bk/tighterror/releases/tag/v0.0.1
[0.0.2]: https://github.com/r-bk/tighterror/releases/tag/v0.0.2
[b-0.0.2]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.2
[c-0.0.2]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.2
[0.0.3]: https://github.com/r-bk/tighterror/releases/tag/v0.0.3
[b-0.0.3]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.3
[c-0.0.3]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.3
[0.0.4]: https://github.com/r-bk/tighterror/releases/tag/v0.0.4
[b-0.0.4]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.4
[c-0.0.4]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.4
[0.0.5]: https://github.com/r-bk/tighterror/releases/tag/v0.0.5
[b-0.0.5]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.5
[c-0.0.5]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.5
[0.0.6]: https://github.com/r-bk/tighterror/releases/tag/v0.0.6
[b-0.0.6]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.6
[c-0.0.6]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.6
[0.0.7]: https://github.com/r-bk/tighterror/releases/tag/v0.0.7
[b-0.0.7]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.7
[c-0.0.7]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.7
[0.0.8]: https://github.com/r-bk/tighterror/releases/tag/v0.0.8
[b-0.0.8]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.8
[c-0.0.8]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.8
[0.0.9]: https://github.com/r-bk/tighterror/releases/tag/v0.0.9
[b-0.0.9]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.9
[c-0.0.9]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.9
[0.0.10]: https://github.com/r-bk/tighterror/releases/tag/v0.0.10
[b-0.0.10]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.10
[c-0.0.10]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.10
[0.0.11]: https://github.com/r-bk/tighterror/releases/tag/v0.0.11
[b-0.0.11]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.11
[c-0.0.11]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.11
[0.0.12]: https://github.com/r-bk/tighterror/releases/tag/v0.0.12
[b-0.0.12]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.12
[c-0.0.12]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.12
[0.0.13]: https://github.com/r-bk/tighterror/releases/tag/v0.0.13
[b-0.0.13]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.13
[c-0.0.13]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.13
[0.0.14]: https://github.com/r-bk/tighterror/releases/tag/v0.0.14
[b-0.0.14]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.14
[c-0.0.14]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.14
[0.0.15]: https://github.com/r-bk/tighterror/releases/tag/v0.0.15
[b-0.0.15]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.15
[c-0.0.15]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.15
[0.0.16]: https://github.com/r-bk/tighterror/releases/tag/v0.0.16
[b-0.0.16]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.16
[c-0.0.16]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.16
[0.0.17]: https://github.com/r-bk/tighterror/releases/tag/v0.0.17
[b-0.0.17]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.17
[c-0.0.17]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.17
[0.0.18]: https://github.com/r-bk/tighterror/releases/tag/v0.0.18
[b-0.0.18]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.18
[c-0.0.18]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.18
[0.0.19]: https://github.com/r-bk/tighterror/releases/tag/v0.0.19
[b-0.0.19]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.19
[c-0.0.19]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.19
[0.0.20]: https://github.com/r-bk/tighterror/releases/tag/v0.0.20
[b-0.0.20]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.20
[c-0.0.20]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.20
[0.0.21]: https://github.com/r-bk/tighterror/releases/tag/v0.0.21
[b-0.0.21]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.21
[c-0.0.21]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.21
[0.0.22]: https://github.com/r-bk/tighterror/releases/tag/v0.0.22
[b-0.0.22]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.22
[c-0.0.22]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.22
[0.0.23]: https://github.com/r-bk/tighterror/releases/tag/v0.0.23
[b-0.0.23]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.23
[c-0.0.23]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.23
[0.0.24]: https://github.com/r-bk/tighterror/releases/tag/v0.0.24
[b-0.0.24]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.24
[c-0.0.24]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.24
[0.0.25]: https://github.com/r-bk/tighterror/releases/tag/v0.0.25
[b-0.0.25]: https://github.com/r-bk/tighterror/releases/tag/b-0.0.25
[c-0.0.25]: https://github.com/r-bk/tighterror/releases/tag/c-0.0.25
[0.1.0]: https://github.com/r-bk/tighterror/releases/tag/v0.1.0
[b-0.1.0]: https://github.com/r-bk/tighterror/releases/tag/b-0.1.0
[c-0.1.0]: https://github.com/r-bk/tighterror/releases/tag/c-0.1.0
[0.1.1]: https://github.com/r-bk/tighterror/releases/tag/v0.1.1
[b-0.1.1]: https://github.com/r-bk/tighterror/releases/tag/b-0.1.1
[c-0.1.1]: https://github.com/r-bk/tighterror/releases/tag/c-0.1.1
[0.1.2]: https://github.com/r-bk/tighterror/releases/tag/v0.1.2
[b-0.1.2]: https://github.com/r-bk/tighterror/releases/tag/b-0.1.2
[c-0.1.2]: https://github.com/r-bk/tighterror/releases/tag/c-0.1.2
[0.1.3]: https://github.com/r-bk/tighterror/releases/tag/v0.1.3
[b-0.1.3]: https://github.com/r-bk/tighterror/releases/tag/b-0.1.3
[c-0.1.3]: https://github.com/r-bk/tighterror/releases/tag/c-0.1.3
