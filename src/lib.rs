//! Compare reachable versions in two Cargo resolution graphs.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_members: Vec<String>,
    resolve: Option<Resolve>,
}
#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
}
#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}
#[derive(Deserialize)]
struct Node {
    id: String,
    dependencies: Vec<String>,
}

type Versions = BTreeMap<String, Vec<String>>;
type Witnesses = BTreeMap<String, String>;

struct Index {
    packages: BTreeMap<String, Package>,
    parents: BTreeMap<String, Option<String>>,
    witnesses: BTreeMap<String, Witnesses>,
}

impl Index {
    fn paths(&self, ids: Witnesses) -> Versions {
        let mut paths = Versions::new();
        for (version, id) in ids {
            let mut route = Vec::new();
            let mut current = Some(&id);
            while let Some(step) = current {
                let package = &self.packages[step];
                route.push(format!("{} {}", package.name, package.version));
                current = self.parents[step].as_ref();
            }
            route.reverse();
            paths.insert(version, route);
        }
        paths
    }
}

#[derive(Debug)]
pub struct Change {
    pub name: String,
    pub status: &'static str,
    pub before: Versions,
    pub after: Versions,
}

fn index(input: &[u8]) -> Result<Index, String> {
    let metadata: Metadata = serde_json::from_slice(input).map_err(|e| e.to_string())?;
    let resolve = metadata
        .resolve
        .ok_or("missing resolve graph; capture metadata without --no-deps")?;
    if metadata.workspace_members.is_empty() {
        return Err("no workspace members in snapshot".into());
    }
    let packages: BTreeMap<_, _> = metadata
        .packages
        .into_iter()
        .map(|p| (p.id.clone(), p))
        .collect();
    let edges: BTreeMap<_, _> = resolve
        .nodes
        .into_iter()
        .map(|n| (n.id, n.dependencies))
        .collect();
    let mut parents: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut queue = VecDeque::new();
    for id in BTreeSet::from_iter(metadata.workspace_members) {
        parents.insert(id.clone(), None);
        queue.push_back(id);
    }
    let mut witnesses: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    while let Some(id) = queue.pop_front() {
        let package = packages
            .get(&id)
            .ok_or_else(|| format!("unknown package ID {id}"))?;
        witnesses
            .entry(package.name.clone())
            .or_default()
            .entry(package.version.clone())
            .or_insert_with(|| id.clone());
        let dependencies = edges
            .get(&id)
            .ok_or_else(|| format!("no resolve node for {id}"))?;
        for child in BTreeSet::from_iter(dependencies) {
            if !parents.contains_key(child) {
                parents.insert(child.clone(), Some(id.clone()));
                queue.push_back(child.clone());
            }
        }
    }
    Ok(Index {
        packages,
        parents,
        witnesses,
    })
}

pub fn compare(before: &[u8], after: &[u8]) -> Result<Vec<Change>, String> {
    let mut before = index(before).map_err(|e| format!("before snapshot: {e}"))?;
    let mut after = index(after).map_err(|e| format!("after snapshot: {e}"))?;
    let names: BTreeSet<String> = before
        .witnesses
        .keys()
        .chain(after.witnesses.keys())
        .cloned()
        .collect();
    let mut changes = Vec::new();
    for name in names {
        let a = before.witnesses.remove(&name).unwrap_or_default();
        let b = after.witnesses.remove(&name).unwrap_or_default();
        if a.len().max(b.len()) < 2 || a.keys().eq(b.keys()) {
            continue;
        }
        let status = if a.len() < 2 {
            "introduced"
        } else if b.len() < 2 {
            "resolved"
        } else {
            "changed"
        };
        changes.push(Change {
            name,
            status,
            before: before.paths(a),
            after: after.paths(b),
        });
    }
    Ok(changes)
}

const CHECK_REMEDIATION: &str = "Review the parent on each path, update compatible dependency requirements, and rerun --check. Some version requirements cannot be unified.";

pub fn text(changes: &[Change]) -> String {
    if changes.is_empty() {
        return "No changes to duplicate versions.\n".into();
    }
    let mut out = String::new();
    for change in changes {
        out.push_str(&format!(
            "{}  {}  ({} → {} versions)\n",
            change.status,
            change.name,
            change.before.len(),
            change.after.len()
        ));
        if change.status == "changed" && change.before.len() == change.after.len() {
            for version in change
                .before
                .keys()
                .filter(|v| !change.after.contains_key(*v))
            {
                out.push_str(&format!("  removed version {version}\n"));
            }
            for version in change
                .after
                .keys()
                .filter(|v| !change.before.contains_key(*v))
            {
                out.push_str(&format!("  added version {version}\n"));
            }
        }
        for (label, side) in [("before", &change.before), ("after", &change.after)] {
            for route in side.values() {
                out.push_str(&format!("  {label}  {}\n", route.join(" → ")));
            }
        }
    }
    if changes.iter().any(|change| change.status == "introduced") {
        out.push_str(CHECK_REMEDIATION);
        out.push('\n');
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn html(changes: &[Change]) -> String {
    let mut body = String::new();
    for change in changes {
        body.push_str(&format!(
            "<article><header><h2>{}</h2><span>{}</span></header><div class='sides'>",
            escape(&change.name),
            change.status
        ));
        for (label, side) in [("Before", &change.before), ("After", &change.after)] {
            body.push_str(&format!(
                "<section><h3>{label} <small>{} {}</small></h3>",
                side.len(),
                if side.len() == 1 {
                    "version"
                } else {
                    "versions"
                }
            ));
            if side.is_empty() {
                body.push_str("<p>Absent from this graph</p>");
            }
            for (version, path) in side {
                body.push_str(&format!(
                    "<details open><summary>{} <b>{}</b></summary><ol>",
                    escape(&change.name),
                    escape(version)
                ));
                for step in path {
                    body.push_str(&format!("<li>{}</li>", escape(step)));
                }
                body.push_str("</ol></details>");
            }
            body.push_str("</section>");
        }
        body.push_str("</div></article>");
    }
    if changes.iter().any(|change| change.status == "introduced") {
        body.push_str(&format!("<p>{CHECK_REMEDIATION}</p>"));
    }
    if changes.is_empty() {
        body.push_str("<article><h2>No changes to duplicate versions.</h2></article>");
    }
    include_str!("report.html").replace("<!--RESULTS-->", &body)
}
