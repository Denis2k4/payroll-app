use reqwest::{Client, Method, Url};
use serde_json::{json, Value};
use std::{collections::HashMap, time::Duration};

pub fn client() -> Client {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .user_agent(concat!("HeheHR/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("HTTP client")
}

fn check_endpoint(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|_| "Supabase URL không hợp lệ.")?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || (local && url.scheme() == "http"))
        || !url.username().is_empty()
        || url.password().is_some()
        || !["/rest/v1/", "/auth/v1/admin/", "/storage/v1/"]
            .iter()
            .any(|prefix| url.path().starts_with(prefix))
    {
        return Err("Kiểm tra lại địa chỉ HTTPS của Supabase.".into());
    }
    Ok(url)
}

#[tauri::command]
pub async fn portal_request(
    client: tauri::State<'_, Client>,
    url: String,
    method: String,
    body: Value,
    headers: HashMap<String, String>,
) -> Result<Value, String> {
    let url = check_endpoint(&url)?;
    let method = match method.as_str() {
        "GET" => Method::GET,
        "POST" => Method::POST,
        "DELETE" => Method::DELETE,
        "PUT" => Method::PUT,
        "PATCH" => Method::PATCH,
        _ => return Err("HTTP method không hợp lệ.".into()),
    };
    let mut request = client.request(method, url);
    for (key, value) in headers {
        if matches!(
            key.to_ascii_lowercase().as_str(),
            "authorization" | "apikey" | "prefer" | "content-type" | "range" | "x-upsert"
        ) {
            request = request.header(key, value);
        }
    }
    if !body.is_null() {
        request = request.json(&body)
    }
    let response = request
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;
    let status = response.status().as_u16();
    if (300..400).contains(&status) {
        return Err("Supabase chuyển hướng yêu cầu. Kiểm tra địa chỉ dự án.".into());
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| e.without_url().to_string())?;
    let body = serde_json::from_slice::<Value>(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    Ok(json!({"status":status,"body":body}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_guard() {
        assert!(check_endpoint("https://demo.supabase.co/rest/v1/employees").is_ok());
        assert!(check_endpoint("http://demo.supabase.co/auth/v1/admin/users").is_err());
        assert!(check_endpoint("https://demo.supabase.co/other").is_err());
    }
}
