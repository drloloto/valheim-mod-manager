//! One release identity: `{ id, version, store }` plus the URL that store serves it from. Selecting a release
//! never falls back: a version the index does not list, a store that does not carry it, or a store without a
//! download URL is an error the caller shows, never another release (companion 0.5 spec, section 12).
use crate::models::{Pkg, Store};
use crate::thunderstore::download_url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub id: String,
    pub version: String,
    pub store: Store,
    pub url: String,
}

/// The release `version` of `pkg`. `store` is the store the profile or the server's lock recorded; `None`
/// (a profile written before stores were recorded, or a mod just added) takes the store the index attributes
/// the version to, which the caller then records.
pub fn select(pkg: &Pkg, version: &str, store: Option<Store>) -> Result<Release, String> {
    let Some(v) = pkg.versions.iter().find(|v| v.v == version) else {
        let known = pkg.versions.iter().take(3).map(|v| format!("{} ({})", v.v, name(v.src))).collect::<Vec<_>>().join(", ");
        return Err(format!("{} {version} is not in the mod index (newest known: {known}). Refresh the index or check that the store is switched on.", pkg.id));
    };
    let store = store.unwrap_or(v.src);
    let url = match store {
        Store::Thunderstore if v.src == Store::Thunderstore => download_url(&pkg.ns, &pkg.name, version),
        Store::Thunderstore => return Err(format!("{} {version} is only on Hexium, but the profile records Thunderstore.", pkg.id)),
        Store::Hexium => {
            let dl = if v.src == Store::Hexium { &v.dl } else { &v.hx };
            if dl.is_empty() {
                return Err(format!("{} {version}: Hexium does not list it (or the index predates it). Refresh the index or check that Hexium is switched on.", pkg.id));
            }
            dl.clone()
        }
    };
    Ok(Release { id: pkg.id.clone(), version: version.to_string(), store, url })
}

fn name(s: Store) -> &'static str {
    match s {
        Store::Thunderstore => "Thunderstore",
        Store::Hexium => "Hexium",
    }
}

#[cfg(test)]
pub mod fixture {
    use crate::models::{test_pkg, Pkg, Store};
    use crate::thunderstore::merge_into;

    pub const AZU: &str = "Azumatt-AzuExtendedPlayerInventory";
    pub const AZU_HX_266: &str = "https://cdn.hexium.gg/upload/11/2.6.6.zip";
    pub const AZU_HX_2414: &str = "https://cdn.hexium.gg/upload/11/2.4.14.zip";

    /// Thunderstore's listing: ends at 2.4.14.
    pub fn azu_thunderstore() -> Pkg {
        test_pkg(AZU, &[("2.4.14", &[]), ("2.4.13", &[])])
    }

    /// Hexium's listing: 2.4.14 → 2.6.6.
    pub fn azu_hexium() -> Pkg {
        let mut p = test_pkg(AZU, &[("2.6.6", &[]), ("2.6.4", &[]), ("2.4.14", &[])]);
        p.stores = vec![Store::Hexium];
        p.url = String::new();
        for v in &mut p.versions {
            v.src = Store::Hexium;
            v.dl = format!("https://cdn.hexium.gg/upload/11/{}.zip", v.v);
        }
        p
    }

    /// The merged index entry with both stores switched on.
    pub fn azu_merged() -> Pkg {
        let mut p = azu_thunderstore();
        merge_into(&mut p, &azu_hexium());
        p
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::*;
    use super::*;

    #[test]
    fn hexium_only_version_comes_from_hexium() {
        let r = select(&azu_merged(), "2.6.6", None).unwrap();
        assert_eq!((r.store, r.url.as_str()), (Store::Hexium, AZU_HX_266));
        assert_eq!(select(&azu_merged(), "2.6.6", Some(Store::Hexium)).unwrap().url, AZU_HX_266);
    }

    #[test]
    fn version_on_both_stores_follows_the_recorded_store() {
        let ts = select(&azu_merged(), "2.4.14", None).unwrap();
        assert_eq!(ts.store, Store::Thunderstore, "unrecorded: the index's attribution");
        assert_eq!(ts.url, "https://thunderstore.io/package/download/Azumatt/AzuExtendedPlayerInventory/2.4.14/");
        let hx = select(&azu_merged(), "2.4.14", Some(Store::Hexium)).unwrap();
        assert_eq!((hx.store, hx.url.as_str()), (Store::Hexium, AZU_HX_2414));
    }

    #[test]
    fn version_missing_from_the_index_is_an_error_not_the_newest() {
        // Hexium switched off or its fetch failed: the index only has Thunderstore's listing.
        let e = select(&azu_thunderstore(), "2.6.6", Some(Store::Hexium)).unwrap_err();
        assert!(e.contains("2.6.6 is not in the mod index"), "{e}");
        assert!(select(&azu_merged(), "9.9.9", None).is_err());
    }

    #[test]
    fn recorded_store_without_the_version_is_an_error() {
        let e = select(&azu_merged(), "2.6.6", Some(Store::Thunderstore)).unwrap_err();
        assert!(e.contains("only on Hexium"), "{e}");
        let mut ts_only = azu_thunderstore();
        ts_only.versions.retain(|v| v.v == "2.4.14");
        assert!(select(&ts_only, "2.4.14", Some(Store::Hexium)).is_err(), "Hexium never listed it");
    }

    #[test]
    fn hexium_release_without_a_url_is_an_error() {
        let mut p = azu_hexium();
        p.versions[0].dl.clear();
        assert!(select(&p, "2.6.6", None).is_err());
    }
}
