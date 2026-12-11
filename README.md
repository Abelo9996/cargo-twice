# Rust dependency checker

Rust dependency checker for Cargo users. Compare 2 revisions, trace duplicate crate versions to their parents, and block new duplicates in CI. No API keys.

[![Two cfg-if versions in ripgrep 13 collapse to one in ripgrep 14 with all features enabled on Linux.](docs/ripgrep-preview.png)](https://abelo9996.github.io/cargo-twins/ripgrep.html)

```sh
cargo install --locked --git https://github.com/Abelo9996/cargo-twins && cargo twins --ripgrep
```

ripgrep 13 → 14 resolved 2 cfg-if versions to 1 with all features enabled on Linux. The default-feature run showed zero duplicate changes. [Reproduce both results](examples/ripgrep/).

The command installs from Git with Cargo and runs the bundled real snapshots. You can also [open the comparison in your browser](https://abelo9996.github.io/cargo-twins/ripgrep.html).

Supported platforms: Linux, macOS and Windows.

## Compare your own change

Save the first snapshot outside the checkout before switching revisions. Use the same Cargo version, target and feature options for both captures.

```sh
cargo metadata --locked --format-version 1 > ../before.json
# Switch to the revision you want to review.
cargo metadata --locked --format-version 1 > ../after.json
cargo twins ../before.json ../after.json --html twins.html
```

Add `--check` to exit with status 1 when a crate goes from zero or one version to multiple versions. Status 0 means no newly duplicated crate names. Invalid input exits with status 2.

[Follow rand from two versions to one in Forge](https://abelo9996.github.io/cargo-twins/forge.html#rand). The report traces the old 0.8.6 route through Scylla. [Rebuild both workspace snapshots](examples/forge/) from the pinned revisions.

## Limits

**Introduced** means a crate now has multiple reachable versions. **Resolved** means it previously had several and now has at most one. **Changed** means it has multiple versions in both snapshots but their version sets differ. A version upgrade on its own produces no entry.

Each route is one shortest path from any workspace member, using the dependency edges in Cargo's resolved graph. Same-version copies from different sources are grouped together. The counts describe the captured resolution, including enabled edge kinds. They do not measure compilation time, binary size, or copies linked into a particular binary.

## Reproduce and contribute

Run `cargo test` from this repo. Run `python3 examples/rebuild.py /tmp/twins-example --locked` to rebuild the two snapshots, then compare them with `cargo twins /tmp/twins-example/before.json /tmp/twins-example/after.json`. The snapshots omit machine-specific paths. CI checks the reported routes against the real Cargo resolution.

A useful contribution is a small pair of snapshots where a route or classification surprised you. Include the expected result and the Cargo options you used. [The resolved example](examples/unified/README.md) shows the evidence to include.
