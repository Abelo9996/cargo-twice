# cargo-twice

Rust dependency diff for Cargo. Compare 2 revisions and trace the parent that pulled in a second crate version. Run it locally or in CI.

<a href="https://abelo9996.github.io/cargo-twice/ripgrep.html">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/ripgrep-preview.png">
  <img src="docs/walkthrough.gif" alt="See which dependency path ripgrep removed" width="880">
</picture>
</a>

```sh
cargo install --locked --git https://github.com/Abelo9996/cargo-twice && cargo twice --ripgrep
```

ripgrep 13 → 14 resolved 2 cfg-if versions to 1 with all features enabled on Linux. The default-feature run showed zero duplicate changes. [Reproduce both results](examples/ripgrep/).

[Watch the walkthrough](https://abelo9996.github.io/cargo-twice/watch.html) · [Explore the interactive report](https://abelo9996.github.io/cargo-twice/ripgrep.html)

The CLI supports Linux, macOS and Windows.

## Compare your own change

Save the first snapshot outside the checkout before switching revisions. Use the same Cargo version, target and feature options for both captures.

```sh
cargo metadata --locked --format-version 1 > ../before.json
# Switch to the revision you want to review.
cargo metadata --locked --format-version 1 | cargo twice ../before.json - --html twice.html
```

Use `-` for either snapshot to read it from standard input. To compare two saved snapshots, pass both filenames.

Add `--check` to exit with status 1 when a crate goes from zero or one version to multiple versions. Status 0 means no newly duplicated crate names. Invalid input exits with status 2.

Add `--check-growth` to exit with status 1 when an already duplicated crate gains versions, such as going from two to three. Pass both flags to fail on either case.

[Follow rand from two versions to one in Forge](https://abelo9996.github.io/cargo-twice/forge.html#rand). The report traces the old 0.8.6 route through Scylla. [Rebuild both workspace snapshots](examples/forge/) from the pinned revisions.

## Limits

Counts are distinct crate versions reachable for the captured features and target. Build time and binary size require separate measurements. [How to read the paths and change types](docs/reading-results.md).

## Reproduce and contribute

Run `cargo test` from this repo. Run `python3 examples/rebuild.py /tmp/twice-example --locked` to rebuild the two snapshots, then compare them with `cargo twice /tmp/twice-example/before.json /tmp/twice-example/after.json`. The snapshots omit machine-specific paths. CI checks the reported routes against the real Cargo resolution.

A useful contribution is a small pair of snapshots where a route or classification surprised you. Include the expected result and the Cargo options you used. [The resolved example](examples/unified/README.md) shows the evidence to include.
