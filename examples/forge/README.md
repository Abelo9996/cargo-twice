# Compare two revisions of a Rust workspace

[Forge PR #56](https://github.com/ferrosadb/forge/pull/56) updated the dependencies of a multi-crate CLI. To see which workspace member brought in each version of `rand`, compare the Cargo resolutions on either side of the change. Install cargo-twins from the [project README](../../README.md#try-the-example) first.

[Open the measured comparison at rand](https://abelo9996.github.io/cargo-twins/forge.html#rand). Using cargo 1.100.1 (3acc79c0c 2026-11-05), the two before paths came from `forge-tasks → scylla → rand 0.8.6` and `forge-dsm-analyze → rand 0.9.4`. After the update, `forge-dsm-analyze → rand 0.10.4` remained. [Download the original hosted captures and report](https://github.com/Abelo9996/cargo-twins/actions/runs/48443433275).

From a temporary working directory, run:

```sh
git clone https://github.com/ferrosadb/forge.git
git -C forge checkout --detach a90a17daebc82c88fb45e773fc72c4e977387ddb
cargo metadata --locked --format-version 1 --manifest-path forge/Cargo.toml > before.json
git -C forge checkout --detach 9273431ec5f8bae254baa7c3612dbded8d84fc8b
cargo metadata --locked --format-version 1 --manifest-path forge/Cargo.toml > after.json
cargo twins before.json after.json --html forge.html
```

Open `forge.html` and find **rand**. Each version shows one shortest route from any workspace member. Cargo's default unfiltered resolution can include development and platform-specific dependencies. For an independent check, run `cargo tree --locked --workspace --target all --invert rand@VERSION` inside the matching checkout with the version from the report.

### Review the Linux target

[Open the Linux result at rand](https://abelo9996.github.io/cargo-twins/forge-linux.html#rand). With Cargo 1.100.1 and default features, 10 crate names changed duplicate status or versions on Linux, compared with 21 across all targets. The two old rand paths and the surviving 0.10.4 path are identical in both captures. Crates with `windows` names account for 9 of the 11 names absent from the Linux comparison. [Inspect the four original metadata files](https://github.com/Abelo9996/cargo-twins/actions/runs/48447725263).

To review a Linux build, add `--filter-platform x86_64-unknown-linux-gnu` to **both** metadata commands above. Keep the locked revisions, Cargo version and default features the same. Compare the resulting snapshots with the same `cargo twins` command. For an independent view of the older path, run this from the before checkout:

```sh
cargo tree --locked --workspace --target x86_64-unknown-linux-gnu --invert rand@0.8.6
```

The hosted artifact keeps the Linux snapshots, text and report under `linux/`. Its top level holds the original all-target comparison.

The [hosted comparison](https://github.com/Abelo9996/cargo-twins/actions/workflows/forge-example.yml) saves both metadata captures, the Cargo version, the text output and the standalone HTML. For a follow-up, share two pinned revisions and the name of the dependency you investigated.
