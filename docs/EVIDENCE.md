# Why compare Cargo dependency revisions?

Rust maintainers face this question whenever they review a dependency or lockfile update. Did the change introduce a second version of a crate, and which dependency requests it?

| Report | What the maintainer needed |
| --- | --- |
| [Rhythm, December 9, 2026](https://github.com/Hiyabye/Rhythm/issues/562) | Separate duplicates in the whole lockfile from duplicates on each shipping target before deciding what to change. |
| [ripr, December 9, 2026](https://github.com/EffortlessMetrics/ripr-swarm/issues/17933) | Identify the direct and transitive users of different sha2 versions and keep a second stack from returning. |
| [kernal-api, December 10, 2026](https://github.com/forge-ci/kernal-api/issues/716) | Follow the duplicates that remained after an earlier round of dependency updates. |

Cargo’s built-in `cargo tree -d` shows duplicates in one resolution. This tool compares two captures with the same settings and exits 1 with `--check` if a crate becomes duplicated. The before and after routes identify which parent to inspect. Update a compatible parent requirement and rerun the check. A [locked example](../examples/unified/README.md) shows a real serde_json version change that reunifies the graph. The tool does not edit Cargo.toml or guarantee a compatible update exists. [Cargo tree reference](https://doc.rust-lang.org/cargo/commands/cargo-tree.html)

These reports document demand for this capability. They do not establish adoption by the reporters.
