//! Hosting / cloud networks.
//!
//! A short, hand-checked list of the big compute providers plus a keyword
//! fallback on the AS organization name. A real deployment would load a
//! maintained feed; this list exists so the check is testable on its own.

/// (ASN, provider)
pub const HOSTING_ASNS: &[(u32, &str)] = &[
    (15169, "Google"),
    (396982, "Google Cloud"),
    (19527, "Google Cloud"),
    (16509, "Amazon AWS"),
    (14618, "Amazon AWS"),
    (8075, "Microsoft Azure"),
    (14061, "DigitalOcean"),
    (24940, "Hetzner"),
    (16276, "OVH"),
    (63949, "Akamai Linode"),
    (20473, "Vultr / Choopa"),
    (31898, "Oracle Cloud"),
    (45102, "Alibaba Cloud"),
    (132203, "Tencent Cloud"),
    (51167, "Contabo"),
    (12876, "Scaleway"),
    (9009, "M247"),
];

/// Words that show up in hosting-provider AS names. Deliberately narrow:
/// "cloud" alone also matches consumer ISPs, so it is not on the list.
const HOSTING_KEYWORDS: &[&str] = &[
    "hosting",
    "data center",
    "datacenter",
    "colocation",
    "dedicated server",
    "vps",
];

/// Returns the provider label when the ASN or AS name looks like hosting.
pub fn hosting_provider(asn: Option<u32>, org: Option<&str>) -> Option<String> {
    if let Some(a) = asn {
        if let Some((_, name)) = HOSTING_ASNS.iter().find(|(n, _)| *n == a) {
            return Some((*name).to_string());
        }
    }
    let org = org?.to_ascii_lowercase();
    HOSTING_KEYWORDS
        .iter()
        .find(|k| org.contains(*k))
        .map(|k| format!("as_name contains '{k}'"))
}
