//! Cliente HTTP nativo para Cloudflare R2 usando assinatura AWS Signature Version 4 (SigV4).
//! Zero dependências externas extras — usa apenas `sha2`, `chrono` e `ureq`.

use chrono::Utc;
use sha2::{Digest, Sha256};
use std::io;

use crate::cd::banca::BancaConfig;

/// HMAC-SHA256 puro em Rust sobre `sha2::Sha256`.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let mut h = Sha256::new();
        h.update(key);
        let digest = h.finalize();
        k[..32].copy_from_slice(&digest);
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let out = outer.finalize();

    let mut res = [0u8; 32];
    res.copy_from_slice(&out);
    res
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Percent-encode conforme RFC 3986 para Canonical URI do AWS SigV4 (preserva `/`).
pub fn uri_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        let keep = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/');
        if keep {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub struct SigV4Headers {
    pub url: String,
    pub host: String,
    pub amz_date: String,
    pub payload_hash: String,
    pub authorization: String,
}

/// Gera cabeçalhos assinados AWS SigV4 (região `auto`, serviço `s3`) para Cloudflare R2.
///
/// Quando `cache_control` é `Some`, o cabeçalho `Cache-Control` entra nos headers
/// assinados (ordem canônica: `cache-control` antes de `host`) e passa a valer como
/// metadado do objeto gravado. Sem ele, a assinatura é idêntica à histórica.
#[allow(clippy::too_many_arguments)]
pub fn sign_r2_request(
    method: &str,
    endpoint: &str,
    bucket: &str,
    object_key: &str,
    payload: &[u8],
    access_key_id: &str,
    secret_access_key: &str,
    amz_date: &str,
    cache_control: Option<&str>,
) -> Result<SigV4Headers, String> {
    if access_key_id.trim().is_empty() || secret_access_key.trim().is_empty() {
        return Err("Credenciais R2_ACCESS_KEY_ID ou R2_SECRET_ACCESS_KEY ausentes".to_string());
    }
    let clean_endpoint = endpoint.trim_end_matches('/');
    let host = clean_endpoint
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();
    if host.is_empty() {
        return Err(format!("Endpoint R2 inválido: '{}'", endpoint));
    }

    let clean_key = object_key.trim_start_matches('/');
    let canonical_uri = uri_encode_path(&format!("/{}/{}", bucket.trim_matches('/'), clean_key));
    let url = format!("{}{}", clean_endpoint, canonical_uri);

    let payload_hash = sha256_hex(payload);
    let date_stamp = &amz_date[..8];
    let region = "auto";
    let service = "s3";

    let (canonical_headers, signed_headers) = match cache_control {
        Some(cc) => (
            format!(
                "cache-control:{}\nhost:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n",
                cc, host, payload_hash, amz_date
            ),
            "cache-control;host;x-amz-content-sha256;x-amz-date",
        ),
        None => (
            format!(
                "host:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n",
                host, payload_hash, amz_date
            ),
            "host;x-amz-content-sha256;x-amz-date",
        ),
    };

    let canonical_request = format!(
        "{}\n{}\n\n{}\n{}\n{}",
        method, canonical_uri, canonical_headers, signed_headers, payload_hash
    );

    let credential_scope = format!("{}/{}/{}/aws4_request", date_stamp, region, service);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        amz_date,
        credential_scope,
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(
        format!("AWS4{}", secret_access_key).as_bytes(),
        date_stamp.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex_lower(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
        access_key_id, credential_scope, signed_headers, signature
    );

    Ok(SigV4Headers {
        url,
        host,
        amz_date: amz_date.to_string(),
        payload_hash,
        authorization,
    })
}

pub fn r2_put_object(
    cfg: &BancaConfig,
    object_key: &str,
    data: &[u8],
    content_type: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    r2_put_object_with_cache_control(cfg, object_key, data, content_type, None)
}

/// PUT no R2 gravando `Cache-Control` como metadado do objeto, quando informado.
/// O cabeçalho faz parte da assinatura SigV4 (ver `sign_r2_request`).
pub fn r2_put_object_with_cache_control(
    cfg: &BancaConfig,
    object_key: &str,
    data: &[u8],
    content_type: &str,
    cache_control: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let amz_date = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let sig = sign_r2_request(
        "PUT",
        &cfg.endpoint,
        &cfg.bucket,
        object_key,
        data,
        &cfg.access_key_id,
        &cfg.secret_access_key,
        &amz_date,
        cache_control,
    )
    .map_err(io::Error::other)?;

    let mut req = ureq::put(&sig.url)
        .header("Host", &sig.host)
        .header("x-amz-date", &sig.amz_date)
        .header("x-amz-content-sha256", &sig.payload_hash)
        .header("Authorization", &sig.authorization)
        .header("Content-Type", content_type);
    if let Some(cc) = cache_control {
        req = req.header("Cache-Control", cc);
    }
    let resp = req.send(data)?;

    let code = resp.status().as_u16();
    if code == 200 || code == 201 || code == 204 {
        Ok(())
    } else {
        Err(io::Error::other(format!("R2 PUT '{}' retornou HTTP {}", object_key, code)).into())
    }
}

pub fn r2_get_object(
    cfg: &BancaConfig,
    object_key: &str,
) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
    let amz_date = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let sig = sign_r2_request(
        "GET",
        &cfg.endpoint,
        &cfg.bucket,
        object_key,
        b"",
        &cfg.access_key_id,
        &cfg.secret_access_key,
        &amz_date,
        None,
    )
    .map_err(io::Error::other)?;

    match ureq::get(&sig.url)
        .header("Host", &sig.host)
        .header("x-amz-date", &sig.amz_date)
        .header("x-amz-content-sha256", &sig.payload_hash)
        .header("Authorization", &sig.authorization)
        .call()
    {
        Ok(mut resp) if resp.status().as_u16() == 200 => {
            let bytes = resp.body_mut().read_to_vec()?;
            Ok(Some(bytes))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Ok(resp) if resp.status().as_u16() == 404 => Ok(None),
        Ok(resp) => Err(io::Error::other(format!(
            "R2 GET '{}' retornou HTTP {}",
            object_key,
            resp.status()
        ))
        .into()),
        Err(e) => Err(e.into()),
    }
}

pub fn r2_delete_object(
    cfg: &BancaConfig,
    object_key: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let amz_date = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let sig = sign_r2_request(
        "DELETE",
        &cfg.endpoint,
        &cfg.bucket,
        object_key,
        b"",
        &cfg.access_key_id,
        &cfg.secret_access_key,
        &amz_date,
        None,
    )
    .map_err(io::Error::other)?;

    match ureq::delete(&sig.url)
        .header("Host", &sig.host)
        .header("x-amz-date", &sig.amz_date)
        .header("x-amz-content-sha256", &sig.payload_hash)
        .header("Authorization", &sig.authorization)
        .call()
    {
        Ok(resp) => {
            let code = resp.status().as_u16();
            Ok(code == 200 || code == 204 || code == 404)
        }
        Err(ureq::Error::StatusCode(404)) => Ok(true),
        Err(e) => Err(e.into()),
    }
}
