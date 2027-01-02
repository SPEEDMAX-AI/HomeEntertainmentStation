//! 连接器 supervisor（HUB-RUNTIME §2 / §4 第 5 步）：每个启用的源一个刷新任务。
//!
//! 扫描是阻塞 IO（读目录、算指纹、解析 VDF），一律丢 `spawn_blocking`：不能把 tokio 的
//! 工作线程卡住，否则 `/v1/health` 会在扫一个大目录时变得不可达。
//!
//! 扫描结果全量交给 `hes-store::Writer::apply_scan`（身份解析在 store 里，D1）。
//! 根据 `ScanSummary` 定要不要重建首页快照：一处空扫（挂载点掉线）不算变化。

use std::sync::Arc;
use std::time::Duration;

use hes_connector_api::{ConnectorError, ScanContext, SourceConfig};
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
        changed |= refresh_one(&hub, &source).await;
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
    Some(refresh_one(&hub, &source).await)
}

/// 扫一个源并按结果更新源状态。返回首页要不要重建。
async fn refresh_one(hub: &Arc<Hub>, source: &SourceRecord) -> bool {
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
            summary_changed(&summary)
        }
        Ok(Err(message)) => {
            tracing::warn!(source = %source_id, connector = %connector_id, "%message");
            let _ = hub.writer().set_source_state(
                source_id,
                SourceState::Degraded,
                Some(message),
                false,
            );
            false
        }
        Err(error) => {
            tracing::error!(%error, source = %source_id, "scan task failed");
            false
        }
    }
}

/// 连接器错误 → 存进 `last_error` 的文本。远端库的「不应答」和「凭证被拒」要能区分
/// （V0.2-WIRE §4），所以 `Remote` 那一支把症状码放在前面（见 `hes_core::remote_error_tag`）。
fn describe_error(error: ConnectorError) -> String {
    match error {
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