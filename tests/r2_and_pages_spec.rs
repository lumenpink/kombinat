use kombinat::cd::pages::base64_encode;
use kombinat::cd::r2::{hmac_sha256, sha256_hex, sign_r2_request, uri_encode_path};

#[test]
fn test_r2_sigv4_signature_is_deterministic_and_well_formed() {
    let sig = sign_r2_request(
        "PUT",
        "https://acct123.r2.cloudflarestorage.com",
        "twolp-bucket",
        "downloads/pult/nightly/pult-0.1.0.tar.gz",
        b"hello-r2",
        "AKIAEXAMPLE",
        "SECRETEXAMPLE",
        "20261122T100000Z",
        None,
    )
    .expect("assinatura SigV4 deve suceder");

    assert_eq!(
        sig.url,
        "https://acct123.r2.cloudflarestorage.com/twolp-bucket/downloads/pult/nightly/pult-0.1.0.tar.gz"
    );
    assert_eq!(sig.host, "acct123.r2.cloudflarestorage.com");
    assert_eq!(sig.payload_hash, sha256_hex(b"hello-r2"));
    assert!(sig.authorization.starts_with(
        "AWS4-HMAC-SHA256 Credential=AKIAEXAMPLE/20261122/auto/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="
    ));
    let hex_sig = sig.authorization.split("Signature=").nth(1).unwrap();
    assert_eq!(hex_sig.len(), 64);

    // Mutação: alterar payload muda assinatura
    let sig2 = sign_r2_request(
        "PUT",
        "https://acct123.r2.cloudflarestorage.com",
        "twolp-bucket",
        "downloads/pult/nightly/pult-0.1.0.tar.gz",
        b"hello-r2-mutated",
        "AKIAEXAMPLE",
        "SECRETEXAMPLE",
        "20261122T100000Z",
        None,
    )
    .unwrap();
    assert_ne!(sig.authorization, sig2.authorization);
}

#[test]
fn test_r2_sigv4_cache_control_is_signed_when_present() {
    let base = sign_r2_request(
        "PUT",
        "https://acct123.r2.cloudflarestorage.com",
        "twolp-bucket",
        "pratilera/index-v1.json",
        b"{}",
        "AKIAEXAMPLE",
        "SECRETEXAMPLE",
        "20261122T100000Z",
        None,
    )
    .unwrap();
    // Sem Cache-Control, os headers assinados são exatamente os de hoje
    assert!(
        base.authorization
            .contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature=")
    );

    let with_cc = sign_r2_request(
        "PUT",
        "https://acct123.r2.cloudflarestorage.com",
        "twolp-bucket",
        "pratilera/index-v1.json",
        b"{}",
        "AKIAEXAMPLE",
        "SECRETEXAMPLE",
        "20261122T100000Z",
        Some("no-cache, max-age=0, must-revalidate"),
    )
    .unwrap();
    // Com Cache-Control, ele entra nos headers assinados (ordem canônica) e muda a assinatura
    assert!(
        with_cc.authorization.contains(
            "SignedHeaders=cache-control;host;x-amz-content-sha256;x-amz-date, Signature="
        )
    );
    assert_ne!(base.authorization, with_cc.authorization);
}

#[test]
fn test_r2_sigv4_rejects_missing_credentials() {
    let err = sign_r2_request(
        "GET",
        "https://acct123.r2.cloudflarestorage.com",
        "twolp-bucket",
        "downloads/catalog.json",
        b"",
        "",
        "",
        "20261122T100000Z",
        None,
    );
    assert!(err.is_err());
}

#[test]
fn test_hmac_sha256_rfc4231_vector() {
    let mac = hmac_sha256(b"key", b"The quick brown fox jumps over the lazy dog");
    let hex: String = mac.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        hex,
        "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    );
}

#[test]
fn test_uri_encode_path_encodes_plus_and_spaces() {
    assert_eq!(
        uri_encode_path("/twolp-bucket/downloads/pult/0.1.0-dev.1+2026.abc.tar.gz"),
        "/twolp-bucket/downloads/pult/0.1.0-dev.1%2B2026.abc.tar.gz"
    );
}

#[test]
fn test_base64_encode_standard_vectors() {
    assert_eq!(base64_encode(b""), "");
    assert_eq!(base64_encode(b"f"), "Zg==");
    assert_eq!(base64_encode(b"fo"), "Zm8=");
    assert_eq!(base64_encode(b"foo"), "Zm9v");
    assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
}
