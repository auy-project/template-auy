//! Cache e CSP são metadados fechados; nenhum nonce ou header escrito na view.

use template_auy::prelude::*;

const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn classes_derive_cache_control_and_304() {
    let Some(etag) = Sha256::parse(HASH) else {
        return;
    };
    let plan = CachePlan::new(CacheClass::Public, etag).vary(VaryKey::ConfigVersion);
    assert_eq!(plan.class().cache_control(), "public, no-cache");
    assert!(plan.class().allows_304());
    assert_eq!(plan.vary_header(), "Accept-Encoding, X-Auy-Config-Version");
    assert_eq!(CacheClass::Private.cache_control(), "private, no-cache");
    assert_eq!(CacheClass::PartialGet.cache_control(), "public, no-cache");
    assert_eq!(CacheClass::Mutation.cache_control(), "no-store");
    assert!(!CacheClass::Mutation.allows_304());
}

#[test]
fn csp_has_no_nonce() {
    let header = CspPlan::self_only().header();
    assert!(header.contains("script-src 'self'"));
    assert!(header.contains("object-src 'none'"));
    assert!(!header.contains("nonce"));
}

#[test]
fn etag_is_validated_hex() {
    assert!(Sha256::parse(HASH).is_some());
    assert!(Sha256::parse("abc").is_none());
    assert!(
        Sha256::parse("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA").is_none()
    );
}

#[test]
fn csp_accepts_hashes_and_nonce_and_dedupes() {
    let Some(hash) = CspSource::parse(&format!("'sha256-{}'", "A".repeat(44))) else {
        return;
    };
    let Some(nonce) = CspSource::parse("'nonce-abc123'") else {
        return;
    };
    let header = CspPlan::self_only()
        .script(hash.clone())
        .script(hash)
        .style(nonce)
        .header();
    assert_eq!(header.matches("sha256-").count(), 1);
    assert!(header.contains("style-src 'self' 'nonce-abc123'"));
}

#[test]
fn csp_none_is_exclusive() {
    let Some(none) = CspSource::parse("'none'") else {
        return;
    };
    let header = CspPlan::self_only().script(none).header();
    assert!(header.starts_with("script-src 'none';"));
}

#[test]
fn csp_rejects_injection_and_malformed_sources() {
    assert!(CspSource::parse("'self'; script-src *").is_none());
    assert!(CspSource::parse("'sha256-curto'").is_none());
    assert!(CspSource::parse("'nonce-'").is_none());
    assert!(CspSource::parse("'unsafe-inline'").is_none());
}
