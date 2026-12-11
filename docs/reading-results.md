# Reading the dependency diff

**Introduced** means a crate now has multiple reachable versions. **Resolved** means it previously had several and now has at most one. **Changed** means it has multiple versions in both snapshots but their version sets differ. A version upgrade on its own produces no entry.

Each route is one shortest path from any workspace member, using the dependency edges in Cargo's resolved graph. Same-version copies from different sources are grouped together. The counts describe the captured resolution, including enabled edge kinds. They do not measure compilation time, binary size, or copies linked into a particular binary.


## Verify a version replacement with the same count

Compare the `bitflags` resolution in fd [v10.2.0](https://github.com/sharkdp/fd/tree/b19136871310b01500b4f09eadd7387b8476be47) and [v10.3.0](https://github.com/sharkdp/fd/tree/d38148f0aabdd073b4080cde770f679f3197b920). Use default features and the all-target resolution. The two snapshots each contain two reachable versions of `bitflags`. Version 1.3.2 remains, while 2.6.0 gives way to 2.9.1.

From a directory containing both pinned source trees, run:

```sh
cargo metadata --locked --format-version 1 --manifest-path fd-10.2.0/Cargo.toml > before.json
cargo metadata --locked --format-version 1 --manifest-path fd-10.3.0/Cargo.toml > after.json
cargo twice before.json after.json
```

The captured result used `cargo 1.100.1 (3acc79c0c 2026-11-05)`. The `bitflags` part of the output shows both version paths.

```text
changed  bitflags  (2 → 2 versions)
  removed version 2.6.0
  added version 2.9.1
  before  fd-find 10.2.0 → faccess 0.2.4 → bitflags 1.3.2
  before  fd-find 10.2.0 → nix 0.29.0 → bitflags 2.6.0
  after  fd-find 10.3.0 → faccess 0.2.4 → bitflags 1.3.2
  after  fd-find 10.3.0 → nix 0.30.1 → bitflags 2.9.1
```
