//! API key của các nhà cung cấp AI (Gemini, DeepSeek, Groq, OpenRouter…) — cấu hình ở trang Cài đặt; sau này dùng cho
//! soát rủi ro hợp đồng bằng AI. Port từ Dev Kit (`D:\devkit\src-tauri\src\aikeys.rs`).
//!
//! Key nằm trong kho mật khẩu của hệ điều hành (keyring service `"Office Kit AI"`, tài khoản = id mục cấu hình), KHÔNG
//! bao giờ trả về giao diện: UI chỉ biết "đã lưu / chưa", và nhờ Rust kiểm tra (`ai_key_test` gọi `GET <base>/models`).
//! Thông tin không bí mật của mục (nhà cung cấp, tên, base URL, model) giữ ở localStorage `vanphong.settings.aiKeys`.
//!
//! `ai_import_devkit`: chép key AI của Dev Kit (keyring service `"DevStation AI"`) sang đây — chỉ Windows.

use serde::Serialize;
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::Duration;

const KEYRING_SERVICE: &str = "Office Kit AI";
/// Service keyring của Dev Kit (tên cũ DevStation) — chỉ đọc để nhập sang.
const DEVKIT_SERVICE: &str = "DevStation AI";
const PROVIDERS: [&str; 8] = ["gemini", "deepseek", "kimi", "groq", "openrouter", "mistral", "cerebras", "huggingface"];

fn check_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("id không hợp lệ".into());
    }
    Ok(())
}

fn entry(id: &str) -> Result<keyring::Entry, String> {
    check_id(id)?;
    keyring::Entry::new(KEYRING_SERVICE, id).map_err(|e| e.to_string())
}

pub(crate) fn key_of(id: &str) -> Option<String> {
    entry(id).ok()?.get_password().ok().filter(|k| !k.trim().is_empty())
}

#[tauri::command]
pub fn ai_key_save(id: String, key: String) -> Result<(), String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("Key rỗng".into());
    }
    entry(&id)?.set_password(k).map_err(|e| e.to_string())
}

/// Mục nào đã có key (theo thứ tự `ids`).
#[tauri::command]
pub fn ai_key_has(ids: Vec<String>) -> Vec<bool> {
    ids.iter().map(|id| key_of(id).is_some()).collect()
}

#[tauri::command]
pub fn ai_key_forget(id: String) -> Result<(), String> {
    match entry(&id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

fn http() -> &'static reqwest::Client {
    static H: OnceLock<reqwest::Client> = OnceLock::new();
    H.get_or_init(|| reqwest::Client::builder().timeout(Duration::from_secs(20)).user_agent("Office Kit").build().unwrap_or_default())
}

/// Chỉ https (http chỉ cho máy cục bộ — vd. Ollama / LM Studio), không có thông tin đăng nhập trong URL.
pub(crate) fn check_base(base: &str) -> Result<String, String> {
    let b = base.trim().trim_end_matches('/');
    let lower = b.to_ascii_lowercase();
    let local = ["http://localhost", "http://127.0.0.1", "http://[::1]"].iter().any(|p| lower.starts_with(p));
    if !(lower.starts_with("https://") || local) || b.contains('@') || b.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Base URL phải là https:// (http chỉ cho localhost)".into());
    }
    Ok(b.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatProbe {
    ok: bool,
    /// Thời gian phản hồi (ms).
    ms: u64,
    /// Câu model trả lời (cắt ngắn) hoặc câu lỗi.
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyTest {
    /// Số model key này dùng được.
    models: usize,
    /// Vài tên model đầu (để người dùng nhận ra đúng tài khoản).
    sample: Vec<String>,
    /// Có model → đã thử hỏi một câu ngắn (key + model + hạn mức đều dùng được thật).
    chat: Option<ChatProbe>,
}

/// Lỗi HTTP gọn: mã + vài chữ đầu phản hồi, che key.
pub(crate) fn http_err(st: reqwest::StatusCode, body: &str, key: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    // OpenAI / Gemini đều có error.message
    let msg = v["error"]["message"].as_str().map(String::from).unwrap_or_else(|| body.chars().take(160).collect());
    format!("HTTP {} {}", st.as_u16(), msg.replace(key, "***").trim())
}

fn check_model(m: &str) -> Result<String, String> {
    let m = m.trim().trim_start_matches("models/");
    if m.is_empty() || m.len() > 120 || !m.chars().all(|c| c.is_ascii_alphanumeric() || "._:/-".contains(c)) || m.contains("..") {
        return Err("Tên model không hợp lệ".into());
    }
    Ok(m.to_string())
}

/// Hỏi một câu rất ngắn (max 8 token) để chắc key + model + hạn mức dùng được.
async fn chat_probe(base: &str, auth: &str, key: &str, model: &str) -> ChatProbe {
    let t0 = std::time::Instant::now();
    const PROMPT: &str = "Reply with just: OK";
    let res = async {
        let r = if auth == "query-key" {
            http()
                .post(format!("{base}/models/{model}:generateContent"))
                .query(&[("key", key)])
                .header("Content-Type", "application/json")
                .body(serde_json::json!({ "contents": [{ "parts": [{ "text": PROMPT }] }], "generationConfig": { "maxOutputTokens": 8 } }).to_string())
                .send()
                .await
        } else {
            http()
                .post(format!("{base}/chat/completions"))
                .bearer_auth(key)
                .header("Content-Type", "application/json")
                .body(serde_json::json!({ "model": model, "messages": [{ "role": "user", "content": PROMPT }], "max_tokens": 8 }).to_string())
                .send()
                .await
        }
        .map_err(|e| format!("Không kết nối được: {}", e.without_url()))?;
        let st = r.status();
        let body = r.text().await.map_err(|e| e.without_url().to_string())?;
        if !st.is_success() {
            return Err(http_err(st, &body, key));
        }
        let v: serde_json::Value = serde_json::from_str(&body).map_err(|_| "Phản hồi không phải JSON".to_string())?;
        let text = v["choices"][0]["message"]["content"]
            .as_str()
            .or_else(|| v["candidates"][0]["content"]["parts"][0]["text"].as_str())
            .unwrap_or("")
            .trim()
            .chars()
            .take(80)
            .collect::<String>();
        Ok(if text.is_empty() { "(trả lời rỗng)".to_string() } else { text })
    }
    .await;
    let ms = t0.elapsed().as_millis() as u64;
    match res {
        Ok(text) => ChatProbe { ok: true, ms, text },
        Err(text) => ChatProbe { ok: false, ms, text },
    }
}

/// Kiểm tra key: liệt kê model (key hợp lệ?) + nếu có `model` thì hỏi thử một câu (model dùng được, còn hạn mức?).
/// `key`: key vừa gõ (thử TRƯỚC khi lưu — không ghi đi đâu); không có thì lấy key đã lưu của mục `id` (`__NO_KEY__`).
/// `auth`: `bearer` (chuẩn OpenAI — DeepSeek, Groq, OpenRouter, Mistral…) | `query-key` (Google Gemini: `?key=`).
#[tauri::command]
pub async fn ai_key_test(id: String, base_url: String, auth: String, key: Option<String>, model: Option<String>) -> Result<KeyTest, String> {
    let key = match key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()) {
        Some(k) => k,
        None => key_of(&id).ok_or("__NO_KEY__")?,
    };
    let base = check_base(&base_url)?;
    let model = match model.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => Some(check_model(m)?),
        None => None,
    };
    let req = if auth == "query-key" {
        http().get(format!("{base}/models")).query(&[("key", key.as_str())])
    } else {
        http().get(format!("{base}/models")).bearer_auth(&key)
    };
    // reqwest có thể in URL kèm ?key= → bỏ URL khỏi câu lỗi.
    let r = req.send().await.map_err(|e| format!("Không kết nối được: {}", e.without_url()))?;
    let st = r.status();
    let body = r.text().await.map_err(|e| e.without_url().to_string())?;
    if !st.is_success() {
        return Err(http_err(st, &body, &key));
    }
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|_| "Phản hồi không phải JSON".to_string())?;
    // OpenAI: {data:[{id}]}; Gemini: {models:[{name:"models/gemini-…"}]}
    let list: Vec<String> = v["data"]
        .as_array()
        .map(|a| a.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect())
        .or_else(|| v["models"].as_array().map(|a| a.iter().filter_map(|m| m["name"].as_str().map(|n| n.trim_start_matches("models/").to_string())).collect()))
        .unwrap_or_default();
    let chat = match model {
        Some(m) => Some(chat_probe(&base, &auth, &key, &m).await),
        None => None,
    };
    Ok(KeyTest { models: list.len(), sample: list.into_iter().take(4).collect(), chat })
}

// ───────────────────────── nhập từ Dev Kit ─────────────────────────

/// Mục vừa nhập (không có key — key chỉ nằm ở keyring).
#[derive(Serialize, Debug, PartialEq)]
pub struct ImportedEntry {
    id: String,
    provider: String,
    label: String,
}

/// Nhà cung cấp theo tiền tố id (`gemini-j0z8yz` → `gemini`), lạ thì `custom`.
fn provider_of_id(id: &str) -> &'static str {
    let p = id.split('-').next().unwrap_or("");
    PROVIDERS.iter().find(|x| **x == p).copied().unwrap_or("custom")
}

/// id mới ngẫu nhiên kiểu Dev Kit: `<provider>-<6 ký tự>`.
fn new_id(provider: &str, taken: &HashSet<String>) -> String {
    let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) | 1;
    loop {
        // xorshift — chỉ cần khác nhau, không cần an toàn.
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let tail: String = (0..6).map(|i| char::from_digit(((seed >> (i * 5)) % 36) as u32, 36).unwrap_or('0')).collect();
        let id = format!("{provider}-{tail}");
        if !taken.contains(&id) {
            return id;
        }
    }
}

/// Chọn mục cần nhập từ danh sách `(id Dev Kit, key)`: bỏ key rỗng, bỏ key trùng (với nhau hoặc với key Office Kit
/// đã có), giữ id cũ nếu hợp lệ và chưa dùng, không thì tạo id mới. Trả `(id, provider, key)`.
fn plan_import(found: Vec<(String, String)>, existing_ids: &[String], existing_keys: &[String]) -> Vec<(String, &'static str, String)> {
    let mut taken: HashSet<String> = existing_ids.iter().cloned().collect();
    let mut seen: HashSet<String> = existing_keys.iter().map(|k| k.trim().to_string()).collect();
    let mut out = Vec::new();
    for (id, key) in found {
        let key = key.trim().to_string();
        if key.is_empty() || !seen.insert(key.clone()) {
            continue;
        }
        let provider = provider_of_id(&id);
        let id = if check_id(&id).is_ok() && !taken.contains(&id) { id } else { new_id(provider, &taken) };
        taken.insert(id.clone());
        out.push((id, provider, key));
    }
    out
}

/// Tên tài khoản của các key AI Dev Kit trong Windows Credential Manager (target keyring v3 = `<account>.<service>`).
#[cfg(windows)]
fn devkit_accounts() -> Vec<String> {
    use windows_sys::Win32::Security::Credentials::{CredEnumerateW, CredFree, CREDENTIALW, CRED_TYPE_GENERIC};
    let suffix = format!(".{DEVKIT_SERVICE}");
    let mut count: u32 = 0;
    let mut creds: *mut *mut CREDENTIALW = std::ptr::null_mut();
    let mut out = Vec::new();
    // SAFETY: CredEnumerateW cấp phát mảng con trỏ `count` phần tử, giải phóng bằng CredFree sau khi đọc xong.
    unsafe {
        if CredEnumerateW(std::ptr::null(), 0, &mut count, &mut creds) == 0 || creds.is_null() {
            return out;
        }
        for i in 0..count as usize {
            let c = *creds.add(i);
            if c.is_null() || (*c).Type != CRED_TYPE_GENERIC || (*c).TargetName.is_null() {
                continue;
            }
            let p = (*c).TargetName;
            let mut n = 0;
            while *p.add(n) != 0 {
                n += 1;
            }
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            if let Some(acc) = name.strip_suffix(&suffix) {
                if !acc.is_empty() {
                    out.push(acc.to_string());
                }
            }
        }
        CredFree(creds as *const _);
    }
    out.sort();
    out
}

#[cfg(not(windows))]
fn devkit_accounts() -> Vec<String> {
    Vec::new()
}

fn import_devkit(existing: Vec<String>) -> Result<Vec<ImportedEntry>, String> {
    let found: Vec<(String, String)> = devkit_accounts()
        .into_iter()
        .filter(|id| !existing.contains(id))
        .filter_map(|id| {
            let k = keyring::Entry::new(DEVKIT_SERVICE, &id).ok()?.get_password().ok()?;
            Some((id, k))
        })
        .collect();
    let have: Vec<String> = existing.iter().filter_map(|id| key_of(id)).collect();
    let mut out = Vec::new();
    for (id, provider, key) in plan_import(found, &existing, &have) {
        entry(&id)?.set_password(&key).map_err(|e| e.to_string())?;
        out.push(ImportedEntry { id, provider: provider.to_string(), label: String::new() });
    }
    Ok(out)
}

/// Chép key AI của Dev Kit (cùng máy) sang kho key Office Kit. `existing`: id các mục đã có trong danh sách
/// Office Kit (bỏ qua id trùng, bỏ key trùng). Trả các mục mới để UI thêm vào danh sách — KHÔNG kèm key.
/// Tên gợi nhớ / model của Dev Kit nằm trong dữ liệu WebView của nó → không lấy (model dùng gợi ý của nhà cung cấp).
#[tauri::command]
pub async fn ai_import_devkit(existing: Vec<String>) -> Result<Vec<ImportedEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || import_devkit(existing)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_bases() {
        assert!(check_id("groq-1a2b").is_ok());
        assert!(check_id("bad id").is_err() && check_id("").is_err());
        assert_eq!(check_base("https://api.groq.com/openai/v1/").unwrap(), "https://api.groq.com/openai/v1");
        assert!(check_base("http://localhost:11434/v1").is_ok());
        assert!(check_base("http://evil.com/v1").is_err());
        assert!(check_base("https://user:pw@x.com").is_err());
        assert_eq!(check_model("models/gemini-2.5-flash").unwrap(), "gemini-2.5-flash");
        assert!(check_model("deepseek/deepseek-chat-v3-0324:free").is_ok());
        assert!(check_model("../x").is_err() && check_model("a b").is_err());
    }

    #[test]
    fn providers_from_id() {
        assert_eq!(provider_of_id("gemini-j0z8yz"), "gemini");
        assert_eq!(provider_of_id("huggingface-abc"), "huggingface");
        assert_eq!(provider_of_id("custom-abc"), "custom");
        assert_eq!(provider_of_id("whatever"), "custom");
    }

    #[test]
    fn import_plan_dedupes() {
        let found = vec![
            ("gemini-aaaaaa".to_string(), "K1".to_string()),
            ("gemini-bbbbbb".to_string(), " K1 ".to_string()), // trùng key → bỏ
            ("groq-cccccc".to_string(), "K2".to_string()),     // id đã có ở Office Kit → id mới
            ("deepseek-dddddd".to_string(), "K3".to_string()), // key đã có ở Office Kit → bỏ
            ("bad id".to_string(), "K4".to_string()),          // id không hợp lệ → id mới
            ("mistral-eeeeee".to_string(), "  ".to_string()),  // key rỗng → bỏ
        ];
        let plan = plan_import(found, &["groq-cccccc".to_string()], &["K3".to_string()]);
        assert_eq!(plan.len(), 3);
        assert_eq!((plan[0].0.as_str(), plan[0].1, plan[0].2.as_str()), ("gemini-aaaaaa", "gemini", "K1"));
        assert_eq!(plan[1].1, "groq");
        assert!(plan[1].0.starts_with("groq-") && plan[1].0 != "groq-cccccc" && check_id(&plan[1].0).is_ok());
        assert_eq!(plan[2].1, "custom");
        assert!(plan[2].0.starts_with("custom-") && check_id(&plan[2].0).is_ok());
    }
}
