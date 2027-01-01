//! `hes-actions`：把「对这个条目做这件事」解成一份 `ActionPlan`，并管会话与进度。
//!
//! 契约依据：CONTRACT 1.2（`ActionPlan` 的形状）、A14（`onFailure` 只允许一跳）、
//! D3（可播性在生成 plan 时判定）、PRD §12.4（未安装/正在下载的游戏确认后不启动）。
//!
//! 三块，边界清楚：
//!
//! - [`plan`]：**纯函数**求解。给条目、用户状态、设备，产出 `ActionPlan` 外加一个
//!   [`PlanEffect`]——hub 拿到 effect 才知道要起 mpv 还是拉起 Steam。没有 IO 就没有分支爆炸。
//! - [`playability`]：可播性判定。v0.1 按容器扩展名 + 文件可读性，接口留着以后接 ffprobe。
//! - [`session`]：会话（谁在播什么、播到哪）、plan 有效期。hub 的 HTTP 与播放器观察线程
//!   都把变化交给它，它再告诉调用方该写什么进度。

pub mod plan;
pub mod playability;
pub mod session;

pub use plan::{plan_expired, solve, ActionError, PlanEffect, SolveContext, SolveRequest, SolvedPlan};
pub use playability::{ExtensionProbe, MediaProbe, ProbeResult};
pub use session::{PlanOpen, Session, SessionManager, SessionState};
