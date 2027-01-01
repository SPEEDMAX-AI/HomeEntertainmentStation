//! 连接器 supervisor（HUB-RUNTIME §2 / §4 第 5 步）：每个启用的源一个刷新任务。
//!
//! 扫描是阻塞 IO（读目录、算指纹、解析 VDF），一律丢 `spawn_blocking`：不能把 tokio 的
//! 工作线程卡住，否则 `/v1/health` 会在扫一个大目录时变得不可达。
//!
//! 扫描结果全量交给 `hes-store::Writer::apply_scan`（身份解析在 store 里，D1）。
//! 根据 `ScanSummary` 定要不要重建首页快照：一处空扫（挂载点掉线）不算变化。

use std::sync::Arc;
use std::time::Duration;

use hes_connector_api::{ScanContext, SourceConfig};
use hes_core::{ConnectorId, SourceId, SourceState};
use hes_store::{ScanSummary, SourceRecord};

use crate::config::SourceDecl;
use crate::hub::Hub;

/// 启动时把 `hub.toml` 里的 `[[sources]]` 写进 store（存在就覆盖配置，不动其它源）。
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
            options: serde_json::Value::Null,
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
        let hub_for_scan = hub.clone();
        let source_id = source.id.clone();
        let connector_id = source.connector_id.clone();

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
                if summary_changed(&summary) {
                    changed = true;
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
            }
            Ok(Err(message)) => {
                tracing::warn!(source = %source_id, connector = %connector_id, "%message");
                let _ = hub.writer().set_source_state(
                    source_id,
                    SourceState::Degraded,
                    Some(message),
                    false,
                );
            }
            Err(error) => {
                tracing::error!(%error, source = %source_id, "scan task failed");
            }
        }
    }
    changed
}

/// 在阻塞线程里扫一个源。Err 是连接器级别的失败（配置错、暂时失败），
/// Ok(summary, warning) 里 warning 有值时源标为 degraded 但扫描结果照旧入库。
fn scan_one(hub: &Hub, source: &SourceRecord) -> Result<(ScanSummary, Option<String>), String> {
    let Some(connector) = hub.registry().get(&source.connector_id) else {
        return Err(format!("没有连接器 {}", source.connector_id));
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

    let candidates = connector.refresh(&context).map_err(|error| error.to_string())?;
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

/// 起 supervisor 任务：启动时立刻扫一轮（§4 第 5 步），之后按间隔重扫。
pub fn spawn(hub: Arc<Hub>, interval_seconds: u64) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        if refresh_all(hub.clone()).await {
            hub.rebuild_home();
        }
        let period = Duration::from_secs(interval_seconds.max(5));
        let mut ticker = tokio::time::interval(period);
        // 第一次 tick 是立即触发的，跳过它（上面已经扫过一轮）。
        ticker.tick().await;
        loop {
            ticker.tick().await;
            if refresh_all(hub.clone()).await {
                hub.rebuild_home();
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}