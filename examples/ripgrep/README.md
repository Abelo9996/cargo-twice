# Reproduce ripgrep’s cfg-if change

Between ripgrep 13.0.0 and 14.0.0, the Linux workspace went from two versions of cfg-if to one when all Cargo features were enabled. With default features there was no change in duplicate status. Cargo metadata describes dependency resolution. It does not prove a package was compiled or quantify build time.

| Scope on x86_64-unknown-linux-gnu | 13.0.0 → 14.0.0 | Captured output |
| --- | --- | --- |
| All features | cfg-if 0.1.10 and 1.0.0 → 1.0.0 | [All features](result.txt) |
| Default features | No changes to duplicate versions | [Default features](default-result.txt) |

The older cfg-if path goes through grep-searcher, encoding_rs and packed_simd_2. Inspect both version paths in the [interactive report](https://abelo9996.github.io/cargo-twice/ripgrep.html). The [before](before.json) and [after](after.json) files retain the package identities, workspace roots and resolved edges that the CLI uses. The numeric IDs are local to each snapshot.

To reproduce the captures, check out [13.0.0](https://github.com/BurntSushi/ripgrep/tree/af6b6c543b224d348a8876f0c06245d9ea7929c5) and [14.0.0](https://github.com/BurntSushi/ripgrep/tree/93429d0f85bf86ad5947b10f57e3ad864c60867a) into separate folders. Run the following commands from this repository, substituting your checkout paths.

```sh
python3 examples/ripgrep/capture.py path/to/13 path/to/14 captures --all-features
cargo twice captures/before.json captures/after.json
```

Omit `--all-features` to repeat the default-feature control. The [capture workflow](../../.github/workflows/ripgrep.yml) pins both commits and compares fresh graphs with the committed files. [Original capture](https://github.com/Abelo9996/cargo-twice/actions/runs/48722260438) · [Cargo version](cargo-version.txt)
