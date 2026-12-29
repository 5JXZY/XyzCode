//! 14-Channel Open-API Notification Dispatcher + Native OS Desktop Notifications (100% Pure Rust).

use crate::types::NotifyChannelConfig;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::Sha256;
use std::process::Command;
use std::time::{Duration, Instant};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotifyEventKind {
    L2Decision,
    TaskDone,
    HighStakes,
    BudgetOrOvertime,
    GitHubUrgent,
    GitHubDigest,
    SystemTest,
}

impl NotifyEventKind {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::L2Decision => "待拍板 (L2)",
            Self::TaskDone => "任务完工",
            Self::HighStakes => "高危拦截",
            Self::BudgetOrOvertime => "预算/超时预警",
            Self::GitHubUrgent => "GitHub P0 紧急",
            Self::GitHubDigest => "GitHub 防漏简报",
            Self::SystemTest => "系统自测",
        }
    }

    pub fn is_urgent(self) -> bool {
        matches!(self, Self::HighStakes | Self::BudgetOrOvertime | Self::GitHubUrgent)
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotifyPolicy {
    pub desktop_popup_enabled: bool,
    pub in_app_feed_enabled: bool,
    pub on_l2_decision: bool,
    pub on_task_done: bool,
    pub on_high_stakes: bool,
    pub on_budget_or_overtime: bool,
    #[serde(default = "default_true")]
    pub on_github_radar: bool,
    pub quiet_hours_enabled: bool,
    pub quiet_start_hour: u8,
    pub quiet_end_hour: u8,
    pub urgent_bypass_quiet: bool,
}

impl Default for NotifyPolicy {
    fn default() -> Self {
        Self {
            desktop_popup_enabled: true,
            in_app_feed_enabled: true,
            on_l2_decision: true,
            on_task_done: true,
            on_high_stakes: true,
            on_budget_or_overtime: true,
            on_github_radar: true,
            quiet_hours_enabled: false,
            quiet_start_hour: 23,
            quiet_end_hour: 8,
            urgent_bypass_quiet: true,
        }
    }
}

impl NotifyPolicy {
    pub fn is_event_subscribed(&self, kind: NotifyEventKind) -> bool {
        match kind {
            NotifyEventKind::L2Decision => self.on_l2_decision,
            NotifyEventKind::TaskDone => self.on_task_done,
            NotifyEventKind::HighStakes => self.on_high_stakes,
            NotifyEventKind::BudgetOrOvertime => self.on_budget_or_overtime,
            NotifyEventKind::GitHubUrgent | NotifyEventKind::GitHubDigest => self.on_github_radar,
            NotifyEventKind::SystemTest => true,
        }
    }

    pub fn is_in_quiet_hours(&self, local_hour: u8) -> bool {
        if !self.quiet_hours_enabled {
            return false;
        }
        let h = local_hour % 24;
        let s = self.quiet_start_hour % 24;
        let e = self.quiet_end_hour % 24;
        if s == e {
            return false;
        }
        if s < e {
            h >= s && h < e
        } else {
            // Overnight span e.g. 23:00 -> 08:00
            h >= s || h < e
        }
    }

    /// Returns `(should_push_external_or_popup, reason_label)`.
    pub fn should_interrupt(&self, kind: NotifyEventKind, local_hour: u8) -> (bool, &'static str) {
        if !self.is_event_subscribed(kind) {
            return (false, "该事件类型未订阅");
        }
        if self.is_in_quiet_hours(local_hour) {
            if kind.is_urgent() && self.urgent_bypass_quiet {
                return (true, "高危事件穿透免打扰时段");
            }
            return (false, "当前处于免打扰时段，已静默收入站内箱");
        }
        (true, "正常推送")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRecord {
    pub id: String,
    pub kind: NotifyEventKind,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub read: bool,
    pub suppressed_by_quiet: bool,
    pub delivery_results: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ChannelSpec {
    pub channel_type: &'static str,
    pub label: &'static str,
    pub supports_two_way: bool,
    pub hint: &'static str,
    pub fields: &'static [(&'static str, &'static str, bool)], // (key, label, is_secret)
}

pub fn all_channel_specs() -> &'static [ChannelSpec] {
    &[
        ChannelSpec {
            channel_type: "feishu",
            label: "飞书 / Lark 机器人",
            supports_two_way: false,
            hint: "群设置 -> 群机器人 -> 添加自定义机器人，复制 Webhook（支持 HMAC 签名校验）",
            fields: &[("webhookUrl", "Webhook URL", false), ("secret", "签名 Secret（可选）", true)],
        },
        ChannelSpec {
            channel_type: "wecom",
            label: "企业微信机器人",
            supports_two_way: false,
            hint: "企微群 -> 添加群机器人，复制 Webhook URL",
            fields: &[("webhookUrl", "Webhook URL", false)],
        },
        ChannelSpec {
            channel_type: "dingtalk",
            label: "钉钉自定义机器人",
            supports_two_way: false,
            hint: "钉钉群 -> 智能群助手 -> 复制 Webhook 与加签 Secret",
            fields: &[("webhookUrl", "Webhook URL", false), ("secret", "加签 Secret", true)],
        },
        ChannelSpec {
            channel_type: "qq_official",
            label: "QQ 官方机器人",
            supports_two_way: true,
            hint: "QQ 开放平台获取 AppID + ClientSecret，支持免公网 IP 双向审批",
            fields: &[("appId", "AppID", false), ("clientSecret", "ClientSecret", true), ("targetId", "目标 OpenID / 群 ID", false)],
        },
        ChannelSpec {
            channel_type: "qq_onebot",
            label: "QQ OneBot v11",
            supports_two_way: true,
            hint: "兼容 NapCat / LLOneBot / Lagrange 本地 HTTP 服务",
            fields: &[("httpUrl", "HTTP 地址", false), ("targetId", "QQ 号 / 群号", false), ("accessToken", "Token（可选）", true)],
        },
        ChannelSpec {
            channel_type: "telegram",
            label: "Telegram Bot",
            supports_two_way: true,
            hint: "@BotFather 获取 Bot Token 与 Chat ID",
            fields: &[("botToken", "Bot Token", true), ("chatId", "Chat ID", false)],
        },
        ChannelSpec {
            channel_type: "discord",
            label: "Discord Webhook",
            supports_two_way: false,
            hint: "频道设置 -> 整合 -> Webhook",
            fields: &[("webhookUrl", "Webhook URL", false)],
        },
        ChannelSpec {
            channel_type: "slack",
            label: "Slack Webhook",
            supports_two_way: false,
            hint: "Slack Incoming Webhooks URL",
            fields: &[("webhookUrl", "Webhook URL", false)],
        },
        ChannelSpec {
            channel_type: "bark",
            label: "Bark (iOS 强提醒)",
            supports_two_way: false,
            hint: "填入 Bark 推送地址（含 DeviceKey）",
            fields: &[("serverUrl", "Bark URL", false)],
        },
        ChannelSpec {
            channel_type: "serverchan",
            label: "Server酱 (微信)",
            supports_two_way: false,
            hint: "sct.ftqq.com 获取 SendKey",
            fields: &[("sendKey", "SendKey", true)],
        },
        ChannelSpec {
            channel_type: "pushplus",
            label: "PushPlus (微信)",
            supports_two_way: false,
            hint: "pushplus.plus 获取 Token",
            fields: &[("token", "Token", true)],
        },
        ChannelSpec {
            channel_type: "ntfy",
            label: "ntfy 自建推送",
            supports_two_way: false,
            hint: "填入 ntfy Topic URL",
            fields: &[("topicUrl", "Topic URL", false), ("token", "Token（可选）", true)],
        },
        ChannelSpec {
            channel_type: "email",
            label: "邮件 Webhook / SMTP 中继",
            supports_two_way: false,
            hint: "填入邮件网关或 Webhook 地址与收件邮箱",
            fields: &[("url", "邮件网关 URL", false), ("to", "收件邮箱", false), ("token", "密钥（可选）", true)],
        },
        ChannelSpec {
            channel_type: "webhook",
            label: "通用自定义 Webhook",
            supports_two_way: false,
            hint: "POST JSON 载荷（自动携带 X-XyzCode-Signature HMAC-SHA256）",
            fields: &[("url", "Webhook URL", false), ("secret", "HMAC Secret（可选）", true)],
        },
    ]
}

fn hmac_sha256_b64(key: &[u8], msg: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC key");
    mac.update(msg);
    BASE64.encode(mac.finalize().into_bytes())
}

/// Encodes non-ASCII or control-char header values using RFC 2047 UTF-8 Base64 (`=?UTF-8?B?...?=`)
/// so HTTP header builders (e.g. `ntfy` Title) never reject Chinese titles.
pub(crate) fn encode_rfc2047_header(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect();
    if clean.is_ascii() {
        clean
    } else {
        format!("=?UTF-8?B?{}?=", BASE64.encode(clean.as_bytes()))
    }
}

pub async fn send_channel_message(ch: &NotifyChannelConfig, title: &str, body: &str) -> Result<String, String> {
    let t0 = Instant::now();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;
    let text = format!("【XyzCode】{}\n{}", title, body);

    let resp = match ch.channel_type.as_str() {
        "feishu" => {
            let url = ch.config.get("webhookUrl").cloned().unwrap_or_default();
            if url.is_empty() {
                return Err("缺少飞书 webhookUrl".into());
            }
            let mut payload = json!({ "msg_type": "text", "content": { "text": text } });
            if let Some(sec) = ch.config.get("secret").filter(|s| !s.trim().is_empty()) {
                let ts = Utc::now().timestamp().to_string();
                let key_str = format!("{}\n{}", ts, sec.trim());
                let sign = hmac_sha256_b64(key_str.as_bytes(), b"");
                payload["timestamp"] = json!(ts);
                payload["sign"] = json!(sign);
            }
            client.post(&url).json(&payload).send().await
        }
        "wecom" => {
            let url = ch.config.get("webhookUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少企业微信 webhookUrl".into());
            }
            client
                .post(url.trim())
                .json(&json!({ "msgtype": "markdown", "markdown": { "content": text } }))
                .send()
                .await
        }
        "dingtalk" => {
            let mut url = ch.config.get("webhookUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少钉钉 webhookUrl".into());
            }
            if let Some(sec) = ch.config.get("secret").filter(|s| !s.trim().is_empty()) {
                let ts = Utc::now().timestamp_millis();
                let to_sign = format!("{}\n{}", ts, sec.trim());
                let sign = hmac_sha256_b64(sec.trim().as_bytes(), to_sign.as_bytes());
                let encoded = sign
                    .replace('+', "%2B")
                    .replace('/', "%2F")
                    .replace('=', "%3D");
                let sep = if url.contains('?') { '&' } else { '?' };
                url = format!("{}{}timestamp={}&sign={}", url.trim(), sep, ts, encoded);
            }
            client
                .post(url.trim())
                .json(&json!({ "msgtype": "text", "text": { "content": text } }))
                .send()
                .await
        }
        "qq_official" => {
            let app_id = ch.config.get("appId").cloned().unwrap_or_default();
            let secret = ch.config.get("clientSecret").cloned().unwrap_or_default();
            let target = ch.config.get("targetId").cloned().unwrap_or_default();
            if app_id.trim().is_empty() || secret.trim().is_empty() || target.trim().is_empty() {
                return Err("缺少 QQ 官方机器人 appId / clientSecret / targetId".into());
            }
            let tok_resp = client
                .post("https://bots.qq.com/app/getAppAccessToken")
                .json(&json!({ "appId": app_id.trim(), "clientSecret": secret.trim() }))
                .send()
                .await
                .map_err(|e| format!("获取 QQ AccessToken 失败: {}", e))?;
            let tok_json: serde_json::Value = tok_resp.json().await.unwrap_or_default();
            let access_token = tok_json
                .get("access_token")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if access_token.is_empty() {
                return Err("QQ AccessToken 返回为空，请检查 AppID 与 ClientSecret".into());
            }
            let url = format!("https://api.sgroup.qq.com/v2/users/{}/messages", target.trim());
            client
                .post(&url)
                .header("Authorization", format!("QQBot {}", access_token))
                .json(&json!({ "content": text, "msg_type": 0 }))
                .send()
                .await
        }
        "telegram" => {
            let tok = ch.config.get("botToken").cloned().unwrap_or_default();
            let cid = ch.config.get("chatId").cloned().unwrap_or_default();
            if tok.trim().is_empty() || cid.trim().is_empty() {
                return Err("缺少 Telegram botToken 或 chatId".into());
            }
            let url = format!("https://api.telegram.org/bot{}/sendMessage", tok.trim());
            client.post(&url).json(&json!({ "chat_id": cid.trim(), "text": text })).send().await
        }
        "discord" => {
            let url = ch.config.get("webhookUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少 Discord webhookUrl".into());
            }
            client.post(url.trim()).json(&json!({ "content": text })).send().await
        }
        "slack" => {
            let url = ch.config.get("webhookUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少 Slack webhookUrl".into());
            }
            client.post(url.trim()).json(&json!({ "text": text })).send().await
        }
        "bark" => {
            let url = ch.config.get("serverUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少 Bark serverUrl".into());
            }
            client.post(url.trim()).json(&json!({ "title": title, "body": body })).send().await
        }
        "serverchan" => {
            let key = ch.config.get("sendKey").cloned().unwrap_or_default();
            if key.trim().is_empty() {
                return Err("缺少 Server酱 sendKey".into());
            }
            let url = format!("https://sctapi.ftqq.com/{}.send", key.trim());
            client.post(&url).json(&json!({ "title": title, "desp": body })).send().await
        }
        "pushplus" => {
            let tok = ch.config.get("token").cloned().unwrap_or_default();
            if tok.trim().is_empty() {
                return Err("缺少 PushPlus token".into());
            }
            client
                .post("https://www.pushplus.plus/send")
                .json(&json!({ "token": tok.trim(), "title": title, "content": body }))
                .send()
                .await
        }
        "ntfy" => {
            let url = ch.config.get("topicUrl").cloned().unwrap_or_default();
            if url.trim().is_empty() {
                return Err("缺少 ntfy topicUrl".into());
            }
            let encoded_title = encode_rfc2047_header(title);
            let mut r = client
                .post(url.trim())
                .header("Title", encoded_title)
                .body(body.to_string());
            if let Some(tok) = ch.config.get("token").filter(|s| !s.trim().is_empty()) {
                r = r.bearer_auth(tok.trim());
            }
            r.send().await
        }
        "email" => {
            let url = ch.config.get("url").cloned().unwrap_or_default();
            let to = ch.config.get("to").cloned().unwrap_or_default();
            if url.trim().is_empty() || to.trim().is_empty() {
                return Err("缺少邮件网关 url 或收件邮箱 to".into());
            }
            let payload = json!({
                "to": to.trim(),
                "subject": title,
                "title": title,
                "body": body,
                "text": text,
                "ts": Utc::now().to_rfc3339()
            });
            let mut r = client.post(url.trim()).json(&payload);
            if let Some(tok) = ch.config.get("token").filter(|s| !s.trim().is_empty()) {
                r = r.bearer_auth(tok.trim());
            }
            r.send().await
        }
        "qq_onebot" => {
            let base = ch.config.get("httpUrl").cloned().unwrap_or_default();
            let target = ch.config.get("targetId").cloned().unwrap_or_default();
            if base.trim().is_empty() || target.trim().is_empty() {
                return Err("缺少 QQ OneBot httpUrl 或 targetId".into());
            }
            let url = format!("{}/send_private_msg", base.trim().trim_end_matches('/'));
            let mut r = client.post(&url).json(&json!({ "user_id": target.trim(), "message": text }));
            if let Some(tok) = ch.config.get("accessToken").filter(|s| !s.trim().is_empty()) {
                r = r.bearer_auth(tok.trim());
            }
            r.send().await
        }
        _ => {
            let url = ch.config.get("url").or_else(|| ch.config.get("webhookUrl")).cloned().unwrap_or_default();
            if url.is_empty() {
                return Err("缺少目标 URL".into());
            }
            let payload_str = json!({ "title": title, "body": body, "ts": Utc::now().to_rfc3339() }).to_string();
            let mut r = client
                .post(&url)
                .header("Content-Type", "application/json")
                .body(payload_str.clone());
            if let Some(sec) = ch.config.get("secret").filter(|s| !s.trim().is_empty()) {
                let sig = hmac_sha256_b64(sec.trim().as_bytes(), payload_str.as_bytes());
                r = r.header("X-XyzCode-Signature", sig);
            }
            r.send().await
        }
    }
    .map_err(|e| format!("推送请求失败: {}", e))?;

    let ms = t0.elapsed().as_millis();
    if resp.status().is_success() {
        Ok(format!("推送成功 ({}ms)", ms))
    } else {
        Err(format!("HTTP {} ({}ms)", resp.status().as_u16(), ms))
    }
}

/// Zero-dependency native OS desktop popup notification (strictly sanitized against shell/XML injection).
pub fn send_desktop_popup(title: &str, body: &str) -> Result<(), String> {
    let sanitize = |s: &str, max_len: usize| -> String {
        s.chars()
            .map(|c| match c {
                '\'' | '"' | '`' | '$' | ';' | '<' | '>' | '\r' | '\n' | '\\' => ' ',
                _ => c,
            })
            .take(max_len)
            .collect()
    };
    let clean_t = sanitize(title, 80);
    let clean_b = sanitize(body, 160);

    #[cfg(target_os = "windows")]
    {
        let ps = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             $t = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
             $n = $t.GetElementsByTagName('text'); \
             $n.Item(0).AppendChild($t.CreateTextNode('{}')) | Out-Null; \
             $n.Item(1).AppendChild($t.CreateTextNode('{}')) | Out-Null; \
             $toast = [Windows.UI.Notifications.ToastNotification]::new($t); \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('XyzCode').Show($toast)",
            clean_t, clean_b
        );
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .spawn();
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!("display notification \"{}\" with title \"{}\"", clean_b, clean_t);
        let _ = Command::new("osascript").args(["-e", &script]).spawn();
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("notify-send").args([&clean_t, &clean_b]).spawn();
        Ok(())
    }
}
