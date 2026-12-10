# cargo-twins

**Who brought the second copy?** Compare two Cargo dependency graphs and follow each version back to the workspace member that pulled it in.

[Explore the dependency comparison](https://abelo9996.github.io/cargo-twins/) · [See the two manifests](examples/)

[![The dependency comparison traces itoa 0.4.8 through serde_json alongside the direct itoa 1.0.15 dependency.](docs/preview.png)](https://abelo9996.github.io/cargo-twins/)

Adding an older JSON serializer to the example brings in a second version of `itoa`. The report shows both routes.

```text
receipt 0.1.0 → itoa 1.0.15
receipt 0.1.0 → serde_json 1.0.64 → itoa 0.4.8
```

[See how the duplicate was resolved](https://abelo9996.github.io/cargo-twins/resolved.html). Updating the example’s `serde_json` from 1.0.64 to 1.0.81 lets it share the direct `itoa 1.0.15` dependency. The two old routes collapse to one version. [Reproduce the update from the locked manifests](examples/unified/README.md).

## Try the example

With Rust and Cargo installed, run:

```sh
cargo install --locked --git https://github.com/Abelo9996/cargo-twins
cargo twins --demo --html twins.html
```

Open `twins.html` locally. Expand either version to trace its dependencies. The report is a standalone file you can attach to a review.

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

## Reading a result

**Introduced** means a crate now has multiple reachable versions. **Resolved** means it previously had several and now has at most one. **Changed** means it has multiple versions in both snapshots but their version sets differ. A version upgrade on its own produces no entry.

Each route is one shortest path from any workspace member, using the dependency edges in Cargo's resolved graph. Same-version copies from different sources are grouped together. The counts describe the captured resolution, including enabled edge kinds. They do not measure compilation time, binary size, or copies linked into a particular binary.

## Reproduce and contribute

Run `cargo test` from this repo. Run `python3 examples/rebuild.py /tmp/twins-example --locked` to rebuild the two snapshots, then compare them with `cargo twins /tmp/twins-example/before.json /tmp/twins-example/after.json`. The snapshots omit machine-specific paths. CI checks the reported routes against the real Cargo resolution.

A useful contribution is a small pair of snapshots where a route or classification surprised you. Include the expected result and the Cargo options you used. [The resolved example](examples/unified/README.md) shows the evidence to include.
