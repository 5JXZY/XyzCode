//! XyzCode Encrypted Local Secrets Vault & Static Least-Privilege Shell Secret Injection.
//!
//! Security architecture (100% Pure Rust, zero external crypto bloat):
//! - Key derivation: PBKDF2-HMAC-SHA256 (60,000 iterations, random 16-byte CSPRNG salt).
//! - Encryption at rest: Encrypt-then-MAC using HMAC-SHA256-CTR keystream (independent enc_key & mac_key
//!   derived via domain-separated HMAC-SHA256) + 256-bit HMAC-SHA256 authentication tag with constant-time compare.
//! - Least-privilege Shell injection: statically parses shell commands for explicit `$XYZ_SECRET_<NAME>`,
//!   `${XYZ_SECRET_<NAME>}`, `%XYZ_SECRET_<NAME>%`, or `$env:XYZ_SECRET_<NAME>` references and injects ONLY
//!   the explicitly referenced unlocked secrets into that single child process environment.
//! - Storage Privacy Fence: hard-blocks AI file/shell tools from reading sensitive host state files
//!   (`secrets.vault`, `api-tokens.json`, `remote-pairing.json`, `focusdeck.sqlite`).

use anyhow::{anyhow, Context, Result};
use base64::Engine;
use chrono::Utc;
use hmac::{Hmac, Mac};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

const PBKDF2_ITERATIONS: u32 = 60_000;
const VAULT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretMetadata {
    pub name: String,
    pub note: String,
    pub updated_at: String,
    pub masked_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SecretRecord {
    value: String,
    #[serde(default)]
    note: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct VaultPayload {
    entries: BTreeMap<String, SecretRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EncryptedVaultFile {
    version: u32,
    kdf: String,
    iterations: u32,
    salt_b64: String,
    nonce_b64: String,
    ciphertext_b64: String,
    mac_b64: String,
    updated_at: String,
}

/// In-memory handle to the encrypted local secrets vault.
/// When locked, `unlocked_entries` and `derived_master_key` are cleared from memory.
pub struct SecretsVault {
    path: PathBuf,
    master_key: Option<[u8; 32]>,
    salt: Option<[u8; 16]>,
    entries: BTreeMap<String, SecretRecord>,
}

impl SecretsVault {
    pub fn open_locked(state_dir: &Path) -> Self {
        Self {
            path: state_dir.join("secrets.vault"),
            master_key: None,
            salt: None,
            entries: BTreeMap::new(),
        }
    }

    pub fn vault_path(&self) -> &Path {
        &self.path
    }

    pub fn exists_on_disk(&self) -> bool {
        self.path.exists()
    }

    pub fn is_unlocked(&self) -> bool {
        self.master_key.is_some()
    }

    /// Host-internal read of a single unlocked secret value (never exposed to LLM tools).
    pub fn get_secret_value(&self, name: &str) -> Option<&str> {
        if !self.is_unlocked() {
            return None;
        }
        let key = normalize_secret_name(name).ok()?;
        self.entries.get(&key).map(|r| r.value.as_str())
    }

    /// Initializes a brand-new encrypted vault or unlocks an existing vault using `passphrase`.
    pub fn init_or_unlock(&mut self, passphrase: &str) -> Result<usize> {
        let pass = passphrase.trim();
        if pass.len() < 4 {
            return Err(anyhow!("保险箱主口令至少需要 4 个字符"));
        }

        if !self.path.exists() {
            let salt = random_bytes_16();
            let key = pbkdf2_hmac_sha256(pass.as_bytes(), &salt, PBKDF2_ITERATIONS);
            self.salt = Some(salt);
            self.master_key = Some(key);
            self.entries.clear();
            self.persist()?;
            return Ok(0);
        }

        let raw = std::fs::read_to_string(&self.path)
            .with_context(|| format!("读取加密保险箱失败: {}", self.path.display()))?;
        let env: EncryptedVaultFile =
            serde_json::from_str(&raw).context("保险箱文件格式损坏")?;
        if env.version != VAULT_VERSION {
            return Err(anyhow!("不支持的保险箱版本: {}", env.version));
        }

        let b64 = base64::engine::general_purpose::STANDARD;
        let salt_vec = b64.decode(&env.salt_b64).context("salt 解码失败")?;
        let nonce_vec = b64.decode(&env.nonce_b64).context("nonce 解码失败")?;
        let ct = b64.decode(&env.ciphertext_b64).context("密文解码失败")?;
        let mac = b64.decode(&env.mac_b64).context("MAC 解码失败")?;
        if salt_vec.len() != 16 || nonce_vec.len() != 16 || mac.len() != 32 {
            return Err(anyhow!("保险箱加密头长度异常"));
        }
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&salt_vec);
        let mut nonce = [0u8; 16];
        nonce.copy_from_slice(&nonce_vec);

        let key = pbkdf2_hmac_sha256(pass.as_bytes(), &salt, env.iterations.max(10_000));
        let plaintext = decrypt_aead(&key, &nonce, &ct, &mac)
            .map_err(|_| anyhow!("主口令错误或保险箱密文已被篡改"))?;
        let payload: VaultPayload =
            serde_json::from_slice(&plaintext).context("解密后的数据结构损坏")?;

        self.salt = Some(salt);
        self.master_key = Some(key);
        self.entries = payload.entries;
        Ok(self.entries.len())
    }

    /// Locks the vault and zeroes the in-memory key, salt & plaintext secret values cleanly (100% safe Rust).
    pub fn lock(&mut self) {
        if let Some(ref mut k) = self.master_key {
            k.fill(0);
        }
        if let Some(ref mut s) = self.salt {
            s.fill(0);
        }
        self.master_key = None;
        self.salt = None;
        for (_, mut rec) in std::mem::take(&mut self.entries) {
            let mut val_bytes = std::mem::take(&mut rec.value).into_bytes();
            val_bytes.fill(0);
            let mut note_bytes = std::mem::take(&mut rec.note).into_bytes();
            note_bytes.fill(0);
        }
    }

    /// Stores or updates a secret under normalized uppercase identifier `XYZ_SECRET_<NAME>` (stored as `<NAME>`).
    pub fn set_secret(&mut self, raw_name: &str, value: &str, note: &str) -> Result<SecretMetadata> {
        if !self.is_unlocked() {
            return Err(anyhow!("秘密保险箱当前处于锁定状态，请先输入主口令解锁"));
        }
        let name = normalize_secret_name(raw_name)?;
        let val = value.trim();
        if val.is_empty() {
            return Err(anyhow!("秘密值不能为空"));
        }
        let rec = SecretRecord {
            value: val.to_string(),
            note: note.trim().to_string(),
            updated_at: Utc::now().to_rfc3339(),
        };
        let meta = SecretMetadata {
            name: name.clone(),
            note: rec.note.clone(),
            updated_at: rec.updated_at.clone(),
            masked_preview: mask_secret_preview(&rec.value),
        };
        self.entries.insert(name, rec);
        self.persist()?;
        Ok(meta)
    }

    pub fn delete_secret(&mut self, raw_name: &str) -> Result<bool> {
        if !self.is_unlocked() {
            return Err(anyhow!("秘密保险箱当前处于锁定状态，请先解锁"));
        }
        let name = normalize_secret_name(raw_name)?;
        let removed = self.entries.remove(&name).is_some();
        if removed {
            self.persist()?;
        }
        Ok(removed)
    }

    /// Lists ONLY safe metadata (name, note, masked preview). Plaintext is NEVER exposed to UI lists/AI/API!
    pub fn list_meta(&self) -> Vec<SecretMetadata> {
        self.entries
            .iter()
            .map(|(name, rec)| SecretMetadata {
                name: name.clone(),
                note: rec.note.clone(),
                updated_at: rec.updated_at.clone(),
                masked_preview: mask_secret_preview(&rec.value),
            })
            .collect()
    }

    /// Resolves ONLY the secrets explicitly referenced in `command` (`$XYZ_SECRET_<NAME>`, etc.).
    /// Returns a map of `("XYZ_SECRET_<NAME>", plaintext)` to inject into a single child shell process.
    pub fn resolve_referenced_for_shell(&self, command: &str) -> HashMap<String, String> {
        let mut injected = HashMap::new();
        if !self.is_unlocked() {
            return injected;
        }
        for name in extract_referenced_secrets(command) {
            if let Some(rec) = self.entries.get(&name) {
                injected.insert(format!("XYZ_SECRET_{}", name), rec.value.clone());
            }
        }
        injected
    }

    fn persist(&self) -> Result<()> {
        let key = self
            .master_key
            .ok_or_else(|| anyhow!("保险箱未解锁，无法落盘"))?;
        let salt = self.salt.unwrap_or_else(random_bytes_16);
        let nonce = random_bytes_16();
        let payload = VaultPayload {
            entries: self.entries.clone(),
        };
        let plaintext = serde_json::to_vec(&payload)?;
        let (ct, mac) = encrypt_aead(&key, &nonce, &plaintext);

        let b64 = base64::engine::general_purpose::STANDARD;
        let file = EncryptedVaultFile {
            version: VAULT_VERSION,
            kdf: "pbkdf2-hmac-sha256".into(),
            iterations: PBKDF2_ITERATIONS,
            salt_b64: b64.encode(salt),
            nonce_b64: b64.encode(nonce),
            ciphertext_b64: b64.encode(ct),
            mac_b64: b64.encode(mac),
            updated_at: Utc::now().to_rfc3339(),
        };
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("vault.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&file)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

impl Drop for SecretsVault {
    fn drop(&mut self) {
        self.lock();
    }
}

/// Normalizes a secret name into uppercase ASCII `[A-Z0-9_]` (stripping any leading `XYZ_SECRET_`).
pub fn normalize_secret_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim().to_ascii_uppercase();
    let stripped = trimmed
        .strip_prefix("XYZ_SECRET_")
        .unwrap_or(&trimmed)
        .to_string();
    if stripped.is_empty() || stripped.len() > 48 {
        return Err(anyhow!("密钥名称长度需为 1..=48 个字符"));
    }
    if !stripped
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    {
        return Err(anyhow!(
            "密钥名称仅允许字母、数字与下划线（如 OPENAI_KEY、DEPLOY_TOKEN）"
        ));
    }
    Ok(stripped)
}

/// Statically extracts all explicitly referenced secret names (`$XYZ_SECRET_FOO`, `${XYZ_SECRET_FOO}`,
/// `%XYZ_SECRET_FOO%`, `$env:XYZ_SECRET_FOO`) from a shell command string.
pub fn extract_referenced_secrets(command: &str) -> BTreeSet<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(
            r"(?:\$\{|\$|%|\$env:|\$ENV:)XYZ_SECRET_([A-Za-z0-9_]{1,48})(?:\}|%)?",
        )
        .unwrap()
    });
    let mut set = BTreeSet::new();
    for cap in re.captures_iter(command) {
        if let Some(m) = cap.get(1) {
            set.insert(m.as_str().to_ascii_uppercase());
        }
    }
    set
}

/// Hard Storage Privacy Fence: returns `Some(reason)` if a path or command targets protected XyzCode host state
/// (including custom `XYZCODE_STATE_DIR` / `FOCUSDECK_STATE_DIR` directories!).
pub fn check_storage_privacy_fence(text_or_path: &str) -> Option<String> {
    let low = text_or_path.to_ascii_lowercase().replace('\\', "/");
    let fenced = [
        ("secrets.vault", "加密秘密保险箱文件 (secrets.vault)"),
        ("api-tokens.json", "本地网关令牌哈希表 (api-tokens.json)"),
        ("remote-pairing.json", "远程加密配对密钥表 (remote-pairing.json)"),
        ("focusdeck.sqlite", "XyzCode 核心数据库"),
        (".focusdeck-studio-rs/", "XyzCode 受保护状态目录"),
    ];
    for (needle, label) in fenced {
        if low.contains(needle) {
            return Some(format!("存储隐私护栏拦截：禁止 AI 工具直接访问 {}", label));
        }
    }
    for env_key in ["XYZCODE_STATE_DIR", "FOCUSDECK_STATE_DIR"] {
        if let Ok(custom) = std::env::var(env_key) {
            let norm = custom
                .trim()
                .trim_end_matches(['/', '\\'])
                .to_ascii_lowercase()
                .replace('\\', "/");
            if norm.len() >= 4 && low.contains(&norm) {
                return Some(format!("存储隐私护栏拦截：禁止 AI 工具直接访问受保护状态目录 ({})", env_key));
            }
        }
    }
    None
}

fn mask_secret_preview(val: &str) -> String {
    let chars: Vec<char> = val.chars().collect();
    if chars.len() <= 6 {
        "••••••".into()
    } else {
        let head: String = chars[..2].iter().collect();
        let tail: String = chars[chars.len() - 2..].iter().collect();
        format!("{}••••{}", head, tail)
    }
}

fn random_bytes_16() -> [u8; 16] {
    *Uuid::new_v4().as_bytes()
}

/// Pure-Rust RFC 2898 PBKDF2-HMAC-SHA256 producing a 32-byte key.
fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut u = {
        let mut mac = HmacSha256::new_from_slice(password).expect("HMAC key");
        mac.update(salt);
        mac.update(&1u32.to_be_bytes());
        let res = mac.finalize().into_bytes();
        let mut out = [0u8; 32];
        out.copy_from_slice(&res);
        out
    };
    let mut dk = u;
    for _ in 1..iterations {
        let mut mac = HmacSha256::new_from_slice(password).expect("HMAC key");
        mac.update(&u);
        let res = mac.finalize().into_bytes();
        u.copy_from_slice(&res);
        for i in 0..32 {
            dk[i] ^= u[i];
        }
    }
    dk
}

fn derive_subkey(master: &[u8; 32], domain: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(master).expect("HMAC key");
    mac.update(domain);
    let res = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&res);
    out
}

fn xor_keystream(enc_key: &[u8; 32], nonce: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut counter: u64 = 0;
    let mut offset = 0;
    while offset < data.len() {
        let mut mac = HmacSha256::new_from_slice(enc_key).expect("HMAC key");
        mac.update(b"xyzcode-vault-ctr-v1");
        mac.update(nonce);
        mac.update(&counter.to_be_bytes());
        let block = mac.finalize().into_bytes();
        let take = (data.len() - offset).min(32);
        for i in 0..take {
            out.push(data[offset + i] ^ block[i]);
        }
        offset += take;
        counter = counter.wrapping_add(1);
    }
    out
}

fn compute_mac(mac_key: &[u8; 32], nonce: &[u8; 16], ciphertext: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(mac_key).expect("HMAC key");
    mac.update(b"xyzcode-vault-mac-v1");
    mac.update(nonce);
    mac.update(&(ciphertext.len() as u64).to_be_bytes());
    mac.update(ciphertext);
    let res = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&res);
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn encrypt_aead(master_key: &[u8; 32], nonce: &[u8; 16], plaintext: &[u8]) -> (Vec<u8>, [u8; 32]) {
    let enc_key = derive_subkey(master_key, b"enc");
    let mac_key = derive_subkey(master_key, b"mac");
    let ct = xor_keystream(&enc_key, nonce, plaintext);
    let tag = compute_mac(&mac_key, nonce, &ct);
    (ct, tag)
}

fn decrypt_aead(
    master_key: &[u8; 32],
    nonce: &[u8; 16],
    ciphertext: &[u8],
    expected_mac: &[u8],
) -> Result<Vec<u8>> {
    let enc_key = derive_subkey(master_key, b"enc");
    let mac_key = derive_subkey(master_key, b"mac");
    let actual_mac = compute_mac(&mac_key, nonce, ciphertext);
    if !constant_time_eq(&actual_mac, expected_mac) {
        return Err(anyhow!("MAC verification failed"));
    }
    Ok(xor_keystream(&enc_key, nonce, ciphertext))
}

/// SHA-256 hex digest utility shared across gateway token hashing & fingerprint checks.
pub fn sha256_hex(input: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input);
    let bytes = hasher.finalize();
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}
