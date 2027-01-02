//! 节目边界（V0.2-WIRE §1）：直播的 `now` / `next` / `progressMs` 都是 hub 算好发给壳的，
//! 节目一换就得重算。这里的定时器只等**下一个节目边界**（节目 `startsAt` / `endsAt`），到点
//! `rebuild_home()`（bump home revision 并发 `invalidate home`），**不每秒轮询**。
//!
//! 没有指南或指南都在过去时，`RECHECK` 秒后重看一眼库——新扫到的 EPG 要能被接上；有真边界时
//! 也封顶在 `RECHECK`，避免一个 3 小时后的边界把中途新扫到的时间表盖住。

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::hub::Hub;

/// 没有（或还很远）节目边界时多久重看一眼库：一次 store 读，不是轮询。
const RECHECK: Duration = Duration::from_secs(60);
/// 边界已经被赶过时不要忙等。
const MIN_SLEEP: Duration = Duration::from_millis(250);

/// 下一个节目边界：所有频道节目的 `startsAt` / `endsAt` 里最小的那个严格晚于 `now` 的时刻。
/// 没 EPG、或指南全在 `now` 之前就是 `None`。
pub fn next_boundary<'a>(
    programmes: impl IntoIterator<Item = &'a hes_core::Programme>,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let mut next: Option<DateTime<Utc>> = None;
    for programme in programmes {
        for instant in [programme.starts_at, programme.ends_at] {
            if instant > now && next.is_none_or(|current| instant < current) {
                next = Some(instant);
            }
        }
    }
    next
}

fn next_live_boundary(hub: &Hub, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let items = hub.items_for_home();
    next_boundary(
        items
            .iter()
            .filter_map(|entry| entry.item.live.as_ref())
            .flat_map(|live| live.programmes.iter()),
        now,
    )
}

/// 起定时器：到下一个节目边界就重建首页快照（`now`/`next`/`progressMs` 跟着换）。
pub fn spawn(hub: Arc<Hub>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let now = Utc::now();
            let boundary = next_live_boundary(&hub, now);
            let wait = match boundary {
                Some(at) => (at - now).to_std().unwrap_or(Duration::ZERO).min(RECHECK),
                None => RECHECK,
            };
            tokio::time::sleep(wait.max(MIN_SLEEP)).await;
            if boundary.is_some_and(|at| Utc::now() >= at) {
                hub.rebuild_home();
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::next_boundary;
    use chrono::{DateTime, TimeZone, Utc};
    use hes_core::Programme;

    fn at(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2027, 1, 1, hour, minute, 0).unwrap()
    }

    fn programme(title: &str, start: u32, end: u32) -> Programme {
        Programme {
            title: title.to_owned(),
            starts_at: at(start, 0),
            ends_at: at(end, 0),
        }
    }

    #[test]
    fn the_next_boundary_is_the_earliest_start_or_end_after_now() {
        // 11:30 时两个频道都在 12:00 换节目 → 边界是 12:00。
        let programmes = vec![
            programme("新闻联播", 12, 13),
            programme("快乐大本营", 11, 12),
            programme("天天向上", 12, 13),
        ];
        assert_eq!(next_boundary(programmes.iter(), at(11, 30)), Some(at(12, 0)));
        // 12:00 整的时候 12:00 已经发生了（`now` 那一刻已经是新节目）：下一个是 13:00。
        assert_eq!(next_boundary(programmes.iter(), at(12, 0)), Some(at(13, 0)));
        // 12:30 时：一个 12:45 开始的节目先到。
        let mut with_gap = programmes.clone();
        with_gap.push(Programme {
            title: "晚间新闻".into(),
            starts_at: at(12, 45),
            ends_at: at(13, 0),
        });
        assert_eq!(next_boundary(with_gap.iter(), at(12, 30)), Some(at(12, 45)));
    }

    #[test]
    fn no_guide_or_only_past_programmes_means_no_boundary() {
        let past = vec![programme("旧节目", 8, 9)];
        assert_eq!(next_boundary(past.iter(), at(12, 0)), None);
        assert_eq!(next_boundary(std::iter::empty(), at(12, 0)), None);
    }
}
