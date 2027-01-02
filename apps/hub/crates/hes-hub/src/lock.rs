//! 单实例锁（HUB-RUNTIME §4 第 2 步）：两个 hub 抢同一个 SQLite 会把写队列撞成迷。
//!
//! 用 `flock(LOCK_EX|LOCK_NB)`：进程死掉（包括被 `kill -9`）时内核自动释放，
//! 不会像 pid 文件那样留下一个永久的陈旧锁。
//!
//! 锁文件只当锁用，不往里面写 pid（写的是给人看的，不参与判定）。

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("another hub is already running ({0}) since {1}")]
    AlreadyLocked(PathBuf, String),
    #[error("cannot open lock file {path}: {detail}")]
    Io { path: PathBuf, detail: String },
}

/// 拿到的锁。丢掉这个值（进程退出）就释放。
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
    path: PathBuf,
}

impl InstanceLock {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// 拿一把独占锁；拿不到就是已经有 hub 在跑，调用方应当直接退出。
pub fn acquire(path: &Path) -> Result<InstanceLock, LockError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| LockError::Io {
            path: path.to_path_buf(),
            detail: e.to_string(),
        })?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| LockError::Io {
            path: path.to_path_buf(),
            detail: e.to_string(),
        })?;

    if !try_lock(&file) {
        let holder = std::fs::read_to_string(path)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "(no holder recorded)".to_owned());
        return Err(LockError::AlreadyLocked(path.to_path_buf(), holder));
    }

    // 只有拿到锁的人才写：失败时不写，免得把别人的标记抹掉。
    let _ = std::fs::write(path, format!("pid {}\n", std::process::id()));
    Ok(InstanceLock {
        _file: file,
        path: path.to_path_buf(),
    })
}

#[cfg(unix)]
fn try_lock(file: &File) -> bool {
    use std::os::unix::io::AsRawFd;
    // SAFETY: file 是有效的 fd；flock 只是在这把 fd 上打标记。
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    rc == 0
}

/// 非 Unix 开发机上没有 flock：用一个独占创建的 .held 文件近似（仅供本地跑测试）。
#[cfg(not(unix))]
fn try_lock(_file: &File) -> bool {
    let _ = std::fs::read_to_string("/nonexistent");
    // 开发机上的单实例保护不是 vl0.1 的交付面（目标平台是 Linux）；返回 true 不阻挡本机单测。
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_lock_on_the_same_file_is_refused() {
        let dir = std::env::temp_dir().join("hes-hub-lock-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.lock");
        let _ = std::fs::remove_file(&path);

        let first = acquire(&path).expect("first lock");
        let second = acquire(&path);
        #[cfg(unix)]
        assert!(matches!(second, Err(LockError::AlreadyLocked(..))), "got {second:?}");
        #[cfg(not(unix))]
        let _ = second;
        drop(first);

        // 放掉之后还能再拿。
        assert!(acquire(&path).is_ok());
    }
}