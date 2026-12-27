# torset Changelog

## [26.12.27] - 2026-12-27

### Fixed

  - An error message is shown once, instead of being repeated in front of its own cause.
  - torset no longer panics when its output is closed early, as in `torset ipset | head`. It exits with an error.
  - The example in the man page to run torset without root was missing `--input stdin`, so it read the default file.
  - `cargo make install` works when you have set `CARGO_TARGET_DIR`.

### Changed

  - All dependencies are updated. The generated sets are the same as before, but the help looks a bit different with the
    new version of _clap_, and torset now exits with code 2 instead of 1 when the arguments are missing.
  - `MicroDescriptor::publication` in the library is now a `Timestamp` from _jiff_ instead of a `DateTime<Utc>` from
    _chrono_, which is unmaintained (RUSTSEC-2026-0543).
  - The crate uses edition 2024, so it needs Rust 1.85 or later.

### Added

  - Documentation for the library.
  - The readme and the man page mention that the name of an ipset can be at most 27 characters.
