# Launch draft

## Show HN

**Show HN: Compare two Cargo graphs and trace the crate versions that changed**

I built this for Rust maintainers reviewing a dependency update. It traces repeated crate versions back to their parents and can fail CI when a new duplicate appears. It measures dependency resolution and leaves edits to Cargo.toml to the maintainer. Try the ripgrep comparison in your browser. [Open the comparison](https://abelo9996.github.io/cargo-twice/ripgrep.html)

## Finding

ripgrep’s 13.0.0 lockfile lists two cfg-if versions. On Linux, comparing 13.0.0 with 14.0.0 shows no duplicate-version changes with the default features. Enable all features on both revisions and the older cfg-if path through packed_simd_2 disappears. A lockfile count alone cannot tell a reviewer which feature set sees the change. [Methods and inputs](../examples/ripgrep/README.md)

## Communities

- Show HN accepts runnable projects. Its rule for authors is “Please don't ask friends to upvote or comment.” Link the working demo directly. [Show HN guidelines](https://news.ycombinator.com/showhn.html)
- r/rust allows relevant self-promotion and asks authors to “limit yourself to one such submission per week”. Share the feature-dependent result and the reproducer. [r/rust rules](https://www.reddit.com/r/rust/wiki/rules/)

## Directory submission

The Cargo plugins section of Awesome Rust fits the project. Its maintainers require adoption evidence such as 50 stars or 2,000 downloads. The current baseline falls below those thresholds. Keep the proposed change local until eligible. [Contribution rules](https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md) [Prepared README patch](awesome-list.patch)

## Timing

Abel chooses the date and posts personally. Leave at least two weeks between the two flagship launches, reserve the first six hours for replies, and respond to confirmed bugs with the fixing commit the same day. Recheck community rules and the live registry quickstart before posting. Record the launch link here, then review independent use after 30 days. If downloads are flat and outside issues and PRs total fewer than five, propose repositioning, merging, or archiving. [Impact record](IMPACT.md)
