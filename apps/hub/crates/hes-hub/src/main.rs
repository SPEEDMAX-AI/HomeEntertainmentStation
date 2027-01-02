//! `hes-hub`：装配根（HUB-RUNTIME §4 的启动顺序）。
//!
//! 启动顺序是有意思的：先锁、再开库、再扫插件、再起连接器 supervisor，最后才绑端口。
//! 库打不开就不要对外声称自己健康（`/v1/health` 的 `ok` 不能是谎话）。
//!
//! 关停（§4 第 8 步）：停 HTTP → 写队列 flush（丢 store 句柄时 writer 线程收尾）→
//! 不杀播放器（mpv 在自己的会话里，hub 退出照样继续播，D3）。

mod artwork;
mod bus;
mod config;
mod detail;
mod devices;
mod executor;
mod home;
mod hub;
mod live_relay;
mod live_rows;
mod live_timer;
mod lock;
mod lock_pin;
mod plugins;
mod remote;
mod wallpapers;
mod supervisor;

use std::path::PathBuf;
use std::sync::Arc;

use hes_connector_api::ConnectorRegistry;
use hes_connectors::builtin_connectors;
use hes_http::HubApi;
use hes_store::Store;

use crate::bus::Bus;
use crate::config::HubConfig;
use crate::hub::Hub;
use crate::lock::InstanceLock;

fn main() {
    // 异步入口单独开：启动与关停的信号处理都在 tokio 里。
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("hes-hub")
        .build()
        .expect("tokio runtime");
    if let Err(error) = runtime.block_on(run()) {
        eprintln!("hes-hub: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    init_tracing();
    // QA hooks (WIRE-V0.1 §6): one plain line each on stdout so journald stamps them with a
    // monotonic timestamp. `t=` is milliseconds since this process started - two processes'
    // `t` values are not on the same clock; QA subtracts the journald timestamps instead.
    let started = std::time::Instant::now();
    // WIRE-V0.1 §6: both binaries name the commit they were built from on their first line,
    // so "which build is on the VM" is read from the journal instead of guessed with `strings`
    // (`HES_COMMIT` is stamped by the build script; `commit=unknown` when it is not set).
    println!(
        "hub:start t=0 commit={}",
        option_env!("HES_COMMIT").unwrap_or("unknown")
    );

    // 1. 读 hub.toml（HUB-RUNTIME §4 第 1 步）。
    let config_path = config_path();
    let config = HubConfig::load(&config_path).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&config.data_dir)
        .map_err(|e| format!("cannot create {}: {e}", config.data_dir.display()))?;
    tracing::info!(config = %config_path.display(), data_dir = %config.data_dir.display(), "starting hes-hub");

    // 2. 单实例锁 + 开库 + 迁移（hes-store 自己建 default profile）。
    let _instance_lock: InstanceLock = lock::acquire(&config.lock_path()).map_err(|e| e.to_string())?;
    let store = Store::open(config.db_path()).map_err(|e| format!("cannot open store: {e}"))?;

    // 3. 编译期注册表 + 扫描插件目录。
    let registry = ConnectorRegistry::new(builtin_connectors());
    tracing::info!(
        connectors = registry.manifests().len(),
        "connector registry ready"
    );

    // 4–5. 装配 hub（外观、profiles、第一份快照），再把配置里的源写入并起 supervisor。
    let bus = Arc::new(Bus::new());
    let hub = Hub::open(config.clone(), store, registry, bus).map_err(|e| format!("hub open: {e}"))?;
    supervisor::apply_config_sources(&hub, &config.sources);
    // 设备表（`[[devices]]`）也是源：`android-tv:<deviceId>` 与 `inputs:<deviceId>`。
    devices::apply_device_sources(&hub);
    // R4 #48: a source the previous startup declared and `hub.toml` no longer does is disabled
    // here, so its rows leave the home screen instead of lingering until something expires.
    supervisor::reconcile_declared_sources(&hub, &config.sources);
    let supervisor_task = supervisor::spawn(hub.clone(), config.source_refresh_seconds);
    // 直播节目边界：到点重建快照，`now`/`next`/`progressMs` 跟着刷新（V0.2-WIRE §1）。
    let live_timer_task = live_timer::spawn(hub.clone());

    // 6. 绑端口（最后一次可能失败的步骤，之前的失败都不会让壳拿到半成品）。
    let listener = tokio::net::TcpListener::bind(config.listen_addr())
        .await
        .map_err(|e| format!("cannot bind {}: {e}", config.listen_addr()))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("local_addr: {e}"))?;
    tracing::info!(%local_addr, version = hes_http::HUB_VERSION, "hes-hub listening");
    println!("hub:ready t={}", started.elapsed().as_millis());

    let api: Arc<dyn HubApi> = hub.clone();
    let router = hes_http::router(api);
    let shutdown = shutdown_signal();

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await
        .map_err(|e| format!("server error: {e}"))?;

    // 8. 关停：supervisor 与节目边界定时器停掉，剩下的交给 Drop（writer 队列 flush）。
    supervisor_task.abort();
    live_timer_task.abort();
    tracing::info!("hes-hub stopped");
    Ok(())
}

/// `--config <path>`、或 `$HES_HUB_CONFIG`、或 `$XDG_CONFIG_HOME/hes/hub.toml`。
fn config_path() -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--config" {
            if let Some(path) = args.next() {
                return PathBuf::from(path);
            }
        }
        if let Some(path) = arg.strip_prefix("--config=") {
            return PathBuf::from(path);
        }
    }
    if let Some(path) = std::env::var_os("HES_HUB_CONFIG") {
        if !path.is_empty() {
            return PathBuf::from(path);
        }
    }
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("hes/hub.toml"),
        _ => match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => PathBuf::from(home).join(".config/hes/hub.toml"),
            _ => PathBuf::from("/etc/hes/hub.toml"),
        },
    }
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
