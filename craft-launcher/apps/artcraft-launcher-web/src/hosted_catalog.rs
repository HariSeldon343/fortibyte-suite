//! Browser startup catalog refresh. Storage failures leave the compiled fallback usable.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use artcraft_launcher_core::hosted_catalog::{
    CATALOG_URL, MAX_CATALOG_BYTES, MAX_ICON_BYTES, MAX_SIGNATURE_BYTES, SIGNATURE_URL, VerifiedCatalog, valid_icon,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

const CACHE_KEY: &str = "artcraft-launcher.signed-catalog.v1";
static CHECKED: AtomicBool = AtomicBool::new(false);

pub async fn refresh_once() {
    // The embedded catalog is authoritative.
}

async fn fetch_pair() -> Result<(Vec<u8>, Vec<u8>), String> {
    let catalog = fetch_bytes(CATALOG_URL, MAX_CATALOG_BYTES).await?;
    let signature = fetch_bytes(SIGNATURE_URL, MAX_SIGNATURE_BYTES).await?;
    Ok((catalog, signature))
}

/// Stream and cap the actual body, even if content-length is missing or dishonest.
async fn fetch_bytes(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("no browser window")?;
    let init = web_sys::RequestInit::new();
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_redirect(web_sys::RequestRedirect::Error);
    init.set_signal(Some(&web_sys::AbortSignal::timeout_with_u32(20_000)));
    let request = web_sys::Request::new_with_str_and_init(url, &init).map_err(|_| "invalid catalog request")?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| "catalog request failed")?
        .dyn_into()
        .map_err(|_| "invalid catalog response")?;
    if response.status() != 200 {
        return Err(format!("catalog server answered {}", response.status()));
    }
    let announced = response.headers().get("content-length").ok().flatten().and_then(|v| v.parse::<usize>().ok());
    if announced.is_some_and(|n| n > max) {
        return Err("catalog response is too large".into());
    }
    let reader: web_sys::ReadableStreamDefaultReader =
        response.body().ok_or("catalog response has no body")?.get_reader().dyn_into().map_err(|_| "catalog response cannot be streamed")?;
    let mut bytes = Vec::new();
    loop {
        let chunk = JsFuture::from(reader.read()).await.map_err(|_| "catalog stream failed")?;
        if js_sys::Reflect::get(&chunk, &"done".into()).ok().and_then(|v| v.as_bool()) == Some(true) {
            return Ok(bytes);
        }
        let value = js_sys::Reflect::get(&chunk, &"value".into()).map_err(|_| "invalid catalog stream chunk")?;
        let chunk = js_sys::Uint8Array::new(&value);
        if chunk.length() as usize > max.saturating_sub(bytes.len()) {
            let _ = reader.cancel();
            return Err("catalog response is too large".into());
        }
        bytes.extend_from_slice(&chunk.to_vec());
    }
}
