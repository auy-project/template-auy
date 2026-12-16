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
