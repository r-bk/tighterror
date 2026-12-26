# tighterror

[![crates.io][crates-badge]][crates-url]
[![docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]

**Compact error types for Rust, generated from a short list of your errors.**

List the errors of your crate in a [KDL] file:

```kdl
module errors {
    category Parser {
        error BAD_TOKEN display="The token is invalid."
        error UNEXPECTED_END display="The input ends too early."
    }
    category Net {
        error TIMEOUT
        error NO_ROUTE
    }
}
```

and use them as constants of a single small type:

```rust
use errors::{Error, category, kind};

fn parse(input: &str) -> Result<(), Error> {
    if input.is_empty() {
        return kind::UNEXPECTED_END.into();
    }
    Ok(())
}

fn handle(e: Error) {
    match e.kind() {
        // a single error
        kind::TIMEOUT => retry(),
        // a whole category
        _ if e.category() == category::NET => reconnect(),
        // any other error, e.g. "The input ends too early."
        _ => eprintln!("{e}"),
    }
}
```

## Why tighterror?

- **Small.** An `Error` is a single integer. One byte is enough for 4 categories
  of 63 errors each, and a `Result<(), Error>` is no larger than that.
- **Fast.** An `Error` never allocates memory, and matching a whole category is
  as cheap as matching a single error: both compare integers.
- **Little to write.** You keep a list of errors. The types, constants and
  conversions are generated.
- **Works without `std`.** The generated code can be used in `no_std` crates.

## Getting Started

1. Add the library, and the code generator as a build-dependency:

   ```shell
   cargo add tighterror
   cargo add --build tighterror-build
   ```

2. List your errors in `tighterror.kdl`, next to `Cargo.toml`.

3. Generate the code in `build.rs`:

   ```rust
   fn main() -> Result<(), tighterror_build::errors::TbError> {
       tighterror_build::build()
   }
   ```

4. Include it in `lib.rs` or `main.rs`:

   ```rust
   /// Crate errors.
   pub mod errors {
       tighterror::include_errors!(errors);
   }
   ```

To keep the generated code in the source tree instead, e.g. to review it, use
the cargo plugin [cargo-tighterror].

## More Features

| Feature                          | Use it to                                 |
|----------------------------------|-------------------------------------------|
| [Category types][category-types] | show which errors a function returns      |
| [Fields][fields]                 | add data to the errors of a category type |
| [Wrapped errors][wrapped-errors] | pass on another crate's tighterror errors |
| [I/O errors][io-errors]          | convert from `std::io::Error`             |
| [Numbers][numbers]               | remove errors without renumbering others  |
| [Deprecation][deprecation]       | warn users before you remove an error     |
| [Settings][settings]             | change names, docs and the integer type   |

## Documentation

- [tighterror]: the concepts and the generated code. Start here.
- [tighterror-build]: the reference of the specification file, and the options
  of the build script.
- [cargo-tighterror]: the cargo plugin.
- [Changelog](CHANGELOG.md)

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[KDL]: https://kdl.dev
[crates-badge]: https://img.shields.io/crates/v/tighterror.svg
[crates-url]: https://crates.io/crates/tighterror
[docs-badge]: https://img.shields.io/docsrs/tighterror
[docs-url]: https://docs.rs/tighterror/latest/tighterror
[ci-badge]: https://github.com/r-bk/tighterror/actions/workflows/ci.yml/badge.svg?branch=main
[ci-url]: https://github.com/r-bk/tighterror/actions/workflows/ci.yml?query=branch%3Amain
[tighterror]: https://docs.rs/tighterror/latest/tighterror
[tighterror-build]: https://docs.rs/tighterror-build/latest/tighterror_build
[cargo-tighterror]: https://crates.io/crates/cargo-tighterror
[category-types]: https://docs.rs/tighterror/latest/tighterror/#category-types
[fields]: https://docs.rs/tighterror/latest/tighterror/#fields-1
[wrapped-errors]: https://docs.rs/tighterror/latest/tighterror/#wrapped-errors
[io-errors]: https://docs.rs/tighterror/latest/tighterror/#io-errors
[numbers]: https://docs.rs/tighterror-build/latest/tighterror_build/#numbers
[deprecation]: https://docs.rs/tighterror-build/latest/tighterror_build/#deprecation
[settings]: https://docs.rs/tighterror-build/latest/tighterror_build/#module-settings
