# F-40（新，hub）停一条直播会话之后 hub 整个卡死（`op=stop` + mpv 不退出）

**时间**：2027-01-02 02:00:01Z，VM `fff0bdc`。**不是 O-13 / G4 的步骤本意，是跑 G4「不打断播放」那半时撞上的。**

## 复现路径（我这边走到的）

1. `POST /v1/action-plans {itemId: 68c26965…(QA File Path, kind=live, file://), action:"play"}` → 200，`playback started session=ses_737d58dbc892 pid=22446`（01:58:13Z）；
   G4 的 52 弹窗、`Try again`、refresh（01:58:42Z）都在播放中做完，会话一直 `playing`。
2. **01:59:5x（约 105 s 处）** 播放到接近片尾；我在 02:00:01Z 发 `POST /v1/sessions/ses_737d58dbc892/control {"op":"stop"}`。
3. 结果：hub journal 只有 `INFO session control session=ses_737d58dbc892 op=stop`（**没有 `playback ended … reason=Quit`**），
   `POST` 回 **500**，之后**所有**端点（`/v1/health`、`/v1/sessions`、`/v1/sources`）都 **超时/连接挂住**（`curl` 5 s 内 0 字节，`HTTP=000`）。
4. `ss -ltnp` 显示 8787 仍 LISTEN 但 **Recv-Q 128**（不 accept）；进程 `Ssl` 0.3% CPU、13 线程。

## 当时的样子（`hub-hang-gdb-full.txt`）

- **8 个 tokio worker 里有 3 个**卡在 `MpvConnection::connect`（`UnixStream::connect`）：
  `Hub::sessions()` → `session_summary()` → `executor::unix::player_tracks()` → `MpvConnection::connect()`。
- mpv 进程 **22446 没退出**（11.7% CPU、`futex_do_wait`），IPC socket `mpv-ses_737d58dbc892.sock` 还在，
  `ss -x` 有一条 `ESTAB`；它的 `mpv-ses_737d58dbc892.log` 结尾是 `couldn't open play stream: No such file or directory` +
  一长串 `got error from kernel - expect bad rendering 24`（`mpv-ses_737d58dbc892.log`）。
- 壳每秒轮询 `/v1/health` + `/v1/sessions` → 每个请求都再堵一个 worker → **整个运行时被堵干**，连 `/v1/health` 都没人答。

## 为什么严重

- **一个会话的 mpv 不答，整个 hub 就不可用**（不是那一页/那一条失败）：`/v1/health` 也死 → 壳下一轮判 `Offline`、顶栏变红点。
- 根因看得到的两处（归 linux dev）：
  1. `player_tracks()` / `MpvConnection::connect` 在**请求处理线程上做阻塞 connect**，没有超时；
     对端不 accept（backlog 满）时 `connect()` 会**无限期阻塞**，而且这个调用应该拿不到就退（`sessions()` 的语义是读状态，不该被播放器拖着走）。
  2. `op=stop` 之后 mpv **没退出**（`stop` 发了 `quit` 却等不到 `playback ended`），hub 也就不会把会话清理掉、
     后续 `sessions()` 还会去连那条已经没人听的 socket。
- **没复现第二次**（那之后我只重启了 hub、杀了 mpv，见下）；**是否只在「片尾附近 stop」触发**没证 ——
  同一频道 01:43Z 那轮在 ~20 s 处 stop 是正常的（`playback ended … reason=Quit`）。

## 已做的恢复

`sudo kill -9 22446` → `systemctl --user restart hes-hub` → 01:56Z… `/v1/health` 200（revision 30）、`/v1/sessions` 200 空。

**文件**：`hub-hang-gdb-full.txt`（gdb 全线程 bt）、`mpv-ses_737d58dbc892.log`（mpv 自己的日志）、`journal-hub.txt`。
