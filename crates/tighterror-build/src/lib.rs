//! *tighterror-build* generates the Rust code of the [tighterror] framework
//! from a specification file written in [KDL](https://kdl.dev).
//!
//! A project that uses *tighterror* needs this library only at build time,
//! as a build-dependency, unless it implements a tool similar to
//! [cargo-tighterror].
//!
//! *tighterror-build* itself uses the framework. Its [errors] module shows
//! what the generated code looks like.
//!
//! # Build Script
//!
//! The recommended way to use the library is a [build script]. It keeps the
//! specification file as the only source: the code is generated again when
//! the specification or *tighterror-build* changes, so it never goes stale,
//! and nothing generated is kept in the source tree.
//!
//! Add the two crates to a project that has `tighterror.kdl` in its root
//! directory:
//!
//! ```shell
//! cargo add tighterror
//! cargo add --build tighterror-build
//! ```
//!
//! Generate the code in its build script:
//!
//! ```no_run
//! // build.rs
//! fn main() -> Result<(), tighterror_build::errors::TbError> {
//!     tighterror_build::build()
//! }
//! ```
//!
//! [build] writes the code of every module of the specification to a file
//! of its own under `OUT_DIR`, and [`tighterror::include_errors`] includes it
//! in a module of the project, e.g., in `lib.rs` or `main.rs`:
//!
//! ```text
//! /// Crate errors.
//! pub mod errors {
//!     tighterror::include_errors!(errors);
//! }
//! ```
//!
//! See [BuildOptions] for the options, and for what [build] does besides
//! writing the code.
//!
//! # Checked-in Code
//!
//! [CodegenOptions] writes the code into the source tree instead, as
//! [cargo-tighterror] does. The generated code can then be reviewed and kept
//! under source control, at the cost of generating it again whenever the
//! specification or *tighterror-build* changes.
//!
//! # Specification File Reference
//!
//! The specification file is written in [KDL](https://kdl.dev) 2.0.
//!
//! ## Filename
//!
//! When the specification file path isn't given, *tighterror-build* looks for
//! `tighterror.kdl` in the current working directory. A custom path must have
//! the `.kdl` extension.
//!
//! ## Structure
//!
//! A specification holds one or more `module` nodes. A module holds one or
//! more `category` nodes, and a category holds one or more `error` nodes,
//! unless it [wraps][wrapped-errors] the errors of another crate or holds
//! the [I/O errors](#io-errors). An error of a category with a
//! [category type](#category-types) may hold `field` nodes. Each of them
//! takes its name as its single argument.
//!
//! ```kdl
//! spec {
//!     output "src/errors.rs"
//! }
//!
//! module errors {
//!     spec { doc "Crate errors." }
//!     category Parser {
//!         spec { doc "Parser errors." }
//!         error BAD_TOKEN display="Decoded an invalid token."
//!         error QUEUE_FULL
//!     }
//!     category Io {
//!         error FILE_NOT_FOUND {
//!             spec {
//!                 display "File not found."
//!                 doc-from-display #true
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! The settings of a node go in its `spec` child node, one `key value` per
//! line, or several on one line separated by `;`. The `spec` node comes
//! first, at most once, and lists a setting at most once. The root `spec`
//! node comes before the modules.
//!
//! An error may also give its `display` and its `num` on its own line,
//! as `display="..."` and `num=3`, and a category its `num`. When its
//! `spec` gives one too, the `spec` one wins.
//!
//! Unknown nodes and settings, and values of the wrong type, are rejected
//! with the file, line and column of the offending node.
//!
//! ## Names
//!
//! | Node       | Case             | Becomes                                  |
//! |------------|------------------|------------------------------------------|
//! | `module`   | lower_snake_case | a module, see below                      |
//! | `category` | UpperCamelCase   | a constant, e.g. `category::PARSER`      |
//! | `error`    | UPPER_SNAKE_CASE | a constant, e.g. `kind::BAD_TOKEN`       |
//! | `field`    | lower_snake_case | a field of a category type, e.g. `token` |
//!
//! When the output holds several modules, each one is a module block, e.g.
//! `pub mod errors { ... }`. In [*separate files* mode][separate-files]
//! the module name is the file name instead.
//!
//! Module names are unique in the file, and category names in their module.
//! Error names are unique in their module, or in their category when the
//! module sets `flat-kinds #false`.
//!
//! In a category with a [category type](#category-types), an error is also
//! a variant in UpperCamelCase, e.g. `BadToken`. The variant names are
//! unique in the category, and are not Rust keywords. Field names are
//! unique in their error, and are not Rust keywords either.
//!
//! ## Root Settings
//!
//! | Setting  | Type   | Default  | Description                            |
//! |----------|--------|----------|----------------------------------------|
//! | `output` | string | `stdout` | Output path, see below.                |
//! | `no-std` | bool   | `#false` | Generate code for `no_std`.            |
//!
//! `output` is an absolute path, a path relative to the specification file,
//! or `-` for `stdout`. When it is an existing directory, the code goes to
//! `tighterror.rs` under it, or to one file per module in
//! [*separate files* mode][separate-files]. The `-o, --output` argument of
//! *cargo-tighterror* overrides it, and a [build script](#build-script)
//! ignores it.
//!
//! `no-std` turns off the unit tests that need `std`, and rejects a category
//! of [I/O errors](#io-errors).
//!
//! ## Module Settings
//!
//! | Setting                | Type    | Default         | Description                                         |
//! |------------------------|---------|-----------------|-----------------------------------------------------|
//! | `doc`                  | string  | none            | Doc comment of the module.                          |
//! | `err-name`             | string  | `Error`         | Name of the [Error] struct.                         |
//! | `err-kind-name`        | string  | `ErrorKind`     | Name of the [Kind] struct.                          |
//! | `err-cat-name`         | string  | `ErrorCategory` | Name of the [Category] struct.                      |
//! | `err-doc`              | string  | see below       | Doc comment of the [Error] struct.                  |
//! | `err-kind-doc`         | string  | see below       | Doc comment of the [Kind] struct.                   |
//! | `err-cat-doc`          | string  | see below       | Doc comment of the [Category] struct.               |
//! | `error-trait`          | bool    | `#true`         | Implement `core::error::Error` for the error type.  |
//! | `result-from-err`      | bool    | `#true`         | Implement `From<Error> for Result<T, Error>`.       |
//! | `result-from-err-kind` | bool    | `#true`         | Implement `From<ErrorKind> for Result<T, Error>`.   |
//! | `flat-kinds`           | bool    | `#true`         | Put all error kinds of the module in one namespace. |
//! | `repr`                 | string  | see below       | Underlying type of the [Kind] struct.               |
//! | `variant-bits`         | integer | see below       | Number of variant bits of the [Kind] struct.        |
//! | `explicit-layout`      | bool    | `#false`        | Require `repr`, `variant-bits` and every `num`.     |
//! | `doc-from-display`     | bool    | `#false`        | Default for the errors of the module.               |
//! | `category-type`        | bool    | `#false`        | Default for the categories of the module.           |
//!
//! A [build script](#build-script) leaves the module `doc` out, because
//! `include!` doesn't accept it. The documentation of the module goes on the
//! `mod` item that includes it instead.
//!
//! The struct names are UpperCamelCase. The default struct docs name the
//! struct and point at the `kind` or `category` module.
//!
//! `repr` is `u8`, `u16`, `u32` or `u64`. By default it is the smallest of
//! them that holds the error kinds of the module. A set type keeps the type
//! of `value()` and `from_value()` as the module gains errors, and the
//! generation fails when the kinds need more bits than it has. When the
//! [wrapped][wrapped-errors] kinds make them too wide, the compilation
//! fails instead.
//!
//! `variant-bits` is from 1 to 64. By default the variant bits are the ones
//! that the largest error number needs, so a new error may widen them, which
//! moves the kinds of every category but the one numbered 0 (see [Layout]).
//! Set bits stay as the module gains errors, and the generation fails when
//! an error number needs more than them. When the [wrapped][wrapped-errors]
//! kinds need more, the compilation fails instead.
//!
//! `explicit-layout` makes the specification spell out the [Layout] of the
//! error kinds. The generation then fails unless the module sets `repr` and
//! `variant-bits`, and every category and error sets its `num`. So an error
//! added without a number stops the generation rather than move the others:
//!
//! ```kdl
//! module errors {
//!     spec { explicit-layout #true; repr u16; variant-bits 8 }
//!     category Parser num=0 {
//!         error BAD_TOKEN num=1
//!         error QUEUE_FULL num=3
//!     }
//! }
//! ```
//!
//! The setting doesn't compare the specification with an earlier one, so it
//! accepts a changed number, and a new error with the number of a removed one
//! (see [numbers]). A category that [wraps][wrapped-errors] sets its `num`
//! too, while the values of the wrapped kinds follow their own module. A
//! category of [I/O errors](#io-errors) sets its `num` too, and its errors
//! have fixed numbers.
//!
//! With `flat-kinds`, the error kinds are `kind::NAME`, so their names are
//! unique in the module. With `flat-kinds #false` they move to a module per
//! category, e.g. `kind::parser::NAME`, and their names need to be unique in
//! the category only.
//!
//! ## Category Settings
//!
//! | Setting            | Type         | Default       | Description                             |
//! |--------------------|--------------|---------------|-----------------------------------------|
//! | `doc`              | string       | none          | Doc comment of the category constant.   |
//! | `doc-from-display` | bool         | `#false`      | Default for the errors of the category. |
//! | `category-type`    | bool or name | `#false`      | Generate a category type, see below.    |
//! | `wrap-error-type`  | string       | none          | Path of the wrapped [Error] struct.     |
//! | `wrap-kind-type`   | string       | none          | Path of the wrapped [Kind] struct.      |
//! | `io-error`         | bool         | `#false`      | Hold the I/O errors, see below.         |
//! | `num`              | integer      | see [numbers] | Number of the category.                 |
//! | `deprecated`       | string       | none          | [Deprecate](#deprecation) the category. |
//!
//! A category that sets `wrap-error-type` and `wrap-kind-type`
//! [wraps][wrapped-errors] the errors of another crate. It sets both, holds
//! no errors, sets neither `doc-from-display` nor `category-type`, and is
//! not the only category of its module. The paths resolve in the module
//! that holds the generated code, e.g. `text::errors::Error` for a
//! dependency `text`.
//!
//! ### Category Types
//!
//! `category-type` generates a [category type][category-types] for the
//! category: an enum with a variant per error. With `#true` the enum takes
//! the name of the category followed by `Error`, e.g. `ParserError` for
//! `Parser`. A name in UpperCamelCase instead, e.g. `category-type
//! TokenError`, names it `TokenError`:
//!
//! ```kdl
//! module errors {
//!     category Parser {
//!         spec { category-type #true }
//!         error BAD_TOKEN display="Decoded an invalid token."
//!         error QUEUE_FULL
//!     }
//! }
//! ```
//!
//! The setting of a category wins over the module's, which applies to
//! every category that neither wraps the errors of another crate nor holds
//! the [I/O errors](#io-errors). The name differs from the names of the
//! module's [Error], [Kind] and [Category] structs, and from those of its
//! other category types.
//!
//! The `error-trait` module setting applies to the category types too.
//! `result-from-err` and `result-from-err-kind` don't: a category type
//! always converts into `Result<T, ParserError>` and `Result<T, Error>`.
//!
//! ### Fields
//!
//! An error of a category with a category type holds its fields as `field`
//! nodes after its `spec` node, and its variant carries them. The `format`
//! [error setting](#error-settings) is then the `Display` text of the
//! variant, with the fields:
//!
//! ```kdl
//! category Parser {
//!     spec { category-type #true }
//!     error BAD_TOKEN display="Decoded an invalid token." {
//!         spec { format "invalid token {token:?} at offset {offset}" }
//!         field token type="&'a str" {
//!             spec { doc "The invalid token." }
//!         }
//!         field offset type=usize {
//!             spec { doc "The offset of the token in the input." }
//!         }
//!     }
//! }
//! ```
//!
//! | Setting | Type   | Default  | Description                                 |
//! |---------|--------|----------|---------------------------------------------|
//! | `type`  | string | required | Rust type of the field, on the node's line. |
//! | `doc`   | string | none     | Doc comment of the field, in its `spec`.    |
//!
//! The type of a field resolves in the module that holds the generated
//! code. It implements `Debug`, which the category type derives, and has a
//! size known at compile time, so `str` or `[u8]` alone are rejected.
//!
//! A lifetime in the type of a field is `'static` or a single lowercase
//! letter, e.g. `&'a str`, and a reference names it, so `&str` is rejected.
//! The letters become the lifetime parameters of the category type, in
//! alphabetical order, e.g. `ParserError<'a>`. A function pointer or a
//! closure may leave out the lifetimes of its own arguments, as in
//! `fn(&str) -> bool`.
//!
//! `format` names the fields as the inline arguments of `format!` do, e.g.
//! `{offset}` or `{token:?}`, and takes `{{` and `}}` for braces. A placeholder
//! that names no field, a positional one such as `{}`, and a `format`
//! without fields are rejected. A variant without a `format` shows the
//! `display` of its error, and so does the [Error] that it converts into,
//! which keeps the error kind alone.
//!
//! A variant with a `format` writes its text as it is, without the width
//! and the fill that the caller asks for, e.g. `{:>20}`. A variant without
//! one pads its `display` as the error kinds do.
//!
//! ### I/O Errors
//!
//! With `io-error #true` a category holds an error for every stable
//! [`std::io::ErrorKind`], named in UPPER_SNAKE_CASE, e.g. `NOT_FOUND`, and
//! the module's [Error] [converts][io-errors] from `std::io::Error`:
//!
//! ```kdl
//! module errors {
//!     category Io {
//!         spec { io-error #true }
//!     }
//! }
//! ```
//!
//! Every error has a `display`, the text of its std kind, and a fixed
//! number, from 1 to 39. A version of *tighterror-build* that adds a kind,
//! once std has stabilized it, gives it the next number, and never changes
//! the others.
//!
//! The category holds no errors of its own, and sets none of
//! `doc-from-display`, `category-type`, `wrap-error-type` and
//! `wrap-kind-type`. A module has one such category at most, and none when
//! the root sets `no-std`.
//!
//! With `flat-kinds` no other category of the module may have an error of
//! one of these names. Rename that error, or set `flat-kinds #false`.
//!
//! ## Error Settings
//!
//! | Setting            | Type    | Default       | Description                                         |
//! |--------------------|---------|---------------|-----------------------------------------------------|
//! | `display`          | string  | the name      | The `Display` text of the error kind.               |
//! | `doc`              | string  | none          | Doc comment of the error kind constant.             |
//! | `doc-from-display` | bool    | `#false`      | Use a set `display` as the doc when `doc` is unset. |
//! | `format`           | string  | none          | The `Display` text of a variant with [fields].      |
//! | `num`              | integer | see [numbers] | Number of the error in its category.                |
//! | `deprecated`       | string  | none          | [Deprecate](#deprecation) the error.                |
//!
//! `doc-from-display` set on an error wins over its category, and a
//! category's wins over its module.
//!
//! ## Deprecation
//!
//! `deprecated` marks an error or a category with the [`deprecated`
//! attribute], so that the compiler warns the code that uses it, e.g. before
//! a release that removes it. Its value is a note, which the warning shows,
//! so let it say what to use instead. An optional `since` is the [semantic
//! version] that deprecates the item, which the docs show:
//!
//! ```kdl
//! module errors {
//!     category Net {
//!         error TIMEOUT
//!         error SLOW_HOST {
//!             spec { deprecated "use TIMEOUT instead" since="1.2.0" }
//!         }
//!     }
//!     category Proxy {
//!         spec { deprecated "proxies are not supported anymore" }
//!         error NO_PROXY
//!     }
//! }
//! ```
//!
//! ```text
//! warning: use of deprecated constant `errors::kind::SLOW_HOST`: use TIMEOUT instead
//! ```
//!
//! A deprecated error deprecates its `kind` constant, and its variant in a
//! [category type](#category-types). A deprecated category deprecates its
//! `category` constant, its category type and its errors. In a category that
//! [wraps][wrapped-errors] the errors of another crate only the `category`
//! constant is deprecated.
//!
//! An error in a deprecated category may have a `deprecated` of its own. It
//! replaces the note and the `since` of the category.
//!
//! Everything else stays the same: a deprecated error keeps its name, text and
//! number, and still converts into [Error].
//!
//! There is no setting for a whole module. To deprecate one, put the attribute
//! on the `mod` that includes its code:
//!
//! ```text
//! #[deprecated(note = "use net_errors instead")]
//! pub mod errors {
//!     tighterror::include_errors!(errors);
//! }
//! ```
//!
//! ## Numbers
//!
//! An error kind holds the number of its category and the number of its
//! error in the category (see [Layout]). By default the categories of a
//! module are numbered from 0 and the errors of a category from 1, in the
//! order of the file. A `num` sets the number of a category or an error,
//! and the ones after it follow it, as the discriminants of a Rust enum do:
//!
//! ```kdl
//! module errors {
//!     category Parser {
//!         error BAD_TOKEN
//!         error QUEUE_FULL num=3
//!         error EMPTY
//!     }
//!     category Io num=2 {
//!         error FILE_NOT_FOUND
//!     }
//! }
//! ```
//!
//! Here `BAD_TOKEN` is 1, `QUEUE_FULL` 3 and `EMPTY` 4 in `Parser`, the
//! category 0, and `FILE_NOT_FOUND` is 1 in `Io`, the category 2.
//!
//! Removing an error renumbers the errors after it, unless the next one sets
//! the number it had: if an error 2 stood before `QUEUE_FULL`, `num=3`
//! keeps `QUEUE_FULL` and `EMPTY` where they were.
//!
//! Never give a new error the number of a removed one, so that a value never
//! changes its meaning. Add it at the end of its category, with a `num` above
//! every number used so far. Without a `num` it takes the next number, even
//! if a removed error had it.
//!
//! All of this holds for categories too.
//!
//! A category number is from 0 to 65535 and unique in its module, and an
//! error number from 1 to 65535 and unique in its category.
//!
//! A number without a category or an error is a hole, which `from_value()`
//! rejects. The bits of the error kind follow the largest numbers, and the
//! generated tables of names and texts have an entry for every number up to
//! the largest, so holes take space.
//!
//! A module that sets `variant-bits` and keeps the numbers of its categories
//! and errors keeps the value of every error kind, which `value()` returns,
//! across versions of its crate. With `repr` set the type of the value stays
//! too. The `explicit-layout` [module setting](#module-settings) checks that
//! none of these settings is missing. A wrapped error kind keeps its value
//! when the wrapped module keeps its own.
//!
//! [Error]: tighterror::Error
//! [wrapped-errors]: tighterror#wrapped-errors
//! [category-types]: tighterror#category-types
//! [io-errors]: tighterror#io-errors
//! [`std::io::ErrorKind`]: std::io::ErrorKind
//! [semantic version]: https://semver.org
//! [`deprecated` attribute]: https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-deprecated-attribute
//! [fields]: #fields-1
//! [numbers]: #numbers
//! [Layout]: tighterror#layout-1
//! [separate-files]: CodegenOptions::separate_files
//! [Kind]: tighterror::Kind
//! [Category]: tighterror::Category
//! [cargo-tighterror]: https://crates.io/crates/cargo-tighterror
//! [build script]: https://doc.rust-lang.org/cargo/reference/build-scripts.html
//! [tighterror]: https://docs.rs/tighterror/latest/tighterror

#![deny(missing_docs)]
#![deny(warnings)]
#![forbid(unsafe_code)]

/// The default KDL specification file path.
pub const DEFAULT_SPEC_PATH_KDL: &str = "tighterror.kdl";

mod common;

mod coder;
pub use coder::*;

pub mod errors;

pub(crate) mod parser;
pub(crate) mod spec;
