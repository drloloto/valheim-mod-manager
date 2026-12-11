use crate::models::{Installed, PkgSource, Plan, ProfileMod, Resolved, Source, Store, ToInstall};
use crate::release;
use crate::util::{cmp_version, parse_full_name};
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub const BEPINEX_PACK_ID: &str = "denikson-BepInExPack_Valheim";

/// Every dependency on a BepInExPack points to the one Valheim pack.
pub fn canonical_id(ns: &str, name: &str) -> String {
    if name.to_ascii_lowercase().starts_with("bepinexpack") {
        BEPINEX_PACK_ID.to_string()
    } else {
        format!("{ns}-{name}")
    }
}

struct Resolver<'a> {
    src: &'a dyn PkgSource,
    resolved: BTreeMap<String, Resolved>,
    errors: Vec<String>,
}

impl Resolver<'_> {
    /// Explicit profile entry: exactly its version from its recorded store (release.rs). A version or store the
    /// index cannot serve is an error and the entry stays unresolved; it never turns into another release.
    /// Returns the pinned version, or None.
    fn pin(&mut self, m: &ProfileMod) -> Option<String> {
        let id = canonical_id(&m.namespace, &m.name);
        let Some(pkg) = self.src.pkg(&id) else {
            self.errors.push(format!("Package not found: {id}"));
            return None;
        };
        let rel = match release::select(&pkg, &m.version, m.store) {
            Ok(r) => r,
            Err(e) => {
                self.errors.push(e);
                return None;
            }
        };
        let cur = self.resolved.entry(id).or_insert_with(|| Resolved::new(&rel.version, vec![], rel.store));
        cur.version = rel.version.clone();
        cur.store = rel.store;
        cur.url = rel.url;
        cur.sha256 = m.sha256.clone();
        Some(rel.version)
    }

    /// Dependency: a manifest declares a minimum version, so the newest version in the index is taken.
    /// Packages that are already resolved (pinned or visited) keep their version.
    fn visit(&mut self, ns: &str, name: &str, parent: &str) {
        let id = canonical_id(ns, name);
        let Some(pkg) = self.src.pkg(&id) else {
            self.errors.push(format!("Package not found: {id} (required by {parent})"));
            return;
        };
        if let Some(cur) = self.resolved.get_mut(&id) {
            if !cur.required_by.iter().any(|x| x == parent) {
                cur.required_by.push(parent.to_string());
            }
            return;
        }
        let Some(latest) = pkg.versions.first() else {
            self.errors.push(format!("{id} lists no versions (required by {parent})"));
            return;
        };
        let rel = match release::select(&pkg, &latest.v, None) {
            Ok(r) => r,
            Err(e) => {
                self.errors.push(e);
                return;
            }
        };
        self.resolved.insert(id.clone(), Resolved { url: rel.url, ..Resolved::new(&rel.version, vec![parent.to_string()], rel.store) });
        self.walk(&id, &rel.version);
    }

    fn walk(&mut self, id: &str, version: &str) {
        let deps = self.src.pkg(id).and_then(|p| p.versions.iter().find(|v| v.v == version).map(|v| v.deps.clone())).unwrap_or_default();
        for d in deps {
            if let Some(f) = parse_full_name(&d) {
                self.visit(&f.ns, &f.name, id);
            }
        }
    }
}

/// Pure function: dependency closure of the profile plus the diff against installed.json.
/// Explicit mods keep their version; dependencies resolve to the newest version in the index.
pub fn plan(mods: &[ProfileMod], src: &dyn PkgSource, installed: &Installed) -> Plan {
    let mut r = Resolver { src, resolved: BTreeMap::new(), errors: vec![] };
    let mut walk: Vec<(String, Vec<String>)> = vec![];
    for m in mods {
        let id = m.id();
        match m.source {
            Source::Thunderstore => {
                if let Some(v) = r.pin(m) {
                    let deps = src.pkg(&id).and_then(|p| p.versions.iter().find(|x| x.v == v).map(|x| x.deps.clone())).unwrap_or_default();
                    walk.push((id, deps));
                }
            }
            Source::Local => {
                r.resolved.insert(id.clone(), Resolved::new(&m.version, vec![], Store::default()));
                walk.push((id, m.deps.clone()));
            }
        }
    }
    for (id, deps) in walk {
        for d in deps {
            if let Some(f) = parse_full_name(&d) {
                r.visit(&f.ns, &f.name, &id);
            }
        }
    }
    if !mods.is_empty() && !r.resolved.contains_key(BEPINEX_PACK_ID) {
        match src.pkg(BEPINEX_PACK_ID).map(|p| p.versions.first().ok_or_else(|| "BepInExPack_Valheim lists no versions.".to_string()).and_then(|v| release::select(&p, &v.v, None))) {
            Some(Ok(rel)) => {
                r.resolved.insert(BEPINEX_PACK_ID.to_string(), Resolved { url: rel.url, ..Resolved::new(&rel.version, vec![], rel.store) });
            }
            Some(Err(e)) => r.errors.push(e),
            None => r.errors.push("BepInExPack_Valheim is not in the mod index.".to_string()),
        }
    }
    let mut errors = r.errors;
    errors.dedup();
    let to_install = r
        .resolved
        .iter()
        .filter(|(id, res)| installed.get(*id).map(|e| &e.version) != Some(&res.version))
        .map(|(id, res)| ToInstall { id: id.clone(), from: installed.get(id).map(|e| e.version.clone()), to: res.version.clone() })
        .collect();
    let to_remove = installed.keys().filter(|id| !r.resolved.contains_key(*id)).cloned().collect();
    Plan { resolved: r.resolved, to_install, to_remove, errors }
}

/// Explicit, unpinned Thunderstore mods for which the index knows a newer version. A server's mods
/// (`managed`) run the server's version; the server, not the player, updates them.
pub fn updates(mods: &[ProfileMod], src: &dyn PkgSource) -> BTreeMap<String, String> {
    mods.iter()
        .filter(|m| m.source == Source::Thunderstore && !m.pinned && !m.implicit && !m.managed)
        .filter_map(|m| {
            let pkg = src.pkg(&m.id())?;
            let latest = pkg.versions.first()?;
            (cmp_version(&m.version, &latest.v) == Ordering::Less).then(|| (m.id(), latest.v.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{test_pkg, InstalledEntry, Pkg, ProfileMod, Source, ToInstall};
    use std::collections::HashMap;

    fn index(pkgs: Vec<Pkg>) -> HashMap<String, Pkg> {
        let mut all = pkgs;
        all.push(test_pkg("denikson-BepInExPack_Valheim", &[("5.4.2351", &[]), ("5.4.2333", &[])]));
        all.into_iter().map(|p| (p.id.clone(), p)).collect()
    }
    fn m(id: &str, v: &str) -> ProfileMod {
        let (ns, name) = id.split_once('-').unwrap();
        ProfileMod::thunderstore(ns, name, v)
    }

    #[test]
    fn resolves_chain_and_adds_bepinex_pack() {
        let idx = index(vec![test_pkg("a-A", &[("1.0.0", &["b-B-1.0.0"])]), test_pkg("b-B", &[("1.0.0", &["c-C-1.0.0"])]), test_pkg("c-C", &[("1.0.0", &[])])]);
        let p = plan(&[m("a-A", "1.0.0")], &idx, &Installed::new());
        assert_eq!(p.resolved.len(), 4);
        assert_eq!(p.resolved["c-C"].required_by, vec!["b-B"]);
        assert_eq!(p.resolved[BEPINEX_PACK_ID].version, "5.4.2351");
        assert!(p.resolved[BEPINEX_PACK_ID].required_by.is_empty());
        assert_eq!(p.to_install.len(), 4);
        assert!(p.errors.is_empty());
    }

    #[test]
    fn empty_profile_needs_nothing() {
        let p = plan(&[], &index(vec![]), &Installed::new());
        assert!(p.resolved.is_empty());
    }

    #[test]
    fn pinned_mods_report_no_update() {
        let idx = index(vec![test_pkg("a-A", &[("2.0.0", &[]), ("1.0.0", &[])])]);
        let old = m("a-A", "1.0.0");
        assert_eq!(updates(std::slice::from_ref(&old), &idx).get("a-A").map(String::as_str), Some("2.0.0"));
        let pinned = ProfileMod { pinned: true, ..old.clone() };
        assert!(updates(&[pinned], &idx).is_empty());
        let managed = ProfileMod { managed: true, ..old };
        assert!(updates(&[managed], &idx).is_empty());
    }

    #[test]
    fn dependency_takes_newest_even_when_declared_older() {
        // A manifest dependency is a minimum, not a pin: "BepInExPack-5.4.2333" resolves to the newest pack.
        let idx = index(vec![test_pkg("a-A", &[("1.0.0", &["denikson-BepInExPack_Valheim-5.4.2333"])])]);
        let p = plan(&[m("a-A", "1.0.0")], &idx, &Installed::new());
        assert_eq!(p.resolved[BEPINEX_PACK_ID].version, "5.4.2351");
        assert_eq!(p.resolved[BEPINEX_PACK_ID].required_by, vec!["a-A"]);
    }

    #[test]
    fn explicit_pin_wins_over_dependency_declaration() {
        // Profile pins b-B to 1.0.0 although a-A declares b-B-2.0.0 and 2.0.0 exists; profile order does not matter.
        let idx = index(vec![test_pkg("a-A", &[("1.0.0", &["b-B-2.0.0"])]), test_pkg("b-B", &[("2.0.0", &[]), ("1.0.0", &[])])]);
        for mods in [vec![m("a-A", "1.0.0"), m("b-B", "1.0.0")], vec![m("b-B", "1.0.0"), m("a-A", "1.0.0")]] {
            let p = plan(&mods, &idx, &Installed::new());
            assert_eq!(p.resolved["b-B"].version, "1.0.0");
            assert_eq!(p.resolved["b-B"].required_by, vec!["a-A"]);
        }
    }

    #[test]
    fn diamond_upgrades_to_newest_and_walks_new_deps() {
        let idx = index(vec![
            test_pkg("a-A", &[("1.0.0", &["c-C-1.0.0"])]),
            test_pkg("b-B", &[("1.0.0", &["c-C-2.0.0"])]),
            test_pkg("c-C", &[("2.0.0", &["d-D-1.0.0"]), ("1.0.0", &[])]),
            test_pkg("d-D", &[("1.0.0", &[])]),
        ]);
        let p = plan(&[m("a-A", "1.0.0"), m("b-B", "1.0.0")], &idx, &Installed::new());
        assert_eq!(p.resolved["c-C"].version, "2.0.0");
        assert_eq!(p.resolved["c-C"].required_by, vec!["a-A", "b-B"]);
        assert!(p.resolved.contains_key("d-D"));
    }

    #[test]
    fn reports_missing_and_survives_cycles() {
        let idx = index(vec![test_pkg("a-A", &[("1.0.0", &["b-B-1.0.0", "x-Gone-1.0.0"])]), test_pkg("b-B", &[("1.0.0", &["a-A-1.0.0"])])]);
        let p = plan(&[m("a-A", "1.0.0")], &idx, &Installed::new());
        assert_eq!(p.errors, vec!["Package not found: x-Gone (required by a-A)"]);
        assert_eq!(p.resolved["a-A"].required_by, vec!["b-B"]);
    }

    #[test]
    fn unknown_version_is_an_error_not_the_newest() {
        let idx = index(vec![test_pkg("a-A", &[("2.0.0", &[]), ("1.0.0", &[])])]);
        let p = plan(&[m("a-A", "9.9.9")], &idx, &Installed::new());
        assert!(!p.resolved.contains_key("a-A"));
        assert!(p.to_install.iter().all(|t| t.id != "a-A"));
        assert!(p.errors.iter().any(|e| e.contains("a-A 9.9.9 is not in the mod index")), "{:?}", p.errors);
    }

    #[test]
    fn azu_epi_resolves_from_the_recorded_store_or_fails() {
        use crate::release::fixture::*;
        let azu = |v: &str, store: Option<Store>| ProfileMod { store, ..m(AZU, v) };
        // Both stores on: 2.6.6 is Hexium's, with Hexium's URL.
        let both = index(vec![azu_merged()]);
        let p = plan(&[azu("2.6.6", None)], &both, &Installed::new());
        assert_eq!((p.resolved[AZU].store, p.resolved[AZU].url.as_str()), (Store::Hexium, AZU_HX_266));
        // Hexium off (or its fetch failed): an error, never Thunderstore's 2.4.14.
        let ts_only = index(vec![azu_thunderstore()]);
        for store in [None, Some(Store::Hexium)] {
            let p = plan(&[azu("2.6.6", store)], &ts_only, &Installed::new());
            assert!(!p.resolved.contains_key(AZU), "{store:?}");
            assert!(p.errors.iter().any(|e| e.contains("2.6.6")), "{:?}", p.errors);
        }
        // A stale record naming Thunderstore for a Hexium-only release.
        assert!(!plan(&[azu("2.6.6", Some(Store::Thunderstore))], &both, &Installed::new()).errors.is_empty());
        // On both stores: the recorded store decides.
        assert_eq!(plan(&[azu("2.4.14", Some(Store::Hexium))], &both, &Installed::new()).resolved[AZU].url, AZU_HX_2414);
        assert_eq!(plan(&[azu("2.4.14", None)], &both, &Installed::new()).resolved[AZU].store, Store::Thunderstore);
    }

    #[test]
    fn expected_hash_travels_with_the_release() {
        let idx = index(vec![test_pkg("a-A", &[("1.0.0", &[])])]);
        let p = plan(&[ProfileMod { sha256: Some("ab".into()), ..m("a-A", "1.0.0") }], &idx, &Installed::new());
        assert_eq!(p.resolved["a-A"].sha256.as_deref(), Some("ab"));
        assert!(p.resolved["a-A"].url.ends_with("/a/A/1.0.0/"));
    }

    #[test]
    fn local_mods_resolve_their_deps() {
        let idx = index(vec![test_pkg("b-B", &[("1.0.0", &[])])]);
        let local = ProfileMod {
            namespace: "local".into(),
            name: "Mine".into(),
            version: "0.1.0".into(),
            enabled: true,
            source: Source::Local,
            pinned: false,
            implicit: false,
            managed: false,
            optional: false,
            deps: vec!["b-B-1.0.0".into()],
            store: None,
            sha256: None,
        };
        let p = plan(&[local], &idx, &Installed::new());
        assert_eq!(p.resolved["local-Mine"].version, "0.1.0");
        assert_eq!(p.resolved["b-B"].required_by, vec!["local-Mine"]);
        assert!(p.errors.is_empty());
    }

    #[test]
    fn diffs_against_installed() {
        let idx = index(vec![test_pkg("a-A", &[("2.0.0", &[]), ("1.0.0", &[])])]);
        let mut inst = Installed::new();
        inst.insert("a-A".into(), InstalledEntry::new("1.0.0", vec![]));
        inst.insert("old-Old".into(), InstalledEntry::new("1.0.0", vec![]));
        inst.insert(BEPINEX_PACK_ID.into(), InstalledEntry::new("5.4.2351", vec![]));
        let p = plan(&[m("a-A", "2.0.0")], &idx, &inst);
        assert_eq!(p.to_install, vec![ToInstall { id: "a-A".into(), from: Some("1.0.0".into()), to: "2.0.0".into() }]);
        assert_eq!(p.to_remove, vec!["old-Old"]);
    }

    #[test]
    fn lists_updates_for_explicit_mods() {
        let idx = index(vec![test_pkg("a-A", &[("2.0.0", &[]), ("1.0.0", &[])])]);
        let u = updates(&[m("a-A", "1.0.0")], &idx);
        assert_eq!(u.get("a-A").map(String::as_str), Some("2.0.0"));
        assert!(updates(&[m("a-A", "2.0.0")], &idx).is_empty());
    }
}
