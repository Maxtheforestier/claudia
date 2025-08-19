use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HifiConfig {
    pub base_url: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Default)]
pub struct HifiState(pub Mutex<HifiConfig>);

impl HifiState {
    pub fn from_env() -> Self {
        let base_url = std::env::var("HIFI_API_BASE_URL").ok();
        let api_key = std::env::var("HIFI_API_KEY").ok();
        HifiState(Mutex::new(HifiConfig { base_url, api_key }))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub external_user_id: String,
    pub email: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransactionRequest {
    pub user_id: String,
    pub amount: String,
    pub currency: String, // e.g., "USD"
    pub asset: String,    // e.g., "USDC"
    pub chain: Option<String>,
    pub destination_address: Option<String>,
    pub bank_account_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HifiResponse {
    pub id: Option<String>,
    pub status: Option<String>,
    pub message: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

#[tauri::command]
pub async fn hifi_configure(state: State<'_, HifiState>, base_url: Option<String>, api_key: Option<String>) -> Result<HifiConfig, String> {
    let mut cfg = state.0.lock().map_err(|e| e.to_string())?;
    if let Some(v) = base_url { cfg.base_url = Some(v); }
    if let Some(v) = api_key { cfg.api_key = Some(v); }
    Ok(cfg.clone())
}

#[tauri::command]
pub async fn hifi_get_config(state: State<'_, HifiState>) -> Result<HifiConfig, String> {
    let cfg = state.0.lock().map_err(|e| e.to_string())?;
    Ok(cfg.clone())
}

fn build_client(cfg: &HifiConfig) -> Result<reqwest::Client, String> {
    let mut headers = reqwest::header::HeaderMap::new();
    if let Some(key) = &cfg.api_key {
        headers.insert(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {}", key)
                .parse()
                .map_err(|e| format!("invalid api key header: {}", e))?,
        );
    }
    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .map_err(|e| e.to_string())
}

async fn post_json(path: &str, body: serde_json::Value, cfg: &HifiConfig) -> Result<HifiResponse, String> {
    let base = cfg.base_url.clone().ok_or_else(|| "HIFI base URL not configured".to_string())?;
    let url = format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'));
    let client = build_client(cfg)?;
    let res = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = res.status();
    let json: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("HIFI error {}: {}", status.as_u16(), json));
    }
    let resp = serde_json::from_value::<HifiResponse>(json.clone()).unwrap_or(HifiResponse { id: None, status: None, message: None, extra: json });
    Ok(resp)
}

#[tauri::command]
pub async fn hifi_create_user(state: State<'_, HifiState>, req: CreateUserRequest) -> Result<HifiResponse, String> {
    let cfg = state.0.lock().map_err(|e| e.to_string())?.clone();
    let body = serde_json::json!({
        "external_user_id": req.external_user_id,
        "email": req.email,
    });
    post_json("users", body, &cfg).await
}

#[tauri::command]
pub async fn hifi_initiate_onramp(state: State<'_, HifiState>, req: TransactionRequest) -> Result<HifiResponse, String> {
    let cfg = state.0.lock().map_err(|e| e.to_string())?.clone();
    let body = serde_json::json!({
        "user_id": req.user_id,
        "amount": req.amount,
        "currency": req.currency,
        "asset": req.asset,
        "chain": req.chain,
        "destination_address": req.destination_address,
    });
    post_json("onramp", body, &cfg).await
}

#[tauri::command]
pub async fn hifi_initiate_offramp(state: State<'_, HifiState>, req: TransactionRequest) -> Result<HifiResponse, String> {
    let cfg = state.0.lock().map_err(|e| e.to_string())?.clone();
    let body = serde_json::json!({
        "user_id": req.user_id,
        "amount": req.amount,
        "currency": req.currency,
        "asset": req.asset,
        "bank_account_id": req.bank_account_id,
    });
    post_json("offramp", body, &cfg).await
}

#[tauri::command]
pub async fn hifi_get_transaction(state: State<'_, HifiState>, id: String) -> Result<HifiResponse, String> {
    let cfg = state.0.lock().map_err(|e| e.to_string())?.clone();
    let base = cfg.base_url.clone().ok_or_else(|| "HIFI base URL not configured".to_string())?;
    let url = format!("{}/transactions/{}", base.trim_end_matches('/'), id);
    let client = build_client(&cfg)?;
    let res = client.get(url).send().await.map_err(|e| e.to_string())?;
    let status = res.status();
    let json: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("HIFI error {}: {}", status.as_u16(), json));
    }
    let resp = serde_json::from_value::<HifiResponse>(json.clone()).unwrap_or(HifiResponse { id: None, status: None, message: None, extra: json });
    Ok(resp)
}
