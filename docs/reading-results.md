# Reading the dependency diff

**Introduced** means a crate now has multiple reachable versions. **Resolved** means it previously had several and now has at most one. **Changed** means it has multiple versions in both snapshots but their version sets differ. A version upgrade on its own produces no entry.

Each route is one shortest path from any workspace member, using the dependency edges in Cargo's resolved graph. Same-version copies from different sources are grouped together. The counts describe the captured resolution, including enabled edge kinds. They do not measure compilation time, binary size, or copies linked into a particular binary.
