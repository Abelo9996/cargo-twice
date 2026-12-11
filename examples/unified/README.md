# Resolve the duplicate itoa dependency

The receipt workspace depends directly on `itoa 1.0.15`. With `serde_json 1.0.64`, Cargo also resolves `itoa 0.4.8`. Updating only the serializer requirement to `=1.0.81` lets both dependencies use `itoa 1.0.15`.

| Captured workspace | Routes shown for itoa |
| --- | --- |
| [Before](../after/Cargo.toml) | receipt → itoa 1.0.15 · receipt → serde_json 1.0.64 → itoa 0.4.8 |
| [After](Cargo.toml) | receipt → itoa 1.0.15 |

The report shows one shortest route per version. Use `cargo tree` below to see that the serializer still depends on the surviving version.

From the repository root, with cargo-twice installed, run:

```sh
cargo metadata --locked --format-version 1 --manifest-path examples/after/Cargo.toml > before-update.json
cargo metadata --locked --format-version 1 --manifest-path examples/unified/Cargo.toml > after-update.json
cargo twice before-update.json after-update.json --html resolution.html --check
cargo tree --locked --manifest-path examples/unified/Cargo.toml --invert itoa
```

The comparison prints `resolved  itoa  (2 → 1 versions)` and exits 0. [Open the generated report](https://abelo9996.github.io/cargo-twice/resolved.html) to expand the old and surviving paths. To contribute another case, share both manifests, lockfiles and the flags used for both captures.
