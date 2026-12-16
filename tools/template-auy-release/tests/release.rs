//! Manifesto determinístico e compressão estável.

use template_auy_release::{Artifact, brotli_status, gzip, manifest};

#[test]
fn manifest_is_order_independent_and_stable() {
    let a = Artifact::new("app.css", b"a".to_vec());
    let b = Artifact::new("app.js", b"b".to_vec());
    let first = manifest(&[a.clone(), b.clone()]);
    let second = manifest(&[b, a]);
    assert_eq!(first, second);
    assert_eq!(first, manifest(&[Artifact::new("app.css", b"a".to_vec()), Artifact::new("app.js", b"b".to_vec())]));
    assert!(!first.contains('/'));
    assert!(!first.contains("timestamp"));
}

#[test]
fn gzip_is_deterministic() {
    let first = gzip(b"conteudo").expect("gzip");
    let second = gzip(b"conteudo").expect("gzip");
    assert_eq!(first, second);
    assert_ne!(first, gzip(b"outro").expect("gzip"));
    assert_eq!(brotli_status(), "candidate: no brotli profile produced");
}
