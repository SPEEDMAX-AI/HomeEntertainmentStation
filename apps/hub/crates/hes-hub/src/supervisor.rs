//! 连接器 supervisor（HUB-RUNTIME §2 / §4 第 5 步）：每个启用的源一个刷新任务。
//!
//! 扫描是阻塞 IO（读目录、算指纹、解析 VDF），一律丢 `spawn_blocking`：不能把 tokio 的
//! 工作线程卡住，否则 `/v1/health` 会在扫一个大目录时变得不可达。
//!
//! 扫描结果全量交给 `hes-store::Writer::apply_scan`（身份解析在 store 里，D1）。
//! 根据 `ScanSummary` 定要不要重建首页快照：一处空扫（挂载点掉线）不算变化。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use hes_connector_api::{ConnectorError, ScanContext, SourceConfig};
use hes_core::{ConnectorId, SourceId, SourceState};
use hes_store::{ScanSummary, SourceRecord};

use crate::config::SourceDecl;
use crate::hub::Hub;

/// 启动时把 `hub.toml` 里的 `[[sources]]` 写进 store（存在就覆盖配置，不动其它源）。
///
/// `options` 也一并写进去（V0.2-WIRE §4，F-33）：远端库的 `token`/`username`/`password`、
/// 直播的 `userAgent`/`referer`、复古的 `coresDir` 都从这里到连接器手里。其中的 `${VAR}`
/// 在 `SourceDecl::resolved_options` 里已从环境展开。
pub fn apply_config_sources(hub: &Hub, decls: &[SourceDecl]) {
    for decl in decls {
        let record = SourceRecord {
            id: SourceId::new(decl.id.clone()),
            connector_id: ConnectorId::new(decl.connector.clone()),
            kind: decl
                .kind
                .clone()
                .unwrap_or_else(|| decl.connector.clone()),
            location: decl.location.clone(),
            library_kind: decl.library_kind.clone(),
            options: decl.resolved_options(),
            enabled: decl.enabled,
            state: SourceState::Configured,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        };
        if let Err(error) = hub.writer().upsert_source(record) {
            tracing::error!(%error, source = %decl.id, "could not store the configured source");
        }
    }
}

/// The source ids the last startup declared through config (R4 #48): `[[sources]]` plus the
/// device sources `[[devices]]` produces. Kept next to the database - one small bookkeeping
/// list, no schema migration.
const DECLARED_SOURCES_FILE: &str = "config-sources.json";

/// Reconcile the sources `hub.toml` declares against the ones the previous startup declared.
///
/// **The rule (R4 #48): removing a `[[sources]]` (or `[[devices]]`) entry from `hub.toml`
/// disables that source at the next startup, and its items leave the home screen and search
/// immediately** - a source that is no longer declared must not keep its rows on the wall until
/// something expires. A source added through `POST /v1/sources` is never in this list, so it is
/// untouched; a source that is still declared keeps its `enabled` value from the declaration.
///
/// The other halves of the rule live where they belong: `DELETE /v1/sources/<id>` disables a
/// source and `items_for_home`/`search` already drop its rows at once; a remote library that no
/// longer reports an item prunes it on the next successful scan; and while a remote server is
/// unreachable its rows stay (that is the R3 acceptance criterion - an outage is not a deletion).
pub fn reconcile_declared_sources(hub: &Hub, decls: &[SourceDecl]) {
    let declared_now: Vec<String> = decls
        .iter()
        .map(|decl| decl.id.clone())
        .chain(
            hub.devices()
                .source_records()
                .into_iter()
                .map(|record| record.id.as_str().to_owned()),
        )
        .collect();
    let ledger = hub.config.data_dir.join(DECLARED_SOURCES_FILE);
    let declared_before = read_declared_sources(&ledger);

    let mut disabled: Vec<String> = Vec::new();
    for id in &declared_before {
        if declared_now.contains(id) {
            continue;
        }
        match hub.writer().disable_source(SourceId::new(id.clone())) {
            Ok(()) => disabled.push(id.clone()),
            Err(error) => {
                tracing::error!(%error, source = %id, "could not disable a removed source");
            }
        }
    }
    if let Err(error) = write_declared_sources(&ledger, &declared_now) {
        tracing::warn!(%error, "could not record the configured sources");
    }
    if !disabled.is_empty() {
        // Their items already drop out of `items_for_home` (the source is `enabled = 0`); rebuild
        // so the rows the shell is holding lose them now, not at the next scan.
        hub.rebuild_home();
        hub.bus().publish_sources();
        tracing::info!(
            sources = ?disabled,
            "sources removed from the config are disabled"
        );
    }
}

fn read_declared_sources(path: &std::path::Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&text).unwrap_or_default()
}

fn write_declared_sources(path: &std::path::Path, ids: &[String]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string(ids).unwrap_or_else(|_| "[]".to_owned());
    std::fs::write(path, text)
}

/// 一轮刷新：每个启用的源调一次连接器、写库、按结果更新源状态。返回首页要不要重建。
pub async fn refresh_all(hub: Arc<Hub>) -> bool {
    let sources = match hub.reader().sources() {
        Ok(sources) => sources,
        Err(error) => {
            tracing::error!(%error, "could not list sources");
            return false;
        }
    };

    let mut changed = false;
    for source in sources.into_iter().filter(|source| source.enabled) {
        changed |= refresh_one(&hub, &source).await.changed;
    }
    changed
}

/// `POST /v1/sources/<id>/refresh` 的实体：只重拉这一个源（直播就是重拉 M3U/EPG，
/// 远端库就是重扫一遍）。返回首页要不要重建；源不存在或是关掉的返回 `None`。
pub async fn refresh_source(hub: Arc<Hub>, source_id: &str) -> Option<bool> {
    let source = hub
        .reader()
        .sources()
        .ok()?
        .into_iter()
        .find(|source| source.id.as_str() == source_id && source.enabled)?;
    Some(refresh_one(&hub, &source).await.changed)
}

/// 扫一个源的结果：首页要不要重建、这一次算不算成功（失败源的退避靠它）。
struct RefreshOutcome {
    changed: bool,
    ok: bool,
}

/// 扫一个源并按结果更新源状态。
async fn refresh_one(hub: &Arc<Hub>, source: &SourceRecord) -> RefreshOutcome {
    let hub_for_scan = hub.clone();
    let source_id = source.id.clone();
    let connector_id = source.connector_id.clone();
    let source = source.clone();

    let outcome = tokio::task::spawn_blocking(move || scan_one(&hub_for_scan, &source)).await;
    match outcome {
        Ok(Ok((summary, error))) => {
            let message = error.clone();
            let ok = message.is_none();
            if let Err(error) = hub.writer().set_source_state(
                source_id.clone(),
                if ok {
                    SourceState::Ready
                } else {
                    SourceState::Degraded
                },
                message,
                ok,
            ) {
                tracing::error!(%error, source = %source_id, "could not record source state");
            }
            tracing::info!(
                source = %source_id,
                inserted = summary.inserted,
                updated = summary.updated,
                rebound = summary.rebound,
                removed = summary.removed,
                kept_existing = summary.kept_existing,
                "source refreshed"
            );
            RefreshOutcome {
                changed: summary_changed(&summary),
                ok,
            }
        }
        Ok(Err(message)) => {
            warn_refresh_failed(&source_id, &connector_id, &message);
            let _ = hub.writer().set_source_state(
                source_id,
                SourceState::Degraded,
                Some(message),
                false,
            );
            RefreshOutcome {
                changed: false,
                ok: false,
            }
        }
        Err(error) => {
            tracing::error!(%error, source = %source_id, "scan task failed");
            RefreshOutcome {
                changed: false,
                ok: false,
            }
        }
    }
}

/// 连接器级别的刷新失败进日志（QA O-8）。
///
/// 这里修的是一个 `tracing` 的坑：`warn!(source = …, "%message")` 里**字符串字面量是格式串**，
/// `%message` 原样打出来，连接器说的话根本没进日志——线上只见 `WARN %message
/// source=emby connector=emby`，排障得去翻 sqlite 的 `last_error`。所以错误正文要走
/// 字段值（`error = %message`），消息体是固定的一句人话。
fn warn_refresh_failed(source: &SourceId, connector: &ConnectorId, error: &str) {
    tracing::warn!(source = %source, connector = %connector, error = %error, "source refresh failed");
}

/// 连接器错误 → 存进 `last_error` 的文本。三类要能区分（V0.2-WIRE §4、F-33）：
///
/// - 配置错（缺字段 / 配置写错）→ `config: <连接器的话>`：`/v1/sources` 给它自己的文案，
///   **不能说成「服务器没应答」**；
/// - 远端库的不应答 / 凭证被拒 → `offline:` / `unknown:`（`hes_core::remote_error_tag`）；
/// - 其余（暂时失败等）原样存。
fn describe_error(error: ConnectorError) -> String {
    match error {
        ConnectorError::Config(detail) => hes_core::config_error(detail),
        ConnectorError::Remote { kind, detail } => {
            format!("{}: {detail}", hes_core::remote_error_tag(kind))
        }
        other => other.to_string(),
    }
}

/// 在阻塞线程里扫一个源。Err 是连接器级别的失败（配置错、暂时失败），
/// Ok(summary, warning) 里 warning 有值时源标为 degraded 但扫描结果照旧入库。
fn scan_one(hub: &Hub, source: &SourceRecord) -> Result<(ScanSummary, Option<String>), String> {
    let Some(connector) = hub.registry().get(&source.connector_id) else {
        return Err(format!("no such connector: {}", source.connector_id));
    };
    let config = SourceConfig {
        id: source.id.clone(),
        connector_id: source.connector_id.clone(),
        kind: source.kind.clone(),
        location: source.location.clone(),
        library_kind: source.library_kind.clone(),
        options: source.options.clone(),
    };
    let context = ScanContext::new(config);

    let candidates = connector.refresh(&context).map_err(describe_error)?;
    // 连扫到空也算成功（`apply_scan` 会保留已有内容，`kept_existing` 会说清楚）。
    let summary = hub
        .writer()
        .apply_scan(source.connector_id.clone(), source.id.clone(), candidates)
        .map_err(|error| error.to_string())?;
    Ok((summary, None))
}

fn summary_changed(summary: &ScanSummary) -> bool {
    summary.inserted + summary.updated + summary.rebound + summary.removed > 0
}

/// 失败源的重试退避（QA O-8）：hub 的启动扫描可能比台子早一两秒（或对方刚重启），没有退避
/// 时那个源要等一整个扫描周期（默认 900 s）或手工 refresh 才恢复，首页上「一觉醒来源全
/// error」。第一次失败 30 s 后重试，之后每次翻倍，封顶就是正常周期（`interval`）；成功一次
/// 就清零、回到正常周期。
pub fn retry_delay(failures: u32, interval: Duration) -> Duration {
    const FIRST_RETRY: Duration = Duration::from_secs(30);
    if failures == 0 {
        return interval;
    }
    let doublings = failures.saturating_sub(1).min(16);
    FIRST_RETRY
        .saturating_mul(1u32 << doublings)
        .min(interval)
}

/// 一个失败源的重试状态：连续失败了几次、下次什么时候再试。
struct RetryState {
    failures: u32,
    next_attempt: Instant,
}

impl RetryState {
    fn after(failures: u32, interval: Duration) -> Self {
        Self {
            failures,
            next_attempt: Instant::now() + retry_delay(failures, interval),
        }
    }
}

/// 起 supervisor 任务：启动时立刻扫一轮（§4 第 5 步），之后按间隔重扫。
///
/// 失败源不等下一个全量周期：每轮只扫「退避到点」的失败源（见 [`retry_delay`]），正常源
/// 仍然按 `interval` 全量扫。这样台子晚起 1–3 秒、对方重启都能在几十秒内自己恢复。
pub fn spawn(hub: Arc<Hub>, interval_seconds: u64) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let interval = Duration::from_secs(interval_seconds.max(5));
        let mut retries: HashMap<SourceId, RetryState> = HashMap::new();
        let mut next_full_scan = Instant::now();
        loop {
            let now = Instant::now();
            let full = now >= next_full_scan;
            if full {
                next_full_scan = now + interval;
            }
            let sources = match hub.reader().sources() {
                Ok(sources) => sources,
                Err(error) => {
                    tracing::error!(%error, "could not list sources");
                    Vec::new()
                }
            };
            // 删掉的源不再留着退避状态。
            retries.retain(|id, _| {
                sources
                    .iter()
                    .any(|source| &source.id == id && source.enabled)
            });
            // 已经在报错、却不在退避表里的源（刚用 POST 加的、手工 refresh 失败的）：给它排上
            // 第一次重试，别让它等到下一个全量周期。
            for source in &sources {
                if source.enabled
                    && source.last_error.is_some()
                    && !retries.contains_key(&source.id)
                {
                    retries.insert(source.id.clone(), RetryState::after(1, interval));
                }
            }

            let mut changed = false;
            for source in sources.into_iter().filter(|source| source.enabled) {
                let due = full
                    || retries
                        .get(&source.id)
                        .is_some_and(|state| state.next_attempt <= now);
                if !due {
                    continue;
                }
                let outcome = refresh_one(&hub, &source).await;
                changed |= outcome.changed;
                if outcome.ok {
                    retries.remove(&source.id);
                } else {
                    let failures = retries
                        .get(&source.id)
                        .map(|state| state.failures)
                        .unwrap_or(0)
                        .saturating_add(1);
                    retries.insert(source.id.clone(), RetryState::after(failures, interval));
                }
            }
            if changed {
                hub.rebuild_home();
            }

            // 睡到下一个该干活的时刻：下一个全量周期，或者最早到点的失败源重试。
            let next_retry = retries
                .values()
                .map(|state| state.next_attempt)
                .min()
                .unwrap_or(next_full_scan);
            let wake = next_full_scan.min(next_retry);
            tokio::time::sleep(wake.saturating_duration_since(Instant::now())).await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 抓 `tracing` 渲染输出的最小 sink。O-8 的坑就在渲染出来的那一行里，
    /// 不把日志抓下来看，单测无法把它钉住。
    #[derive(Clone, Default)]
    struct LogSink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for LogSink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_failed_refresh_puts_the_connector_sentence_in_the_log() {
        // QA O-8：`warn!(source = …, "%message")` 把 `%message` 当字面量打了出去，
        // 连接器说的话没进日志。日志里必须有那句话，而且不能再出现 `%message`。
        let sink = LogSink::default();
        let writer = sink.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            warn_refresh_failed(
                &SourceId::new("emby"),
                &ConnectorId::new("emby"),
                "offline: Emby is not answering",
            );
        });

        let logged = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
        assert!(
            logged.contains("offline: Emby is not answering"),
            "the connector's sentence never reached the log: {logged:?}"
        );
        assert!(
            !logged.contains("%message"),
            "the format placeholder is being logged literally again: {logged:?}"
        );
        // 源和连接器仍要能从日志里认出来（排障靠它们定位是哪个源）。
        assert!(logged.contains("source=emby"), "source missing from {logged:?}");
        assert!(logged.contains("connector=emby"), "connector missing from {logged:?}");
    }

    #[test]
    fn an_empty_rescan_does_not_rebuild_the_home() {
        // 挂载点掉线：apply_scan 不删库（kept_existing > 0），首页也不应该被重算。
        let summary = ScanSummary {
            inserted: 0,
            updated: 0,
            rebound: 0,
            removed: 0,
            kept_existing: 12,
        };
        assert!(!summary_changed(&summary));
    }

    #[test]
    fn a_rename_rebound_counts_as_a_change() {
        // 改名靠指纹认回（D1）+ 验收 8：认回也算变化，首页要重算。
        let summary = ScanSummary {
            inserted: 0,
            updated: 0,
            rebound: 1,
            removed: 0,
            kept_existing: 0,
        };
        assert!(summary_changed(&summary));
    }

    #[test]
    fn a_failed_source_is_retried_sooner_than_the_full_scan_interval() {
        // O-8：启动扫描比台子早一两秒时，源不该卡在 error 等 900 s。
        let interval = Duration::from_secs(900);
        assert_eq!(retry_delay(1, interval), Duration::from_secs(30));
        assert_eq!(retry_delay(2, interval), Duration::from_secs(60));
        assert_eq!(retry_delay(3, interval), Duration::from_secs(120));
        assert_eq!(retry_delay(4, interval), Duration::from_secs(240));
        assert_eq!(retry_delay(5, interval), Duration::from_secs(480));
        // 第六次就是 960 s，超过正常周期 → 封顶就是正常周期。
        assert_eq!(retry_delay(6, interval), interval);
        // 成功（0 次失败）就是正常周期；部署把周期调短时，退避也不会比正常周期长。
        assert_eq!(retry_delay(0, interval), interval);
        assert_eq!(retry_delay(1, Duration::from_secs(10)), Duration::from_secs(10));
        // 大数不至于溢出。
        assert_eq!(retry_delay(1_000, interval), interval);
    }

    #[test]
    fn a_configuration_error_is_tagged_so_it_never_reads_as_not_answering() {
        // F-33：连接器配置错落成 `config: …`，/v1/sources 才会给它自己的文案。
        let stored = describe_error(ConnectorError::Config(
            "this source needs a token, or a username and password".to_owned(),
        ));
        assert_eq!(
            stored,
            "config: this source needs a token, or a username and password"
        );
        assert_eq!(
            hes_core::remote_error_kind_from(&stored),
            hes_core::RemoteErrorKind::Config
        );
        assert_eq!(
            hes_core::config_error_detail(&stored),
            Some("this source needs a token, or a username and password")
        );
        // 凭证被拒、暂时失败照旧。
        assert_eq!(
            describe_error(ConnectorError::Remote {
                kind: hes_core::RemoteErrorKind::Unauthorized,
                detail: "401".to_owned(),
            }),
            "unknown: 401"
        );
        assert_eq!(
            describe_error(ConnectorError::Transient("timeout".to_owned())),
            "temporary failure: timeout"
        );
    }

    #[test]
    fn configured_options_reach_the_connector_but_never_leave_the_hub() {
        // F-33 的收官：`[[sources]].options` 写进源记录（连接器读得到），而 `GET /v1/sources`
        // 仍只投影 `root` —— token/password 一个都不上线。
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_http::HubApi;

        std::env::set_var("HES_TEST_F33_TOKEN", "s3cr3t-token");
        let dir = std::env::temp_dir().join(format!(
            "hes-hub-supervisor-options-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        let options: toml::Value = toml::from_str(
            "token = \"${HES_TEST_F33_TOKEN}\"\nusername = \"u1\"\npassword = \"${HES_TEST_F33_MISSING}\"\n",
        )
        .unwrap();
        apply_config_sources(
            &hub,
            &[SourceDecl {
                id: "emby-toml".to_owned(),
                connector: "emby".to_owned(),
                location: "http://127.0.0.1:8096".to_owned(),
                kind: None,
                library_kind: None,
                options: Some(options),
                enabled: true,
            }],
        );
        std::env::remove_var("HES_TEST_F33_TOKEN");

        // 连接器读得到展开后的令牌；没设的环境变量当作没配那个字段，不写空串。
        let record = hub
            .reader()
            .sources()
            .unwrap()
            .into_iter()
            .find(|record| record.id.as_str() == "emby-toml")
            .expect("the configured source");
        assert_eq!(record.options["token"], "s3cr3t-token");
        assert_eq!(record.options["username"], "u1");
        assert!(
            record.options.get("password").is_none(),
            "a missing ${{VAR}} is treated as not configured: {}",
            record.options
        );

        // `GET /v1/sources` 一字不提凭证。
        let listed = HubApi::sources(hub.as_ref());
        let entry = listed
            .sources
            .iter()
            .find(|source| source.id == "emby-toml")
            .expect("the source is listed");
        assert_eq!(
            entry.config,
            serde_json::json!({ "root": "http://127.0.0.1:8096" })
        );
        let text = serde_json::to_string(entry).unwrap();
        for secret in ["s3cr3t-token", "u1", "password", "token"] {
            assert!(
                !text.contains(secret),
                "the source entry leaked {secret}: {text}"
            );
        }
    }

    /// R4 #48: removing a source from the config disables it at the next startup, and its items
    /// leave the home snapshot at once - the wall does not keep a removed library's rows.
    #[test]
    fn a_source_removed_from_the_config_leaves_the_home_snapshot() {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_core::ItemCandidate;
        use hes_http::HubApi;

        let dir = std::env::temp_dir().join(format!("hes-hub-removal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir.clone(),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        let decl = |id: &str| SourceDecl {
            id: id.to_owned(),
            connector: "folder".to_owned(),
            location: dir.join(id).to_string_lossy().into_owned(),
            kind: None,
            library_kind: None,
            options: None,
            enabled: true,
        };
        let decls = vec![decl("shows-src"), decl("movies-src")];
        apply_config_sources(&hub, &decls);
        reconcile_declared_sources(&hub, &decls);

        // One item per source, the way a scan would write them.
        for (source, title) in [("shows-src", "Alpha"), ("movies-src", "Beta")] {
            hub.writer()
                .apply_scan(
                    hes_core::ConnectorId::new("folder"),
                    hes_core::SourceId::new(source),
                    vec![ItemCandidate::new(
                        format!("movie:{title}"),
                        hes_core::ItemKind::Movie,
                        title,
                    )],
                )
                .unwrap();
        }
        hub.rebuild_home();
        let titles = |hub: &std::sync::Arc<Hub>| -> Vec<String> {
            HubApi::home(hub.as_ref())
                .rows
                .iter()
                .flat_map(|row| row.items.iter().map(|item| item.title.clone()))
                .collect()
        };
        let before = titles(&hub);
        assert!(before.contains(&"Alpha".to_owned()) && before.contains(&"Beta".to_owned()), "{before:?}");

        // The next startup no longer declares `movies-src`.
        reconcile_declared_sources(&hub, &[decl("shows-src")]);

        let sources = hub.reader().sources().unwrap();
        let removed = sources.iter().find(|source| source.id.as_str() == "movies-src").unwrap();
        assert!(!removed.enabled, "a source no longer declared is disabled");
        let kept = sources.iter().find(|source| source.id.as_str() == "shows-src").unwrap();
        assert!(kept.enabled, "the source that is still declared stays enabled");

        let after = titles(&hub);
        assert!(!after.contains(&"Beta".to_owned()), "the removed source's item is gone from home: {after:?}");
        assert!(after.contains(&"Alpha".to_owned()), "{after:?}");
        assert!(
            hub.reader()
                .search(&hub.profile().clone(), "Beta")
                .unwrap()
                .is_empty(),
            "and out of search too"
        );

        // Idempotent: a further startup with the same config changes nothing.
        reconcile_declared_sources(&hub, &[decl("shows-src")]);
        assert!(hub.reader().sources().unwrap().iter().any(|source| {
            source.id.as_str() == "movies-src" && !source.enabled
        }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R4 #48, the other path: a hub source disabled by `DELETE /v1/sources/<id>` loses its rows
    /// from the home snapshot at once (`HubApi::remove_source` → `rebuild_home`).
    #[test]
    fn disabling_a_source_takes_its_rows_off_home_immediately() {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_core::{ItemCandidate, ItemKind};
        use hes_http::HubApi;

        let dir = std::env::temp_dir().join(format!("hes-hub-disable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir.clone(),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        hub.writer()
            .upsert_source(SourceRecord {
                id: SourceId::new("gone-src"),
                connector_id: ConnectorId::new("folder"),
                kind: "folder".to_owned(),
                location: dir.to_string_lossy().into_owned(),
                library_kind: None,
                options: serde_json::Value::Null,
                enabled: true,
                state: SourceState::Configured,
                last_error: None,
                last_attempt_at: None,
                last_success_at: None,
                item_count: 0,
            })
            .unwrap();
        hub.writer()
            .apply_scan(
                ConnectorId::new("folder"),
                SourceId::new("gone-src"),
                vec![ItemCandidate::new("movie:gone", ItemKind::Movie, "Gone")],
            )
            .unwrap();
        hub.rebuild_home();
        assert!(HubApi::home(hub.as_ref())
            .rows
            .iter()
            .flat_map(|row| row.items.iter())
            .any(|item| item.title == "Gone"));

        HubApi::remove_source(hub.as_ref(), "gone-src").unwrap();

        assert!(
            !HubApi::home(hub.as_ref())
                .rows
                .iter()
                .flat_map(|row| row.items.iter())
                .any(|item| item.title == "Gone"),
            "the row loses the disabled source's cards at once"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn a_source_without_credentials_reads_as_not_set_up_yet_not_as_not_answering() {
        // F-33 整条链（不连网）：hub.toml 里一个没给 `options` 的 emby 源 → 连接器报配置错
        // → 入库 → `GET /v1/sources` 的 error 是「还没配好」，`state` 仍是 error。
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_http::HubApi;

        let dir = std::env::temp_dir().join(format!(
            "hes-hub-supervisor-f33-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        apply_config_sources(
            &hub,
            &[SourceDecl {
                id: "emby-toml".to_owned(),
                connector: "emby".to_owned(),
                location: "http://127.0.0.1:8096".to_owned(),
                kind: None,
                library_kind: None,
                options: None,
                enabled: true,
            }],
        );
        let record = hub
            .reader()
            .sources()
            .unwrap()
            .into_iter()
            .find(|record| record.id.as_str() == "emby-toml")
            .expect("the configured source");
        // 没凭证的远端库连不上不需要网络：连接器在签字那一步就报配置错。
        let outcome = refresh_one(&hub, &record).await;
        assert!(!outcome.ok);
        assert!(!outcome.changed);

        let listed = HubApi::sources(hub.as_ref());
        let entry = listed
            .sources
            .iter()
            .find(|source| source.id == "emby-toml")
            .expect("the source is listed");
        assert_eq!(entry.state, hes_proto::SourceState::Error);
        let error = entry.error.as_ref().expect("a config error has its own copy");
        assert!(error.title.ends_with("isn’t set up yet"), "{}", error.title);
        assert!(
            error.body.contains("needs a token, or a username and password"),
            "{}",
            error.body
        );
        assert!(
            !error.body.contains("answer") && !error.title.contains("answer"),
            "a missing setting must not read as the server not answering: {}",
            error.body
        );
        assert_eq!(error.action, None);
    }

    /// QA O-14：一个 `movie` 库 + 一个指向剧集目录的 `series` 库看同一批文件。
    ///
    /// 集的条身份靠指纹共享（D1），所以两部容器里总有一部 children = 0。修在目录容器
    /// 的键上（`folder` 连接器）：容器属于**磁盘上那个目录**，不隶属于哪个源根，两个源
    /// 因此认出同一个剧集、同一批 4 集，与扫的顺序无关。
    #[tokio::test]
    async fn two_sources_over_one_show_share_a_single_series_card() {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;

        for series_first in [false, true] {
            let root = std::env::temp_dir().join(format!(
                "hes-supervisor-o14-{series_first}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            let movies = root.join("movies");
            let season = movies.join("Blender Shorts").join("Season 01");
            std::fs::create_dir_all(&season).unwrap();
            for episode in 1..=4 {
                std::fs::write(
                    season.join(format!("Blender Shorts - S01E0{episode}.mp4")),
                    vec![b'x'; 64 + episode],
                )
                .unwrap();
            }
            std::fs::write(movies.join("Sintel.mp4"), vec![b'y'; 100]).unwrap();

            let config = HubConfig {
                data_dir: root.join("data"),
                ..HubConfig::default()
            };
            std::fs::create_dir_all(&config.data_dir).unwrap();
            let store = hes_store::Store::open(config.db_path()).unwrap();
            let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
            let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

            let movie_source = SourceDecl {
                id: "movies".to_owned(),
                connector: "folder".to_owned(),
                location: movies.to_string_lossy().into_owned(),
                kind: None,
                library_kind: Some("movie".to_owned()),
                options: None,
                enabled: true,
            };
            let series_source = SourceDecl {
                id: "series".to_owned(),
                connector: "folder".to_owned(),
                location: movies.join("Blender Shorts").to_string_lossy().into_owned(),
                kind: None,
                library_kind: Some("series".to_owned()),
                options: None,
                enabled: true,
            };
            let decls = if series_first {
                vec![series_source, movie_source]
            } else {
                vec![movie_source, series_source]
            };
            apply_config_sources(&hub, &decls);
            refresh_all(hub.clone()).await;

            // 搜 `Blender`：只能有一张 `series` 卡，它的 4 集都在它下面。
            let found: Vec<hes_core::ItemWithUserState> =
                hub.reader().search(hub.profile(), "Blender").unwrap();
            let series: Vec<_> = found
                .iter()
                .filter(|entry| entry.item.kind == hes_core::ItemKind::Series)
                .collect();
            assert_eq!(
                series.len(),
                1,
                "one show directory is one series card (series_first={series_first})"
            );
            let children = hes_core::children::ordered_children(&series[0].item, &found);
            assert_eq!(
                children.len(),
                4,
                "the series card always owns its four episodes (series_first={series_first})"
            );
            assert!(
                children.iter().all(|child| child.item.kind == hes_core::ItemKind::Episode),
                "the shared items stay episodes whatever order the scans run in"
            );
        }
    }

    /// R4 #70: the message a source scan returns when the hub has no such connector is English,
    /// like every other string the hub puts on the wire (it lands in the source's `last_error`).
    #[test]
    fn an_unknown_connector_is_reported_in_english() {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;

        let dir = std::env::temp_dir().join(format!(
            "hes-hub-supervisor-unknown-connector-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        let source = SourceRecord {
            id: hes_core::SourceId::new("src-1"),
            connector_id: hes_core::ConnectorId::new("no-such-connector"),
            kind: "folder".to_owned(),
            location: "/media/test".to_owned(),
            library_kind: None,
            options: serde_json::Value::Null,
            enabled: true,
            state: hes_core::SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        };
        let error = scan_one(&hub, &source).expect_err("no such connector");
        assert_eq!(error, "no such connector: no-such-connector");
        let cjk = |text: &str| text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch));
        assert!(!cjk(&error), "{error}");
    }
}
