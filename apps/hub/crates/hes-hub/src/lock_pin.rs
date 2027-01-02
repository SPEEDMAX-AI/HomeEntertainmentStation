//! 开机锁屏的状态与 PIN（`V0.2-WIRE §6`）。**默认关**：新库和老库迁移后都是 `enabled=false`，
//! 所以 v0.1 的验收 10（从不用遥控器输密码）不受影响，`Restore defaults` 也不碰它。
//!
//! 安全约定：PIN 只存**加盐哈希**，明文不进文件、不进日志、不进任何响应；错误次数由 hub 数
//! （壳不自己数），连错 5 次回 429 + `retryAfterMs`。
//!
//! 「什么时候锁」只用一条最简规则（不开新状态机）：`locked = enabled && pinSet && !unlocked`，
//! 其中 `unlocked` 只活在本进程里——`POST /v1/lock/unlock` 成功后为 true，hub 重启（= 壳
//! 启动）后回到 false，于是「壳启动才锁」自然成立，唤醒/重绘都不会重新上锁。

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// 连错几次开始限流。
pub const MAX_FAILURES: u32 = 5;
/// 限流窗口：这段时间内再试一律 429。
pub const RETRY_AFTER_MS: u64 = 30_000;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LockFile {
    #[serde(default)]
    enabled: bool,
    /// 加盐哈希（`sha256(salt:pin)` 的十六进制）。
    #[serde(default)]
    pin_hash: Option<String>,
    #[serde(default)]
    salt: Option<String>,
}

pub struct LockStore {
    path: PathBuf,
    file: LockFile,
    unlocked: bool,
    failures: u32,
    retry_at: Option<Instant>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnlockError {
    WrongPin,
    TooManyTries { retry_after_ms: u64 },
}

impl LockStore {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join("lock.json");
        let file = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        LockStore {
            path,
            file,
            unlocked: false,
            failures: 0,
            retry_at: None,
        }
    }

    pub fn state(&self) -> hes_proto::LockState {
        let pin_set = self.file.pin_hash.is_some() && self.file.salt.is_some();
        hes_proto::LockState {
            enabled: self.file.enabled,
            pin_set,
            locked: self.file.enabled && pin_set && !self.unlocked,
        }
    }

    /// `PUT /v1/lock { enabled }`：没有 PIN 时不能开。
    pub fn set_enabled(&mut self, enabled: bool) -> Result<(), hes_http::ApiError> {
        if enabled && !self.state().pin_set {
            return Err(hes_http::ApiError::new(
                hes_proto::ErrorCode::SessionConflict,
                "no PIN is set yet, so the lock screen can’t be turned on",
            ));
        }
        self.file.enabled = enabled;
        if !enabled {
            self.unlocked = false;
        }
        self.save()
    }

    /// `PUT /v1/lock/pin { pin }`：4 位数字，只写加盐哈希。
    pub fn set_pin(&mut self, pin: &str) -> Result<(), hes_http::ApiError> {
        if pin.len() != 4 || !pin.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(hes_http::ApiError::new(
                hes_proto::ErrorCode::InvalidArgument,
                "the PIN must be 4 digits",
            ));
        }
        let salt = fresh_salt();
        self.file.salt = Some(salt.clone());
        self.file.pin_hash = Some(hash_pin(&salt, pin));
        self.failures = 0;
        self.retry_at = None;
        self.save()
    }

    /// `POST /v1/lock/unlock { pin }`。
    pub fn unlock(&mut self, pin: &str) -> Result<(), UnlockError> {
        if let Some(retry_at) = self.retry_at {
            let now = Instant::now();
            if now < retry_at {
                return Err(UnlockError::TooManyTries {
                    retry_after_ms: (retry_at - now).as_millis() as u64,
                });
            }
            self.retry_at = None;
            self.failures = 0;
        }
        let (Some(salt), Some(expected)) = (&self.file.salt, &self.file.pin_hash) else {
            return Err(UnlockError::WrongPin);
        };
        if hash_pin(salt, pin) == *expected {
            self.unlocked = true;
            self.failures = 0;
            return Ok(());
        }
        self.failures += 1;
        if self.failures >= MAX_FAILURES {
            self.retry_at = Some(Instant::now() + Duration::from_millis(RETRY_AFTER_MS));
            return Err(UnlockError::TooManyTries {
                retry_after_ms: RETRY_AFTER_MS,
            });
        }
        Err(UnlockError::WrongPin)
    }

    fn save(&self) -> Result<(), hes_http::ApiError> {
        let text = serde_json::to_string_pretty(&self.file).map_err(|error| {
            hes_http::ApiError::new(hes_proto::ErrorCode::Internal, error.to_string())
        })?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|error| {
            hes_http::ApiError::new(hes_proto::ErrorCode::Internal, error.to_string())
        })?;
        std::fs::rename(&tmp, &self.path).map_err(|error| {
            hes_http::ApiError::new(hes_proto::ErrorCode::Internal, error.to_string())
        })
    }
}

fn fresh_salt() -> String {
    let hex = uuid::Uuid::new_v4().simple().to_string();
    hex[..16].to_owned()
}

fn hash_pin(salt: &str, pin: &str) -> String {
    sha256(format!("{salt}:{pin}").as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// 自带的小 SHA-256（只为加盐 PIN 哈希，不引新依赖）。
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ (!a[4] & a[6]);
            let t1 = a[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a[7] = a[6];
            a[6] = a[5];
            a[5] = a[4];
            a[4] = a[3].wrapping_add(t1);
            a[3] = a[2];
            a[2] = a[1];
            a[1] = a[0];
            a[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> LockStore {
        let dir = std::env::temp_dir().join(format!("hes-lock-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        LockStore::load(&dir)
    }

    #[test]
    fn a_fresh_hub_has_the_lock_off_and_no_pin() {
        let state = store("fresh").state();
        assert!(!state.enabled && !state.pin_set && !state.locked);
    }

    #[test]
    fn enabling_without_a_pin_is_refused() {
        let mut lock = store("nopin");
        assert!(lock.set_enabled(true).is_err());
        assert!(!lock.state().enabled);
    }

    #[test]
    fn the_pin_is_stored_as_a_salted_hash_and_never_as_plain_text() {
        let mut lock = store("hash");
        lock.set_pin("0421").unwrap();
        let text = std::fs::read_to_string(&lock.path).unwrap();
        assert!(!text.contains("0421"), "the plain PIN must not reach the file: {text}");
        assert!(lock.state().pin_set && !lock.state().locked, "off by default");
        lock.set_enabled(true).unwrap();
        assert!(lock.state().enabled && lock.state().locked);
        assert_eq!(lock.unlock("0421"), Ok(()));
        assert!(!lock.state().locked);
        assert_eq!(lock.unlock("9999"), Err(UnlockError::WrongPin));
        assert!(lock.set_pin("12a4").is_err());
        assert!(lock.set_pin("12345").is_err());
        assert!(lock.set_pin("123").is_err());
    }

    #[test]
    fn five_wrong_pins_throttle_the_next_try() {
        let mut lock = store("throttle");
        lock.set_pin("1234").unwrap();
        for _ in 0..4 {
            assert_eq!(lock.unlock("0000"), Err(UnlockError::WrongPin));
        }
        let last = lock.unlock("0000");
        assert!(matches!(last, Err(UnlockError::TooManyTries { retry_after_ms }) if retry_after_ms > 0));
        // Even the right PIN waits out the window once the throttle is on.
        assert!(matches!(lock.unlock("1234"), Err(UnlockError::TooManyTries { .. })));
    }

    #[test]
    fn the_stored_state_survives_a_restart_and_locks_again() {
        let dir = std::env::temp_dir().join("hes-lock-restart");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut lock = LockStore::load(&dir);
        lock.set_pin("1234").unwrap();
        lock.set_enabled(true).unwrap();
        assert_eq!(lock.unlock("1234"), Ok(()));
        assert!(!lock.state().locked);
        // A new process (the shell starting again) is locked again.
        let reloaded = LockStore::load(&dir);
        assert!(reloaded.state().enabled && reloaded.state().pin_set);
        assert!(reloaded.state().locked, "locked again after the hub starts");
    }

    #[test]
    fn sha256_matches_the_known_vectors() {
        let hex = |digest: [u8; 32]| -> String {
            digest.iter().map(|byte| format!("{byte:02x}")).collect()
        };
        assert_eq!(
            hex(sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
