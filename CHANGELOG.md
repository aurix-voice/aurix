# Changelog

All notable changes to Aurix are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/) as described in
[docs/src/operations/releases.md](docs/src/operations/releases.md).

The server, the client SDKs (native core / C ABI, Web, Unity, Unreal, Godot), the server SDKs
(Node, Python, Go, C#), the CLI and the Helm chart `appVersion` share one version number and are
released together.

## [Unreleased]

## [1.13.4] - 2026-12-24

### Fixed
- Two players joining the same new ad hoc voice channel at once now enter one channel.
  The second join also succeeds when creating the channel uses the last available slot.
- Refresh JWT and transitive dependencies to address RustSec advisories.
- Register a test media node for the concurrent session limit test so a running server
  cannot reap the test sessions as orphans.

## [1.13.3] - 2026-11-17

### Added
- Participant kind on tokens: `POST /v1/token` takes `kind: "user" | "service"` (default `user`,
  carried in the JWT, stored on `sessions.kind`, migration 29). `service` is for bots, recorders,
  music and TTS sources: they appear in rosters and can speak, but are not counted in
  `active_participants`, live statistics or usage buckets (peaks, participant-minutes). The
  server SDKs (Node, Python, Go, C#) expose the field; the Rooms example issues its stage bot's
  token with `kind: "service"`.

### Fixed
- `channels.active_participants` could drift: deleting a channel over REST closed memberships
  without touching the counter, and a crash between the membership write and the counter update
  left it off by one. The counter is now recounted from open memberships of counted sessions on
  channel delete, and the control plane runs a drift sweep every 5 minutes.
- Session-admission advisory lock key is derived in Rust instead of SQL (`aurix-db`).

### Changed
- Dependencies: tower-http 0.7, maxminddb 0.33, tokio-tungstenite 0.30, webpki-roots 1.0.12,
  axum-server 0.9.2; dashboard and Rooms example npm groups; .NET server SDK packages.
- CI: the DCO check accepts GitHub App authors (Dependabot) by name; cargo-deny ignores
  RUSTSEC-2026-0543 (chrono flagged unmaintained, no replacement yet); the live E2E server
  quality assertion judges the steady state instead of the first packets.

## [1.13.2] - 2026-11-14

### Added
- Unity SDK: external audio engine boundary on `AurixVoiceBehaviour` — `ExternalCapture` + `PushCapture()` (microphone from FMOD/Wwise/custom code, any rate, 1–2 channels, same DSP/VAD/effects/encode path), `MixOutput()` (add the remote mix into a middleware buffer at its sample rate), `PullParticipant()`/`ReleaseParticipant()` (one speaker for a middleware 3D emitter, claimed so the mix skips them), `PushRender()` (echo-canceller reference from an external mixer).
- Unity SDK: `Samples~/FmodIntegration` — `AurixFmodOutput` (voice DSP on the master group or a bus + AEC reference tap), `AurixFmodCapture` (FMOD recording → Aurix), `AurixFmodParticipantVoice` (one Studio event with a Programmer instrument per speaker); compiled only with the `AURIX_FMOD` define.
- Godot SDK: scene helper nodes `AurixVoiceLobby`, `AurixProximityVoice`, `AurixPositionalSource`, `AurixLipSync`, `AurixGameAudioDucker` (`src/aurix_nodes.{h,cpp}`), covered by `tests/smoke.gd`.
- Unreal SDK: `Samples/FMOD/AurixFmodVoiceComponent.{h,cpp}` — drop-in FMOD Studio component (voice DSP via `MixOutputAudio`, AEC tap via `PushRenderAudio`, optional capture via `PushCaptureAudio`, per-speaker programmer sounds via `PullParticipantAudio`); not built by CI.
- Docs: "External audio engines" (Unity), "FMOD Studio and Wwise" (Unreal) and "Scene helper nodes" (Godot) sections, verified against the SDK sources.

### Changed
- Unreal SDK: `AurixVoice.uplugin` no longer pins `EngineVersion` (5.3.0), so UE 5.4+ editors stop asking
  "incompatible plugin, load anyway?" at every start; the plugin keeps building on 5.3 – 5.8.
- Unreal SDK: `Aurix Proximity Voice` gains an editor-pickable `Pose Source Component`
  (`FComponentReference`, resolved at BeginPlay) and `Set Pose Source`; the old object pointer could not be
  assigned from the Blueprint editor. Poses are only sent while the session is a member of the channel
  (the server rejects poses for other channels with `AUTH_DENIED`).
- Unreal SDK: `Aurix Lobby Status` carries `Session Ready` and `User Id`, so Blueprints can join channels and
  replicate the voice identity at the right moment instead of polling `Get User Id`.

### Fixed
- Unreal SDK: `Aurix Voice Lobby` owns only the channel it was asked to join. It used to adopt
  *any* channel the subsystem joined (e.g. a positional world channel joined by the game) and its
  next `Join Channel` left that adopted channel — so a lobby join kicked the player out of the
  world channel and `Leave Channel` could leave the session with no channel at all.
- Unreal SDK: `Aurix Voice Lobby` now raises `On Error` (`DISCONNECTED`, reason) when a connection it
  requested is refused or lost — a bad token or unreachable server used to end in the `Failed` state with
  no message; the subsystem also logs the reason (`LogAurixVoice`).
- Unity SDK: participants claimed through `PullParticipant()` stay excluded from the aggregate mix when `AurixParticipantAudioSource` components rebind (`RefreshClaims` no longer drops manual claims).

## [1.13.1] - 2026-11-11

### Fixed
- Unity SDK: compiles without the Input System package (`AURIX_INPUTSYSTEM` version define) and without deprecation warnings on Unity 2023+/6 (`AurixFind.First<T>()`, `NamedBuildTarget` in the setup check).

### Changed
- MSRV is now Rust 1.95 (sqlx 0.9 needs 1.94, parking_lot 0.13 needs 1.95); the Docker builder image is `rust:1.99-bookworm`.
- Dependencies: axum 0.8 (`{param}` route syntax, `WebSocketUpgrade` last in `ws_handler`, `Option<Json<T>>` via `OptionalFromRequest`), sqlx 0.9 (dynamic SQL goes through `AssertSqlSafe`), redis 1.8, jsonwebtoken 11 (`rust_crypto`), argon2 0.6, rand 0.10, hmac 0.13 / sha2 0.11 / aes-gcm 0.11, tokio-tungstenite 0.29, tower 0.5 / tower-http 0.6, opentelemetry 0.33 (OTLP TLS now enabled through tonic features), axum-server 0.9, str0m 0.25. No wire or config changes.

## [1.13.0] - 2026-11-05

### Added
- **TURN relay accounting.** The built-in TURN server attributes relayed bytes to the application whose time-limited credentials opened the allocation; they are metered per 5-minute bucket as `turn_bytes` (`usage_app_buckets`), returned in `GET /v1/analytics` and `/admin/analytics/apps/{id}` totals and series, and included in the analytics CSV export. Server SDK types carry the new field.

### Changed
- Unreal: the plugin now builds on UE 5.3 – 5.8. The modules use the engine's default C++
  standard instead of forcing C++17 (UE 5.6+ headers need C++20), capture buffers use
  `EAllowShrinking` on 5.4+, and `BuildPlugin` packaging is verified on Epic's Linux images:
  editor + Linux on 5.3.2, runtime target on 5.5.4 / 5.6.1 / 5.7.4 / 5.8.4.
### Fixed
- Unreal: `UAurixVoiceSubsystem` declares the `FVTableHelper` constructor so the UHT-generated vtable helper is compiled in the module source where the pimpl types are complete; `RunUAT BuildPlugin` against an installed engine (Linux, UE 5.3.2) failed with `-Wdelete-incomplete` on `TUniquePtr<FAurixNativeClient>` / `TUniquePtr<FAurixAudioCapture>`.
- Unreal: `AurixVoice` links `AudioExtensions`; the editor target of the plugin failed to link (`IAudioProxyDataFactory::CreateNewProxyData` undefined for `UAurixVoiceSoundWave` / `UAurixParticipantSoundWave`).

## [1.12.1] - 2026-10-26

### Changed
- `GET /v1/analytics/sessions` accepts `min_samples=0` and then returns every session of the range; sessions without a quality report (bots, server-side participants) follow the rated ones, most recent first.

## [1.12.0] - 2026-10-24

### Fixed
- `aurix-server` embeds `configs/default.toml`, so a release binary starts with environment variables alone; `--config` is now optional and only required to exist when passed explicitly (previously a bare binary failed with `configuration file "configs/default" not found`).

## [1.11.0] - 2026-10-24

### Added

- **Region-selection telemetry.** SDKs report the endpoint they connected to after their RTT
  probe (`POST /v1/me/regions/report`: recommended vs chosen node, `location_source`, RTT per
  probe). `GET /v1/analytics/regions` aggregates it per chosen region and recommendation basis
  (selections, `match_rate`, p50/p90 of the measured RTT), with Prometheus counterparts
  `aurix_region_selections_total{location_source,outcome}` and
  `aurix_region_probe_rtt_seconds{region}`. Migration `20240101000027`; rows are pruned with
  `retention.analytics_days`. The SDKs send it automatically after discovery — Web
  `discoverRegions` (`report: false` opts out), Unity `RegionDiscovery.DiscoverAsync`
  (`RegionDiscoveryOptions.Report`), Unreal `DiscoverRegions` (`bReport`); the native core exposes
  `aurix_regions_report_url` / `aurix_regions_report_json` (Godot: `regions_report_url` /
  `regions_report_json`) for hosts that drive discovery themselves.

## [1.10.0] - 2026-10-23

### Added

- **GeoIP region selection.** When neither the game backend (`location`) nor the player
  (`latitude`/`longitude`) supplied coordinates, the node resolves an IP through a
  MaxMind-format city database (GeoLite2-City, DB-IP City Lite): `POST /v1/tokens` and
  `GET /v1/regions` take the player's public `client_ip`, `GET /v1/me/regions` uses the
  caller's own address. New `[geoip]` config (`database_path`, `download_url` with
  `{YYYY}`/`{MM}` placeholders so the node downloads and refreshes the database itself,
  `refresh_hours`, `reload_check_secs`); the Docker image defaults the path to
  `/var/lib/aurix/geoip/city.mmdb`, the Helm chart and compose file mount a volume for it.
  `TokenResponse` and `RegionsResponse` gain `location_source`
  (`coordinates` / `geoip` / `none`). Server SDKs regenerated.

## [1.9.0] - 2026-10-23

### Changed
- **Quality rating is the full E-model (ITU-T G.107)** instead of the simplified latency/loss formula: `R = 93.2 − Id − Ie,eff` with the one-way delay (RTT/2 + playout buffer + codec), the Opus impairment by bitrate, the loss robustness of the redundancy in use (PLC / in-band FEC / DRED) and the RFC 3611 burst ratio. Absolute values shift: a perfect link now rates ≈ 4.2 instead of 4.4, 2 % random loss without FEC ≈ 3.65 (was ≈ 4.2). Bars, alerts and analytics keep their meaning (R ≥ 80 / 70 / 60 / 50) — review `quality.mos_alert_threshold` if you tuned it to the old scale. [docs](docs/src/features/quality.md#how-the-rating-is-produced)

### Added
- **Audio MOS** next to the network MOS: clients add what their playout did to every `QualityReport` (`playout {concealed_percent, recovered_percent, playout_delay_ms, burst_ratio, underruns, fec, dred}`; native packet grows from 12 to 32 bytes, old 12-byte reports stay valid). `NetworkQuality` gains `audio_mos` / `audio_r_factor` (only frames the PLC had to invent count as loss, underruns cost extra) plus the playout fields; `QualitySummary` gains `audio_samples`, `audio_mos_avg/min/last`, `concealed_avg_percent`; usage buckets and `GET /v1/analytics/*` meter `audio_quality_samples`, `audio_mos_sum_milli`, `concealed_sum_permille` → `quality.audio_mos_avg`, `quality.concealed_avg_percent` (migration adds the columns). Senders: native core (Unreal / Godot / Unity native) with FEC/DRED recovery and loss bursts, Unity managed (`VoiceStats.ConcealedPercent` …, `PlayoutReport`), Web (`getStats()` `concealedSamples` / `totalSamplesReceived`, own counters on AURX; browsers cannot see FEC recovery or bursts).
- Usage analytics: `joins_refused` — connects and channel joins turned away by the application's caps (concurrent sessions, monthly participant-minutes) are metered per 5-minute bucket and reported in `GET /v1/analytics` totals/series, the CSV export and the fleet routes. Migration adds the column; older buckets read `0`. This is the "players could not join" signal a managed console shows next to the plan limit.

## [1.8.2] - 2026-10-22

### Added
- Fixed: `device` and `ip_address` bans were stored but never enforced — the session handshake only checked the user id, so a fresh account from a banned device or address connected freely. The handshake now refuses any account whose device id (`X-Aurix-Device` / `device.<id>` sub-protocol / `?device=`) or address matches an active device/IP ban (`403`, `This device is banned` / `This address is banned`). The server records each user's recent device ids (16 most recent), so `POST /v1/moderation/ban` with `scope: device` may omit `device_id` (bans every known device) and `scope: ip_address` may omit `ip_address` (bans the address of the last session); `bans.scope` is stored as the wire name (`ip_address`, previously `ipaddress`). E2E test `bans_by_account_device_and_address`.
- Docs: reference runs on the 1.8.1 build — a concurrency ramp 1000 → 8000 sessions on one 8 vCPU node (5000 participants at 2.68 cores, 100 % delivered, p99 8.65 ms; 8000 saturated the shared host at 82.6 %), noise suppression and mix re-measured without regression; the capacity section and the cloud sizing page quote the measured 5000-per-node figure. `--noise-suppression` runs need `media.noise_suppression.enabled = true` on the node — it is off by default and the node refuses the request otherwise.
- Unity: the push-to-talk state machine is `Aurix.Audio.PushToTalkState` (engine-free, unit-tested: hold, toggle, release delay, reset); `AurixVoiceBehaviour` exposes `PushToTalkTransmitting` and `OnPushToTalkChanged(bool)` for UI.
- Fixed: toggle push-to-talk in Unity and Godot could not switch off while a release delay was set — the toggled-off state re-opened the microphone on the next frame.
- Web: `attachPushToTalk` toggle mode now runs out `releaseDelayMs` on the way off, matching Unity/Godot/Unreal; the cookbook states the shared semantics.
- Fixed: Godot inspector properties were registered before their setters/getters were bound, so `push_to_talk_*` could not be assigned from GDScript or the inspector; properties are now registered last.
- Fixed: with push-to-talk configured, a freshly created client in Unity and Godot started unmuted until the first press/release; it now starts muted, and Godot drops a stale latch while disconnected.
- Godot: background/foreground lifecycle like Unity/Unreal — `stop_microphone_in_background` (default on) and `probe_after_background_seconds` (default 2) on `AurixVoiceClient`, driven by `NOTIFICATION_APPLICATION_PAUSED/RESUMED` and window focus.
- Godot: `push_to_talk_changed(transmitting)` signal + `is_push_to_talk_transmitting()` (parity with Unity `OnPushToTalkChanged` / Unreal `OnPushToTalkChanged`); the demo scene gained a PTT toggle (Space / gamepad X via InputMap) and an input-level bar.
- Docs: SDK overview gained a "same six steps in every SDK" table (token → connect → join → mute/PTT → positional → disconnect) with the exact Unity/Unreal/Godot/Web names.
- Godot smoke test covers the `push_to_talk_*` properties and the input meter; docs for Godot/Unity list the push-to-talk and meter APIs.

- Push-to-talk out of the box: Unity `AurixVoiceBehaviour.PushToTalkKey` / Input System `PushToTalkAction` (hold or toggle, release delay), Godot `push_to_talk_action` (InputMap), Web `attachPushToTalk(client, { keys, toggle, releaseDelayMs })` with `press()` for gamepads. Input level meters: core `capture_level/capture_energy` (C ABI, C++), Unreal `GetInputLevel/GetInputEnergy`, Godot `get_input_level`, Unity `InputLevel` + `OnInputLevel`.
- Unreal: push-to-talk lives in the plugin — `SetPushToTalkEnabled` (hold or toggle, release delay), `SetPushToTalkAction` (Enhanced Input action polled per tick, so keyboard/gamepad/touch bindings work without C++), `SetPushToTalkPressed`, `IsPushToTalkTransmitting`, `OnPushToTalkChanged`; the lobby sample forwards to it. The plugin now depends on the EnhancedInput engine plugin.

### Fixed

- Unreal: a duplicate `GetInputEnergy` declaration introduced with the input meter broke the plugin build; it is gone (the method returns the RMS of the last captured frame as before).
- Web and Node SDK `package.json` carry `repository` (url + directory) — npm provenance verification requires it; `release.yml` gained a manual `npm_publish` dispatch to re-publish an already released version.

## [1.8.1] - 2026-10-22

### Fixed

- Release workflow: `npm publish` of the Web SDK used a relative path that npm 11 parsed as a git specifier (`github:staged/...`); the Go module tag step no longer fails the release when Actions cannot push tags for commits touching workflow files (the releaser pushes `sdk/server/go/v<version>`).

## [1.8.0] - 2026-10-22

### Added

- Release publishes `@aurix/web-sdk` to npm through OIDC trusted publishing (no token in the repository, provenance attached), pushes the Unity package as the `upm` branch + `upm/v<version>` tag for OpenUPM / git-URL installs, and — with the Epic-linked container access — attaches an engine-compiled Unreal plugin (`RunUAT BuildPlugin -Rocket`, Linux) next to the source zip.
- Releases now ship the native core for Android (arm64-v8a / armeabi-v7a / x86_64, `aurix-client-<version>-android.tar.gz`), the Unreal plugin with Android support (`AurixClientLibrary` APL, `SupportedTargetPlatforms` + Android) and a prebuilt Godot addon (`aurix-godot-addon-<version>.zip` with GDExtension binaries for Linux x86_64/arm64, Windows, macOS universal and Android arm64); the source-only Godot zip is now `-source.zip`.
- `GET /health` reports cascade peers (`cascade.peers[]` with transport and RTT, `cascade.connected`) and a new gauge `aurix_cascade_peers{transport}` so a node that cannot reach its peers is visible without reading logs; retention docs gained a disk-footprint table and a production baseline.

### Fixed

- Cascade: packets from a source that is not an allowed peer are now reported at WARN once a minute per source with a NAT/hairpin hint (they were dropped silently at DEBUG), so a misrouted node is visible in the log.
- `server.external_ws_url` given as a bare host (`wss://voice.example.com`) is advertised with the `/ws` path, so clients that connect to exactly the advertised URL no longer hit 404.

- Godot: `regions_discovery_url` / `rank_regions` statics (region discovery parity with the C ABI); Node token-server example gains an Aurix Cloud mode (`AURIX_CLOUD_URL/PROJECT/TOKEN` → `POST /v1/projects/{id}/tokens`, region or coordinates hint).
- Godot: inspector group *Audio Defaults* on `AurixVoiceClient` — `preferred_codec`, `preferred_downlink_mode`, `input_gain`, `vad_threshold`, `vad_hangover_frames` — set without code, applied once the session is ready (parity with the Unity behaviour / Unreal settings).
- Unity Editor: `Aurix Voice ▸ Voice test window` — connect / join / leave / mute / reconnect against a real node without entering Play mode, roster with speaking / muted / priority / no-mic flags, quality (bars, MOS, loss, jitter, RTT) and transport stats, every event with error advice, a local microphone level test, project-setup check. URL / token / channel live in EditorPrefs (per user, never in the project).
- Unreal `FAurixVoiceSettings`: `InputGain`, `PreferredCodec`, `PreferredDownlinkMode` (the inspector fields the Unity behaviour has) — applied once the session is ready.
- `probe_connection(timeout)` in the core (ping now, no reply → drop and reconnect; free when the link is fine): C ABI `aurix_client_probe_connection`, Unreal `ProbeConnection`, Godot `probe_connection` — the native twin of Unity/Web `ProbeConnection()` / `probeConnection()` for "did we survive the background?" checks.
- Godot GDExtension: audio injection — `inject_audio(pcm, rate, channels, loop, gain, mix_with_microphone)` / `stop_audio_injection()` / `is_injecting_audio()` + `audio_injection_changed`, mixed into the capture bus or pushed from `_process` without a microphone (parity with Unity / Unreal / Web); `start_capture` reports capture availability.
- Unreal lobby sample: `OnPlayerLeft(DisplayName, EAurixLeaveReason)` (silent for out-of-range churn), `bCaptureUnavailable` per roster entry, `bSpeakingWhileMuted` in the status, `LeaveReasonToText` in the Blueprint library.
- Error helpers everywhere: core `is_player_facing_code`, C ABI `aurix_error_player_facing`, C++ `aurix::describe_error / error_retryable / error_player_facing`, Unreal `IsErrorPlayerFacing`, Godot `describe_error / is_error_retryable / is_error_player_facing`; `ReconnectNow` (Unreal) / `reconnect_now` (Godot) as the cross-SDK name of `NetworkChanged`.
- API parity getters that Unity/Web had and the native SDKs lacked: C ABI `aurix_client_transmission` / `channel_focus` / `is_priority` / `user_id` / `is_capture_available` / `input_gain` (+ C++ wrappers), Unreal `GetTransmission` / `GetChannelFocus` / `IsPriority` / `GetUserId` / `IsCaptureAvailable` / `GetInputGain`, Godot `get_transmission` / `get_channel_focus` / `is_priority` / `get_user_id` / `is_capture_available` / `get_input_gain`; core `Client::channel_focus()`.
- `voice_cli` example (`cargo run -p aurix-client --example voice_cli -- <ws-url> <token> [channel]`): interactive console voice client for support and QA — join/leave/mute/tx/focus/pos/vol/priority, `play file.wav` as the microphone, `record out.wav` of the remote mix, `who` (mute / speaking / priority / no-mic), `stats`, `session`, live event log (`--json`), forced reconnect. No audio device needed.
- Unreal: audio injection — `InjectAudio(Pcm, SampleRate, Channels, bLoop, Gain, bMixWithMicrophone)` / `StopAudioInjection()` / `IsInjectingAudio()` + `OnAudioInjectionChanged`, mixed into the capture thread or pushed from Tick when no microphone is open (parity with Unity `InjectClip` and Web `injectAudio`).
- Microphone diagnostics (Vivox-style participant diagnostic states): clients report `SetCaptureAvailable` (no device / permission denied / open failed) and every roster carries `capture_unavailable` + a `CaptureStateChanged` message — Unity `Participant.CaptureUnavailable` / `OnParticipantCaptureChanged`, Unreal `bCaptureUnavailable` / `OnParticipantCaptureChanged` / `SetCaptureAvailable`, Web `captureUnavailable` / `participantCaptureChanged` / `setCaptureAvailable()`, Godot `participant_capture_changed`, C ABI `aurix_client_set_capture_available` + `AURIX_EVENT_PARTICIPANT_CAPTURE_CHANGED`. The built-in capture paths report it automatically. Plus `SpeakingWhileMuted` (core event, Unity `AurixVoiceBehaviour.OnSpeakingWhileMuted`, Unreal `OnSpeakingWhileMuted`, Web `speakingWhileMuted`, Godot `speaking_while_muted`) for the "you are muted" hint.
- Error advice as code: `AurixError::describe_code` / `is_retryable_code`, C ABI `aurix_error_describe()` / `aurix_error_retryable()`, Unity `AurixErrors.Describe/IsRetryable/IsPlayerFacing`, Unreal `DescribeError` / `IsErrorRetryable` (Blueprint), Web `describeError` / `isErrorRetryable` / `isErrorPlayerFacing` — the cookbook's "what to do" table for every wire code.
- Unreal: capture device hot-swap — `CaptureDevicePollSeconds` (default 2) re-lists microphones; a vanished device falls back to the system default (`OnCaptureDeviceChanged`), plug/unplug fires `OnCaptureDevicesChanged`; `GetCaptureDeviceName()`.
- Unreal: `AurixClientLibrary.tps` third-party notice for the native library (Fab/Marketplace submissions).
- `ParticipantLeft` carries a `reason` (`left`, `timeout`, `kicked`, `banned`, `out_of_range`, `channel_closed`, `replaced`; absent from older servers = `left`). Exposed as `Event::ParticipantLeft.reason`, `aurix_event_message()` on `AURIX_EVENT_PARTICIPANT_LEFT`, Unity `OnParticipantRemoved`, Unreal `OnParticipantRemoved` (`EAurixLeaveReason`), Web `participantLeft(channelId, userId, reason)`, Godot `participant_removed`.
- Unity: `AurixPositionalSource` — the local player's pose goes to a positional channel at a fixed rate (only when moved) and remote talkers' voices can be attached to their avatars for in-engine 3D audio; samples `NetcodeProximity` (Netcode for GameObjects) and `MirrorProximity` (Mirror).
- Web: `pageLifecycle` option (default on) and `probeConnection(timeoutMs)` — on `visibilitychange` / `online` / `pageshow` a pending reconnect runs immediately and an open socket is pinged, so one killed while the tab was in the background is replaced at once instead of after the keepalive timeout.
- Recovery deadline: `ReconnectPolicy::deadline` (core, default 30 s; FFI `reconnect_deadline_ms`, Unreal `RecoveryDeadlineSeconds`, Unity `Reconnect.DeadlineSeconds`, Web `reconnect.deadlineMs`) — the client gives up by wall-clock time since the drop as well as by attempts; `Event::Recovering` carries `deadline_in`.
- Mobile: Unity `ReleaseMicrophoneWhenMuted` / Unreal `bReleaseCaptureWhenMuted` release the microphone device while muted (no OS recording indicator during a mute) and reopen it on unmute; Unity `ForceMonoOutput` downmixes the voice output for phones on speakerphone.
- Unreal: background / foreground handling — `bStopCaptureInBackground` releases the microphone while the app is suspended and reopens it on return; `ProbeAfterBackgroundSeconds` probes the control connection after a long suspension (`NetworkChanged`).

## [1.7.0] - 2026-10-21

### Added

* **Web SDK: `transport: 'websocket'`** — AURX media as binary frames on the control WebSocket
  (the node's `media_tunnel`, until now used by the native SDKs only): the browser path for
  networks where neither UDP (WebTransport, WebRTC host candidates) nor TURN gets through —
  HTTP-only reverse proxies and tunnels. Same WebCodecs Opus pipeline, per-speaker slots, E2EE
  in the page, heartbeats and stats as the WebTransport path; `'auto'` still prefers
  WebTransport, then WebRTC, and moves to the tunnel only after WebRTC failed on this network
  (new `webRtcConnectTimeoutMs`, default 10 s, or an ICE `failed`). `SessionInitAck.media_tunnel`
  is now read; `ClientStats.transport` / the `mediaTransport` event may report `'websocket'`.
  Internally the AURX session logic (`SessionBind`, seal/open, heartbeats, anti-replay, loss
  accounting) moved from `AurxWebTransport` into the shared `AurxLink`; `AurxWebTransport`'s
  public API is unchanged.
* **Rooms demo** (`examples/rooms`) — a complete voice-conference app on one node: link-joinable
  rooms, a pinned Lounge with a native bot (`aurix-client`) playing stereo music, readings, a
  field recording and generated test signals, chat with `!np` / `!next` / `!list`, speaking
  rings, per-participant mute, live RTT/loss/jitter/transport, RU/EN, phone layout. Backend on
  `@aurix/server-sdk` (rooms ⇄ `rooms/<slug>` channels, one-channel session tokens, SSE "now
  playing", strict CSP), frontend on `@aurix/web-sdk`, `deploy/run.sh` for PostgreSQL + Redis +
  node + Caddy + optional ngrok. CI builds and tests all three parts.

* **Web SDK: adaptive playout buffer for the AURX paths (WebTransport, WebSocket tunnel).**
  The per-speaker playout queue used to prime a fixed 40 ms and play silence on every underrun.
  It now re-targets on each packet from the interarrival jitter estimate and the (slowly
  decaying) peak late arrival, 40–240 ms (gaps longer than the deepest buffer are a stream
  pause, not jitter), grows immediately after an underrun and shortens a queue that stays
  above target one pitch period at a time by overlap-add (WSOLA-style); missing frames are concealed from history
  (pitch repetition with fade-out) and the return to real audio is crossfaded. New
  `AurxPlaybackStats.targetDelayMs` / `depthMs` / `concealedSamples` / `trimmedSamples`;
  `ClientStats.jitter` and `concealedSamples` on these paths are now measured rather than
  derived from the underrun count. Exported `playoutTargetFrames`, `AURX_PLAYOUT_MIN_FRAMES`,
  `AURX_PLAYOUT_MAX_FRAMES`.

### Fixed

* **Soak: the leak budget no longer fails on load redistribution, and the harness no longer
  mistakes glibc for a leak.** The nightly soak had been red since 1.6.0 on three resource
  violations, none of them a leak. A node's RSS and open fds follow the sessions it hosts
  (about 45 MB / 30 fds empty, 63 MB / 48 fds with 16 sessions), and the kill hooks move every
  player onto the surviving node and bring the victim back empty — so the first-vs-last-quarter
  comparison was weighing an empty node against a full one. Node samples are now grouped by
  `aurix_active_sessions` and each group is judged on its own timeline, so a node that grows at
  constant load is still caught. The harness's own RSS grew by ~22 MB per failover while its
  live heap stayed flat (heaptrack: 60 MB throughout, 0.6 MB unfreed at exit): every bot's QUIC
  endpoint callocs a ~3 MB receive buffer, and once glibc's dynamic mmap threshold had grown
  past that size the replacements were carved out of the brk heap and zeroed by hand, leaving
  freshly resident pages behind. The harness pins `M_MMAP_THRESHOLD` so those buffers stay
  mmap'd and return to the kernel with their endpoint.
* **Web SDK: WebSocket-tunnel media death now resumes the session immediately.** When the
  tunnel's heartbeats went unanswered the SDK tried to rebind media over the same control
  socket — which was the dead TCP connection itself — and only the control keepalive (~37 s)
  or the browser's closing handshake eventually ended it. The socket is now dropped as soon as
  the media path is declared dead and the session resumes on a fresh one; the stale socket's
  late `onclose` is ignored. The keepalive timeout takes the same path.
* **Web SDK: no stray `unhandledrejection` when a WebTransport session closes.** Chromium keeps
  an internal promise per datagram handed to the network service and, with
  `outgoingMaxBufferedDatagrams` above one, resolves `write()` before it settles; closing the
  session then rejects the still-in-flight ones with `WebTransportError("The session is
  closed.")` that no script holds, and the page logged an uncaught error it could not attribute
  (Godot Web / Unity WebGL error hooks saw it as a failure). Exactly that error, from source
  `session`, is now swallowed for three seconds after an Aurix transport ends; every other
  rejection still surfaces.
* **Web SDK: AudioWorklet / worker sources after minification.** The AURX playback/capture
  worklet, the voice-effects and viseme worklets and the E2EE worker were serialised with
  `Function.prototype.toString()` and then *called by their original name*; a bundler that
  renames identifiers (any production Vite/Rollup/esbuild build) produced a module that failed
  with `ReferenceError` and `The node name 'aurix-aurx-capture' is not defined`. The serialised
  function is now invoked as an expression; a test mangles the compiled SDK and evaluates every
  generated source. Second half of the same bug: rolldown (Vite 7) lowers top-level classes to
  anonymous class expressions, so serialising `E2eeSenderKey`, the effect stages and
  `VisemeAnalyzer` one by one yielded `class{…}` statements — `SyntaxError: Unexpected token '{'`
  at worker start, and E2EE / voice effects / visemes did not run in such a build. Every worker
  and worklet now serialises one function that declares all of its units, so a minifier renames
  the classes and their cross-references together; the mangling test also anonymises classes.
  `E2eeSenderKey`, `E2eeReplayState`, `E2eePeerKeys`, `FrameCrypto`, the `*Stage` classes,
  `VoiceEffectChain` and `VisemeAnalyzer` remain exported (as constructors with interface types).

### Security

* rustls 0.23.46 (RUSTSEC-2026-0346/0347/0348/0349), rustls-webpki 0.103.16
  (RUSTSEC-2026-0382), webpki-roots 1.0.10 (RUSTSEC-2026-0381); the unpatched webpki-roots 0.26
  line is no longer in the dependency tree.

### Changed

* **Outbound TLS trust stores.** The WebSocket clients (native core control channel, the
  API's live-stream proxy, the recorder's live link) build their rustls configuration from
  `aurix_common::tls::mozilla_roots_client_config()` — ring plus the bundled Mozilla roots from
  the `webpki-roots` 1.x release the workspace pins — instead of the root bundle the WebSocket
  crate ships (a 0.26 series with no fix for RUSTSEC-2026-0381). PostgreSQL TLS (`sslmode=` in
  `database.url`) now trusts the operating system's certificate store (sqlx
  `tls-rustls-ring-native-roots`): a server certificate from a public CA keeps working, a
  private CA goes through `sslrootcert=` as before, and the bundled root list is gone from that
  path.
* **Builds warning-free on Rust 1.99.** Participant-slot reservation in `MediaChannel` and the
  SFU uses an explicit compare-exchange loop (`reserve_slot`) rather than the now-deprecated
  `AtomicU32::fetch_update`; the MSRV stays 1.88.

* **SDK `loss_percent` is measured over at least 200 expected frames.** The native core, the
  Web SDK and the Unity C# client reported the loss of the last quality period alone; with a
  1 s heartbeat / `getStats()` interval that is ~50 frames, where a steady 20 % random loss
  reads anywhere between 10 and 30 % from one period to the next (the loss the client reports
  to the node, and the node's `receivers_loss_percent`, wobbled with it). The window now pools
  the most recent periods until they cover 200 expected frames (4 s of audio; one period at
  the default 5 s heartbeat is unchanged), restarts on a counter reset and keeps at most 16
  periods on a silent channel. `LossWindow.MIN_EXPECTED` / `MAX_PERIODS` are exported by the
  Web SDK.

## [1.6.0] - 2026-09-23

Hardening release: no new protocol features. `aurix doctor` preflight, verified backup/restore
drill, a multi-hour soak harness with fault rotation, alert rules and a Grafana dashboard for the
1.5 media paths, a load generator for every transport and processing path with measured
reference runs, and the fixes those runs surfaced (cascade anti-replay window under load,
WebTransport socket buffers, close-reason ordering in the SDKs). No migrations; protocol, REST,
SDKs and the Redis key layout are unchanged from 1.5.0 — nodes and clients can be upgraded in
any order.

### Added

* **`aurix doctor`** — local preflight on the node host, no credentials needed: loads the
  configuration exactly like the node (`configs/default` + file + `AURIX__*`), runs the node's
  validation plus a production-mode preview, checks every configured TCP/UDP listener (free
  before start, all bound while a node is running — detected via `/health`), parses the
  API/media/WebTransport certificate pairs (chain, key, permissions, expiry, SAN vs
  `quic_server_name`, ≤ 14-day WebTransport validity, SHA-256 pin), handshakes QUIC, the TLS
  tunnel and WebTransport against a running node and compares the *served* certificate with
  the configured one, opens Redis in the configured mode (direct / Sentinel / Cluster) and
  `PING`s, connects to PostgreSQL and reports migration state (applied, pending, checksum
  drift, failed rows, versions from a newer build) **without running anything**. Human or
  `-o json` output, exit `2` on failure, `--strict` for warnings, `--skip-remote` /
  `--skip-probes`; URL passwords and every secret configuration value are scrubbed from the
  report. Runs in CI against the E2E node and in the chaos harness (`doctor` scenario, Sentinel
  and Cluster) ([CLI](docs/src/backend/cli.md)).
* **Backup, restore drill, restore.** `tools/backup/run.sh backup | verify | restore`:
  `backup` exports a `REPEATABLE READ` snapshot, hands it to `pg_dump --snapshot` (custom
  format, no owners/privileges) and counts every table *in that snapshot*, so the manifest
  (`manifest.json`: schema version and `_sqlx_migrations` rows, per-table row counts, SHA-256
  and size of the dump and of the optional recordings tarball, masked source URL) describes the
  dump exactly even while nodes write; `verify` restores into a throw-away database
  (`aurix_restore_drill_…`, dropped afterwards, also on failure), compares row counts and
  migration rows with the manifest and exits non-zero on any difference or checksum mismatch;
  `restore` refuses non-empty targets without `--force`, restores in one transaction with
  `--exit-on-error`, runs the same comparison and unpacks the recordings. Client tools can run
  inside the database container (`AURIX_BACKUP_PG_TOOLS="docker compose exec -T db"`). CI backs
  up the live-E2E database under load, drills it, restores it, runs `aurix doctor` against the
  result and checks that an older backup surfaces as pending migrations. New chapter
  [Backup and restore](docs/src/operations/backup-restore.md): what is durable, the secrets
  the dump does not contain, the restore procedure (stop nodes → secrets → restore → doctor →
  one node → fleet), version skew in both directions (no rollback of migrations), PITR,
  privacy of backups, schedules.
* **Soak harness.** `tools/soak/run.sh` + the `aurix-soak` bot runner keep the two-node chaos
  topology under real native clients (`aurix-client`: SessionBind, join, Opus over QUIC/UDP/TLS,
  resume, failover, token refresh) for hours while node kills, Redis failover, PostgreSQL
  restarts, a UDP blackhole (→ TLS tunnel fallback and back) and a netem loss/delay/reorder
  window run in rotation. Hearing ratio,
  loss, replay/auth counters, recovery time per fault, node/harness RSS and fd growth and
  leftover sessions are asserted; JSONL report + summary. Nightly 90 min run in the `Soak`
  workflow, longer runs by dispatch or on a dedicated host
  ([Development and load testing](docs/src/operations/development.md)).
* **Alerts and dashboard for the 1.5 media paths.** `deploy/prometheus-alerts.yml` gained the
  `aurix-transports`, `aurix-processing` and `aurix-cascade` groups (23 rules): QUIC / TLS
  tunnel / WebTransport handshakes failing or never binding, connection caps reached, downlink
  drops and malformed frames per transport, a failed WebTransport certificate rotation,
  rejected uplink packets, the noise-suppression pool full or erroring, server-mix frames
  dropped, live streams dropping frames / stuck reconnecting / losing their consumer, speaker
  slots rejecting joins, cascade peers unconfirmed, the cascade TCP fallback active and
  dropping. New Grafana dashboard `deploy/grafana/dashboards/aurix-media-paths.json` (sessions
  per transport, handshake outcomes and failure ratios, packet and drop ratios, certificate
  rotations, noise suppression, downlink mixers, speaker slots, live streams, cascade links).
  New metrics: `aurix_speaker_slot_events_total{event}` (`rejected` / `waited` / `demoted` /
  `admitted`), `aurix_live_streams{mode}`, `aurix_live_streams_reconnecting`,
  `aurix_live_stream_frames_total{outcome}`, `aurix_live_streams_closed_total{reason}`.
  `tools/observability/check.py` (CI, with `promtool check rules`) fails when a rule or panel
  references a metric or label the node does not register
  ([Observability](docs/src/operations/observability.md)).
* **Load generator for every media path, measured capacity.** `aurix-loadtest --transport
  udp | quic | tls | webtransport | tunnel` drives 1000+ sessions over UDP, QUIC and the TLS
  tunnel through the native client core, over WebTransport like a browser and over the
  WebSocket tunnel; `--opus` sends real Opus frames, `--mix` / `--noise-suppression` request the
  server mix and server-side denoising through the real control messages (acknowledgements and
  refusals are counted), `--listen-only` gives listeners listen-only grants (shared mixer /
  audience shape), repeated `--ws` + `--metrics` spread the sessions over several nodes so the
  channels cascade, `--warmup-ms` waits for cascade discovery. The JSON report carries a
  `run_id`, the configuration, per-node before/after Prometheus deltas (packets, transport,
  mixer, noise-suppression and cascade counters, CPU seconds, RSS, fds) and the generator's own
  cost. Completed reference runs — five transports, noise suppression, shared-mixer and
  mix + denoise at the host limit, two-node cascade over UDP and over the TCP fallback — with
  exact commands and conditions are in
  [Development and load testing](docs/src/operations/development.md#reference-runs-160); the
  [Capacity](docs/src/operations/scaling.md#capacity) section is derived from them.

### Fixed

* Cascade: a node's envelope counter is taken by whichever receive worker seals a frame, so
  frames reach the wire slightly out of counter order; under load the 64-packet anti-replay
  window rejected the stragglers as `Replayed cascade packet` (168 of 5.4 M frames in a two-node
  TCP-fallback load test). Cascade links now use a 4096-packet window (`WideReplayWindow`);
  client sessions keep the 64-packet window.
* WebTransport: the endpoint socket was bound with the OS default buffers instead of asking for
  the 4 MiB media socket buffers the UDP/QUIC endpoint uses; with 1000 sessions it lost ~11 % of
  downlink datagrams. It now requests the same buffers — the kernel caps them at
  `net.core.rmem_max` / `wmem_max`, so raise those (the load test used 16 MiB) as for UDP.
* Native TLS tunnel (`aurix-client`): the close reason is published before the closed flag, so a
  reader that observes the link closed never sees an empty reason.
* Web SDK WebTransport: `close()` records the reason and state before tearing the transport down,
  so `onClose`/state observers see a consistent pair.
* `aurix_active_participants` was registered but never updated; it now reports the number of
  channel memberships on the node.
* Unity native TLS tunnel: `TlsMediaTunnel.CloseReason` is now set before `IsClosed` flips, so an
  observer that sees the link closed always sees why (the `Closed` event still fires last).

## [1.5.0] - 2026-09-23

Feature release: the roadmap items behind the former "limitations" list — Redis Cluster,
RTT-measured multi-level cascade with TCP fallback, a TLS media tunnel and WebTransport for
strict firewalls, speaker demotion, server-side live-stream mixing with outage buffering,
opt-in server-side noise suppression, PCMA, stored transcripts and exactly-once per-device chat
delivery. Migrations `20240101000021` … `20240101000024` are applied on start; the protocol and
REST additions are backwards compatible with 1.4 clients and SDKs, but the Redis key layout
changed (restart every node on this version before relying on cross-node failover) and the
`aurix_noise_suppression_frames_total` path label for G.711 is `g711` (was `pcmu`).

### Added

* **Redis Cluster.** `redis.cluster = ["redis://…", …]` (env `AURIX__REDIS__CLUSTER`, exclusive
  with Sentinel) runs the control plane against a Redis Cluster: slot-aware client with
  `MOVED`/`ASK` handling and topology refresh, hash-tagged session (`session:{id}:*`) and user
  (`user:{id}:*`) keys so the ownership CAS scripts and multi-key `DEL`s stay same-slot, and
  cross-node events over sharded Pub/Sub (`SSUBSCRIBE`/`SPUBLISH`, Redis 7 / RESP3) with
  `redis.sharded_pubsub = false` as the classic fallback. Losing the master that owns the event
  slot detaches the subscriber (`/ready` → 503) until the replica is promoted and the node
  re-subscribes. Live tests (`AURIX_E2E_REDIS_CLUSTER`) and the chaos harness
  (`AURIX_CHAOS_REDIS=cluster`, six-node cluster, shard kill under load) cover it; the CI `chaos`
  job now runs both the Sentinel and the Cluster fleet. Key layout is compatible with existing
  standalone/Sentinel deployments only after all nodes restart on this version (session and
  user keys changed names; in-flight mirrors of older nodes are not read).
* **Cascade: measured links, deeper trees, TCP fallback.** Every node pings its cascade peers
  (`media.cascade_probe_interval_ms`, 1 s; sealed `Heartbeat` ping/pong on the cascade port),
  publishes the smoothed RTT and transport per peer to the new `media_node_links` table
  (migration `20240101000020`) and reads the fleet-wide link matrix back on every
  reconciliation pass. `region_tree` hubs are now ranked by it — candidates that reach every
  node they must talk to first, relay-only next, lowest RTT, then the channel hash — and the
  tree grows a level where links are blocked: a *core hub* joins two hubs that do not reach
  each other (or only much slower), and a region whose hosts do not reach each other becomes a
  star around its hub; the hop cap is `MAX_RELAY_HOPS` = 5. A peer that misses three UDP probes
  is reached over **TCP on the same cascade port** (`media.cascade_tcp_fallback`, default on):
  length-prefixed frames of the very same sealed envelopes, `Hello`-authenticated inbound
  connections, per-peer anti-replay, bounded queues (drops counted in
  `aurix_cascade_tcp_dropped_total`), back to UDP as soon as it answers. New
  `GET /v1/nodes/links` (`nodes:read`) / `aurix node links` and
  `aurix_cascade_links{transport}` expose the table. Nodes without link probes keep working in
  a mixed fleet (their links count as unmeasured, and they still drop envelopes deeper than
  their own 3-hop cap, so upgrade hubs first). Live E2E now blocks UDP between the hubs
  with `iptables` (`AURIX_E2E_SUDO_IPTABLES=1`) and checks audio, table and metrics through the
  fallback and back.
* **Dedicated TLS media tunnel (TCP/443) for native clients.** `media.tls_tunnel_port` (default
  `0` = off; run it on 443 or behind a TLS-passthrough Caddy/Traefik) opens a TLS 1.3 listener
  (ALPN `aurix-tunnel/1`, `tokio-rustls`) that carries the very same sealed AURX packets as
  `u16`-length-prefixed frames — AURX authentication, anti-replay, E2EE and the 1400-byte packet
  bound are unchanged; a zero-length, oversized or truncated frame closes the connection. The
  listener shares the QUIC certificate (`quic_cert_path`/`quic_key_path` or the generated
  self-signed one) and its `host:port` list plus the SHA-256 pin are advertised in
  `SessionInitAck.tls_tunnel` (`media.tls_tunnel_advertise` overrides the addresses when a proxy
  fronts the node). Bounded downlink queues (`tls_tunnel_queue_packets`), a connection cap
  (`tls_tunnel_max_connections`) and a bind timeout (`tls_tunnel_bind_timeout_ms`) protect the
  node; `aurix_tls_tunnel_{packets_total,handshakes_total,connections,sessions}` and
  `media_path = "tls"` in session stats expose it. **Native core** (`ClientConfig.tls_tunnel`,
  `MediaPathPolicy::TlsOnly`, `MediaPath::Tls`, `SessionInfo.media_tls`; C ABI
  `AURIX_MEDIA_TLS` = 5, `AURIX_MEDIA_PATH_TLS_ONLY`, C++/Unreal/Godot bindings) and the
  **Unity C# SDK** (`TlsMediaTunnel` on `SslStream`, `MediaPathPolicy.TlsOnly`,
  `MediaPath.Tls`, `AurixVoiceClient.TlsTunnel`) pin the advertised certificate, require the
  ALPN and slot the tunnel into `Auto` after QUIC and UDP and before the WebSocket tunnel: a
  blocked-UDP bind falls to TLS, a TLS session re-probes UDP periodically and moves back, a TLS
  connection the node closes falls to the WebSocket tunnel, and a resumed session re-binds over
  TLS. Covered by listener tests (framing, ALPN/pin refusal, bind timeout, queue overflow, cap),
  client↔SFU integration tests, Unity tests against a TLS 1.3 fake node and a live E2E that
  black-holes UDP with `iptables`. Certificate renewal stays the operator's job (no ACME).
* **AURX over WebTransport for browsers.** `media.webtransport_port` (default `0` = off; meant
  for UDP/443, separate from `media.port`) runs an HTTP/3 endpoint (`wtransport`) whose
  WebTransport session at `/aurix` carries sealed AURX packets one per QUIC datagram — the same
  bytes a native QUIC client sends, so `SessionBind` ownership, authentication, anti-replay, the
  1400-byte bound, E2EE frames, mixed downlinks and `BitrateCommand` are the AURX ones and a
  browser session is a native (`aurx`) session to the router: per-speaker streams, no SDP/ICE/
  TURN, no WebRTC. Certificates: an operator PEM pair (`webtransport_cert_path`/`key_path`, Web
  PKI, advertise the DNS name in `webtransport_advertise`) or — the default, fine for bare IPs —
  a node-generated short-lived ECDSA P-256 certificate (`webtransport_cert_days`, 1–14) that is
  rotated at half its validity; both the current and the next hash go to browsers in
  `SessionInitAck.webtransport { urls, cert_sha256 }` for `serverCertificateHashes`. Bounded
  downlink queues (`webtransport_queue_packets`), a connection cap
  (`webtransport_max_connections`), a bind timeout (`webtransport_bind_timeout_ms`) and the
  20 s idle timeout protect the node; `aurix_webtransport_{packets_total,handshakes_total,
  connections,sessions,cert_rotations_total}` and `transport = "webtransport"` in `MediaBound` /
  session stats expose it. **Web SDK**: `transport: 'auto' | 'webrtc' | 'webtransport'`
  (`auto`, the default, takes WebTransport when the node advertises it and the browser has
  WebTransport datagrams + WebCrypto + WebCodecs, otherwise — or when every advertised URL
  fails — negotiates WebRTC as before; `webtransport` fails `connect()` instead of falling
  back; `webrtc` never tries), `webTransport: { connectTimeoutMs, heartbeatIntervalMs,
  heartbeatLossLimit, opus, idleTimeoutMs }`, `client.mediaTransport`, the `mediaTransport`
  event and `ClientStats.transport`. On this path the browser runs Opus itself through WebCodecs
  (`AudioEncoder`/`AudioDecoder`, 20 ms AudioWorklet capture) with the full parameter set the
  native SDKs have — complexity, signal, application, expected loss, FEC, DTX, CBR, bitrate —
  merged from the channel policies exactly like the native core; downlink SSRCs become sources
  of the same spatial renderer (HRTF, per-participant gains, visemes, ducking) as WebRTC tracks,
  server-processed frames carry the receiver's gain/direction, E2EE frames are decrypted in the
  page, heartbeats give RTT/loss for `QualityReport`, a session that loses the path
  re-establishes media (WebRTC when `auto`) with a continuous sequence counter. Covered by 22
  focused SDK tests against a fake WebTransport node (capability blocker, hash filtering,
  `SessionBind`, URL fallback, capture routing plain/E2EE, playback, stats, mute, reconnect,
  packet-size drops, heartbeat RTT/loss, `SessionClose`, `BitrateCommand`, strict/auto/webrtc
  policies, sequence continuity, bind-retry cleanup, heartbeat opt-out), client↔SFU integration tests over a real
  `wtransport` client (bind, media both ways, browser↔native UDP peer, wrong path/pin/key/
  unbound refusals, session replacement, connection cap) and a Chromium E2E
  (`sdk/web/test/browser/webtransport_e2e.py`, in the `godot-web` CI job) with strict/auto/
  WebRTC tabs sharing a channel, cross-transport audio, mute and E2EE. Browsers missing any of
  WebTransport datagrams, `serverCertificateHashes` (for the node-generated certificate),
  WebCrypto or WebCodecs Opus stay on WebRTC under `auto` (Chromium-based browsers have the set).
  `getParticipantStreams()` / the `participantStreams` event list the rendered SSRC slots as
  `{ mid: 'wt:<ssrc>', userId, stream: undefined, live: true }` (there is no `MediaStream`;
  `AurixBridge` hosts — Unity WebGL, Godot Web — get the same layout and a `remoteAudio`
  report for the Web Audio graph), the datagram queues are tuned for a busy page (64 outgoing /
  256 incoming buffered datagrams, 500 ms max age) and WebCrypto backlogs after a main-thread
  stall are bounded and dropped (counted in `packetsDroppedLocally`) instead of piling up
  behind heartbeats.
* **Speaker admission at `audience.max_speakers`.** `audience.speaker_admission` decides what
  happens to a joiner with a speaking grant once every slot is held: `reject` (the previous
  behaviour, `channel_full`), `wait` (joins as an effective listener, `ChannelJoinAck.
  waiting_to_speak`, gets a slot when one frees — priority speakers and moderators first, then by
  waiting time) or `demote` (like `wait`, plus a plain speaker silent for
  `audience.demote_idle_ms`, default 3 s, yields its slot to a waiting member that is trying to
  speak — longest idle first, quietest on a tie; a joining priority speaker, moderator or
  administrator takes the least recently active plain speaker's slot at once). Priority
  speakers, moderators and administrators are never demoted; the persisted grant never changes,
  only the effective role, so a demoted member is a listener for the router (frames dropped),
  the roster and the mixer until it is admitted again. Remote speakers count against the cap
  across the cascade and role changes travel between nodes. New `RoleChanged` control message
  (`reason` = `speaker_demoted` / `speaker_admitted`; channels with `hide_listeners` show it as
  a leave/join to the members that see the user), `participant.role_changed` webhook/SSE
  event, `waiting_to_speak` on `GET /v1/channels/{id}/participants` memberships (migration 21),
  and `participantRoleChanged` / `waitingToSpeak` (Web, `AurixBridge` hosts),
  `OnParticipantRoleChanged` / `IsWaitingToSpeak` (Unity, Unreal), `participant_role_changed` /
  `is_waiting_to_speak` (Godot) and `AurixEventParticipantRoleChanged` /
  `waiting_to_speak` (C ABI) in the SDKs.
* **Live audio streams: server-side mix, outage buffering, fleet-wide access.** `mix=true`
  (pull query parameter / `CreateStreamRequest.mix`) turns a stream into one server-side mix of
  the selected, consenting, non-E2EE talkers — one 20 ms frame per tick with an all-zero user id
  and SSRC 0, Opus at `recording.live.mix_bitrate` (64 kbit/s) or PCM, soft-clipped, with limited
  concealment while a talker's packets are late; at most `recording.live.max_mix_streams` (16)
  mixers per node (`409` beyond, `0` disables). A stream now survives its consumer:
  `recording.live.outage_buffer_ms` (10 s, ≤ 5 min, `0` = off) of frames are kept in order while
  a pull consumer is away (`state: reconnecting`) or a push target is re-dialled, and replayed on
  reconnect after a fresh `hello` (`reconnects` bumped) and a `dropped` frame if the window
  overflowed; past the window the stream ends. Streams belong to the fleet: ownership and status
  live in the new `live_streams` table (migration 22, `node_id` on `LiveStream` and in `hello`),
  so `GET /v1/audio/streams`, `GET`/`DELETE …/audio/streams/{id}` (`202` when the stop is
  forwarded to the owner) and `pull?resume=<id>` (relayed to the owner with the caller's
  credentials) work on every node, a node that hosts none of the channel's participants may
  own its stream (it pins the channel so the cascade relays the audio to it), and rows of a
  vanished node are pruned with it. Tenant scoping applies to every remote view.
* **Server-side noise suppression (opt-in).** `[media.noise_suppression]` (`enabled = false`,
  `level = high | moderate | low`, `max_sessions = 256`, `bitrate = 32000`) lets a node denoise
  a session's uplink itself for clients that run no capture DSP: the RNNoise-class model of the
  native core (`nnnoiseless`, pure Rust, 48 kHz mono, 10 ms blocks) over the decoded Opus
  frame, re-encoded at `bitrate` with the same duration and in-band FEC, or inside the PCMU
  transcode where the samples are already PCM — before the frame reaches receivers, recording,
  transcription, the server mixes and the cascade. A session asks with the new
  `SetNoiseSuppression { enabled }` control message and gets `NoiseSuppressionChanged`
  (`SessionInitAck.noise_suppression` advertises the option, `NOISE_SUPPRESSION_UNAVAILABLE`
  / 503 when it is off or `max_sessions` are busy; kept in `ReceiverPreferences.noise_suppression`
  across resume/failover), or a channel sets `ChannelConfig.noise_suppression = true` to clean
  every uplink into it — rejected together with `stereo` or `e2ee`, and when the node cannot
  honour it the frames pass uncleaned. E2EE frames and frames into stereo channels are never
  decoded; a frame a native client sends to several channels is cleaned once and the result
  reused. Metrics `aurix_noise_suppression_sessions`,
  `aurix_noise_suppression_frames_total{path,outcome}`. SDKs: `setServerNoiseSuppression` /
  `serverNoiseSuppression` / `serverNoiseSuppressionChanged` + `sessionInfo.noiseSuppression`
  (Web, `AurixBridge` hosts), `SetServerNoiseSuppressionAsync` / `ServerNoiseSuppression` /
  `OnServerNoiseSuppressionChanged` (Unity native + WebGL), `set_server_noise_suppression` /
  `server_noise_suppression` + `Event::NoiseSuppressionChanged` (native core;
  `aurix_client_set_server_noise_suppression`, `AURIX_EVENT_SERVER_NOISE_SUPPRESSION_CHANGED`,
  `AurixSessionInfo.noise_suppression` in the C ABI / C++), `SetServerNoiseSuppression` /
  `IsServerNoiseSuppressionEnabled` / `OnServerNoiseSuppressionChanged` (Unreal),
  `set_server_noise_suppression` / `server_noise_suppression_changed` (Godot native + Web).
* **PCMA (G.711 A-law) and end-to-end encrypted G.711.** `SetAudioCodec { codec: "pcma" }`
  joins `"pcmu"` as a per-session fallback for native AURX clients: the same 8 kHz / 64 kbit/s
  frames, A-law companded, flagged with the new `PacketFlags::Pcma` (`0x0010`, the never-used
  `KeyFrame` bit; `Pcmu` stays `0x2000`). In plaintext channels the node transcodes each law at
  the edge exactly as it did PCMU — a PCMA uplink becomes narrowband Opus, an Opus/PCMU speaker
  reaches a PCMA listener re-encoded in A-law — and frames in the wrong law for the session are
  dropped. In **E2EE channels G.711 now works**: a `Pcmu | E2ee` / `Pcma | E2ee` frame is
  relayed sealed with its codec flag, byte for byte and only to capable members, like E2EE Opus
  (the node never decodes, transcodes, mixes, records, transcribes or denoises it); every SDK
  picks the decoder from the flag after opening the frame, browsers over WebTransport included.
  The negotiated law survives resume and cross-node failover (`ReceiverPreferences.codec`).
  Metrics are now per law: `aurix_g711_sessions{codec}` and
  `aurix_g711_frames_total{codec,direction,outcome}` replace `aurix_pcmu_sessions` /
  `aurix_pcmu_frames_total` (update dashboards and alert rules). SDKs: `AudioCodec.Pcma`
  everywhere — `G711Codec(AudioCodec)` (`PcmuCodec` kept as the μ-law alias), `AurxPacket.CodecFlag`
  / `CodecOf`, E2EE uplink for any codec (Unity); `Law::A` in `aurix_common::g711`,
  `AURIX_CODEC_PCMA` in the C ABI / C++ / Unreal `EAurixAudioCodec::Pcma` / Godot `CODEC_PCMA`;
  `g711.ts` A-law/μ-law decoding for E2EE frames in the Web SDK.

* **Stored transcripts (`stt.persist`).** With `stt.persist = true` every live transcript a node
  delivers (`Transcript` / `channel.transcript`) is written to the new `transcripts` table
  (migration `20240101000023`) under the event's own `id`, and each machine translation the
  fleet pushes to listeners hangs off it in `transcript_translations` (one row per target
  language, first node to translate wins) — E2EE channels are still never transcribed, so
  nothing of them is stored. Storage never gates delivery: a failed or slow (> 2 s) insert is
  logged and the caption still goes out. New REST: `GET /v1/channels/{id}/transcripts?user_id=&before=&after=&limit=`
  and `GET /v1/users/{id}/transcripts` (keyset pages, newest first, translations inlined;
  `transcripts:read`), `DELETE /v1/channels/{id}/transcripts` and `DELETE /v1/transcripts/{id}`
  (`transcripts:write`, audited as `transcripts_deleted`); moderators get `transcripts:read`,
  admins `transcripts:write` through `X-Aurix-App`. Rows are swept after `stt.retention_days`
  (30; 0 = keep), erased with the user (`UserErasureCounts.transcripts`) and included in the
  user data export (`UserExport.transcripts`). Server SDKs and the CLI gain the operations.

* **Exactly-once per-device delivery of directed chat messages.** A client that identifies its
  installation on the WebSocket handshake (`X-Aurix-Device: <id>`, sub-protocol `device.<id>` or
  `?device=`; `[A-Za-z0-9._~-]{1,128}`, `400` otherwise; kept across resume and cross-node
  takeover) gets its own delivery cursor in the new `chat_device_cursors` table (migration
  `20240101000024`, keyed by application, user and device). The device confirms delivery with
  `ChatAck { message_id }`; the server takes `sent_at` from the stored row (never from the
  client), accepts only stored directed messages addressed to that user (`NOT_FOUND` otherwise)
  and moves the cursor forward only. On connect a device with a cursor is replayed exactly the
  directed messages newer than it, from any node; `ChatInboxSynced` gains `per_device` (`true`
  for a cursor-driven replay, `false` for the read-marker replay that anonymous connections and
  first-time devices still get). Cursors idle for `chat.device_cursor_max_age_days` (90; `0` =
  keep) are swept, listed / forgotten over `GET /v1/users/{id}/chat-devices` and `DELETE
  /v1/users/{id}/chat-devices/{device_id}` (`chat:read` / `chat:write`, `ChatDeviceCursor`),
  exported with the user (`UserExport.chat_devices`) and erased with them
  (`UserErasureCounts.chat_device_cursors`). Every SDK takes the id (`deviceId` / `DeviceId` /
  `device_id`) and acknowledges automatically — the replay once by its newest message after
  `ChatInboxSynced`, live directed messages one by one — after the message reached your code.

### Fixed

* **Web SDK `getStats()` with per-participant tracks.** The WebRTC snapshot took whichever
  `inbound-rtp` entry `getStats()` listed last, so with dedicated downlink tracks
  (`participantStreams`) `packetsReceived`/`packetsLost`/`bytesReceived`/`concealedSamples`/
  `packetsDiscarded` described one arbitrary track — often an idle one. The counters now add up
  across all audio tracks; `jitterMs` is the worst track that carried packets and
  `jitterBufferDelayMs` the emitted-weighted mean.
* **A speaker's first frames arriving out of order muted them for the whole session.** The
  forwarded per-sender audio sequence gave a frame that overtook its predecessor on a jittery
  uplink the slot "before" the stream's first number, i.e. it wrapped to `u32::MAX`; native
  receivers moved their anti-replay window there and rejected every following frame as a
  replay (`replayed` climbing, no audio). Such a frame now takes the next fresh number.

## [1.4.0] - 2026-09-22

Licence change plus one media fix — no protocol, API or database changes. Nodes of 1.3 and 1.4
may share a fleet.

### Changed

* **Licensing.** The server side — `aurix-server` and the media, TURN, control, database, auth,
  moderation, recording and metrics crates, the operator dashboard, the `aurix` CLI, load tester,
  fuzzing / chaos / netem harnesses, release tooling, CI and migrations — is now licensed under
  **AGPL-3.0-only**. Everything a game links or ships stays **Apache-2.0**: `aurix-client` (native
  core and C ABI), `aurix-common`, `aurix-opus`, the Web / Unity / Unreal / Godot SDKs, the server
  SDKs and token-server examples, the OpenAPI contract, documentation and deployment examples.
  The map is `REUSE.toml` (checked by `reuse lint` in CI) and explained in `LICENSING.md`; every
  package carries its own `LICENSE`, the client core ships `NOTICE`, container images are labelled
  `AGPL-3.0-only`. The Apache-2.0-era releases `v1.2.0` and `v1.3.0` were withdrawn (release pages,
  tags and container images); 1.4.0 is the first release under the new layout.
* **Contributions** require a Developer Certificate of Origin sign-off (`git commit -s`); pull
  requests are checked by `tools/release/check_dco.py`. No CLA. See `CONTRIBUTING.md`.
* **Dashboard** shows a "Source" link to the repository the build came from (`AURIX_SOURCE_URL` at
  build time, default `https://github.com/aurix-voice/aurix`) — the convenient place for an AGPL
  §13 source offer when a modified dashboard is deployed.

### Fixed

* **`ChannelEnergy` could skip a short burst.** A participant who spoke for less than
  `media.energy_interval_ms` and went quiet before the reporter tick (which can run late on a loaded
  node) was never reported above silence, so listeners saw `SpeakingStateChanged` without a matching
  level. Levels measured since the last report are now reported once before decaying.

## [1.3.0] - 2026-09-19

Operator dashboard, richer stored chat, node drain, admin delegation and lossy-link protection
for listeners. Database migrations 18 and 19 are additive; nodes of 1.2 and 1.3 may share a fleet
during a rolling upgrade.

### Added

* **Operator dashboard** (`dashboard/`): a separate Vite + React + TypeScript SPA over the admin
  API — overview (CCU, minutes, MOS, fleet health, quality alerts), nodes with drain / undrain,
  applications / API keys / limits / webhooks (deliveries, test, resync, rotation), live channels
  and sessions with moderation actions and per-session statistics, moderation (reports, safety
  incidents with evidence, bans and blocks, users, stored chat with search), recordings
  (mixdown, transcripts, downloads), analytics (series, CSV, worst sessions), administrators /
  roles / OIDC / audit log, and the read-only effective configuration. RU/EN, light / dark /
  system theme; the UI gates on `AdminPermission` from the node. Shipped as its own Caddy image
  `ghcr.io/aurix-voice/aurix-dashboard` (same-origin proxy of `/v1`, `/admin`, `/health`,
  `/ready`, `/openapi.json`, SSE unbuffered, security headers, non-root, no capabilities), a
  `dashboard` Compose service, and Helm `dashboard.*` (Deployment, Service, PDB, standard
  `Ingress` or Traefik `IngressRoute`, NetworkPolicy egress to the node). CI job `dashboard`
  runs typecheck / lint / unit tests / build and a Playwright suite against a live node through
  the freshly built image; the release workflow publishes, signs and attests the image.
  Every paginated table (live channels, applications, webhook deliveries, moderation events /
  incidents / bans / users, stored chat, recordings, audit log) has a rows-per-page selector
  (10 / 25 / 50 / 100, default 25) remembered per table in the browser.
* Stored text chat grows edits, deletions, reactions and search (migration 18): `ChatEdit` /
  `ChatDelete` (author within `chat.edit_window_secs`, channel moderators may delete) fan out
  `ChatMessageUpdated` — a deletion is a tombstone that keeps the message id and position and
  disappears from search, offline replay and unread counts; `ChatReact` keeps exact per-message
  tallies (`message.reactions[]`, `chat.reactions_per_message` distinct, idempotent duplicates)
  and fans out `ChatReactionChanged`; `ChatSearch` runs PostgreSQL full-text search over one
  conversation with the history cursor (`chat.search`, `chat.searches_per_minute`). REST:
  `GET|PATCH|DELETE /v1/messages/{id}`, `PUT|DELETE /v1/messages/{id}/reactions/{reaction}`,
  `GET /v1/channels/{id}/messages/search`, `GET /v1/users/{id}/messages/search`; webhook / SSE
  events `chat.message_updated` and `chat.reaction`. Web, Unity (native + WebGL), native core /
  C ABI / C++, Unreal, Godot (native + Web) and the generated Node / Python / Go / C# server
  SDKs expose the new calls and events.
* Operator **node drain** (migration 19): `POST /v1/nodes/{id}/drain` / `undrain` (admin
  permission `nodes:drain`, optional reason, audited as `node_drained` / `node_undrained`).
  A draining node stays healthy but is skipped by node selection, region discovery and the
  failover list, and its `/ws` answers `503` to fresh sessions and cross-node takeovers;
  sessions already there stay and resume locally. The state is persisted in `media_nodes`
  (`MediaNode.drain {reason, since, by}`), survives heartbeats and restarts, and is applied by
  the node within one heartbeat. `aurix node drain|undrain`.
* `GET /admin/config` (`config:read`): the node's effective, merged configuration with every
  secret-bearing field (`*secret*`, `*password*`, `*_key`, `api_key`, `*_token`) and URL
  credential masked as `***`, plus node id, version, region and environment. Read-only — there
  is no mutation route by design. `aurix node config`.
* Administrators can act on one application without its API key: admin JWT +
  `X-Aurix-App: <app_id>` scopes any tenant route to that application, with the role mapped to
  tenant permissions (viewer → reads, moderator → moderation/chat/audit, admin → writes,
  superadmin → `*`). An API key in the request still takes precedence; unknown or deactivated
  applications are `404`. Audit and moderation actors record the administrator. This is the
  access path for the operator dashboard so keys never reach a browser.
* `NetworkQuality.receivers_loss_percent` — the worst downlink loss any local receiver of a
  session's audio reported over its last interval. The node pushes a `NetworkQuality` as soon as
  the loss the sender has to protect against crosses the 3 % / 10 % tiers, and the native, Unity,
  Unreal and Godot clients pick their FEC/DRED loss profile from the higher of the uplink loss
  and this value, so a listener on a lossy link gets redundancy from the talker. Old nodes and
  payloads without the field read back `0`.
* `tools/netem/shape.sh` and `crates/aurix-client/tests/netem_live.rs`: a repeatable lossy-WAN
  and network-migration E2E on Linux netem (loss, jitter, reordering per direction; QUIC
  migration under delay and loss) with quantitative MOS / recovery / profile assertions, run in
  CI.

### Fixed

* Live `ChatMessageReceived.sent_at` is now truncated to microseconds — the precision
  PostgreSQL stores — so a cursor built from a live message matches the stored row.
* `GET /v1/channels?active_only=true` returned `total` for *all* channels of the app, so
  clients paginated over pages that did not exist; `total` now counts active channels.
* `GET /v1/nodes` reports each node's `version` and `registered_at`; the node registers with its
  package version so fleet views can show version skew.
* `GET /v1/channels/{id}/participants` memberships now carry `display_name`, `media_node_id`,
  `is_priority` and the membership `id`, so participants hosted on another node are no longer
  anonymous to operators; `GET /v1/analytics/usage` totals now include the raw quality
  counters the OpenAPI schema already declared.

## [1.2.0] - 2026-09-19

First tagged release. The whole tree was versioned `1.2.0` while the features below were being
built, so this section lists everything that shipped under the number; the *Fixed* items are
defects found and repaired before the tag (CI on real runners, fuzzing, chaos runs).

### Added

* Per-participant WebRTC downlink tracks (`media.webrtc_participant_streams`) with browser-side
  HRTF / equal-power spatialization in the Web SDK and Unity WebGL; `SetParticipantStreams`
  pinning, `ParticipantStreams` layout events.
* Group end-to-end encryption for channels (`config.e2ee`): X25519 identity keys, generation-based
  sender keys, rotation on join/leave, replay protection; native core, browser (Insertable Streams),
  Unity and Unreal/Godot parity; `E2EE_REQUIRED` for incapable sessions.
* Priority speakers with server-side ducking (`config.ducking`, `priority` grant,
  `POST /v1/moderation/priority`, `ParticipantPriorityChanged`); game-audio ducking events.
* Local viseme / lip-sync analysis and a voice-effects library (filters, formant, pitch, ring mod,
  distortion, tremolo, reverb, presets) in every client SDK.
* Per-session MOS (ITU-T E-model) quality summaries, MOS alerts with debounce/hysteresis
  (`quality.alert` / `quality.recovered`), `GET /v1/analytics/sessions`, Prometheus quality
  histograms, alert rules and a Grafana dashboard.
* `aurix-opus`: bundled static libopus 1.6 with DRED and OSCE; adaptive loss profile (FEC / DRED /
  deep PLC tiers) in the native core; gap-aware server mixer.
* QUIC media transport for native clients (0-RTT session bind, connection migration on
  `network_changed()`, pinned node certificate), multiplexed on the media UDP port.
* Godot Web export over the Web SDK, Android/iOS staging for the GDExtension.
* Unity UPM package layout, WebGL browser CI against a live node.
* Unreal: Fab-ready plugin layout, `AurixVoiceSamples` Blueprint module, engine-free plugin checks,
  gated `BuildPlugin` CI.
* Server SDKs for Node, Python, Go and C# generated from `api/openapi.json`, token-server examples
  in all four languages, reworked `aurix` CLI (profiles, curated commands, `aurix api`, `diagnose`).
* Security: libFuzzer harnesses for every network-facing parser (`fuzz/`), deterministic corpus
  replay on stable, CI fuzz smoke job, threat model, `SECURITY.md`.
* Release engineering: `CHANGELOG.md`, `tools/release/check_versions.py`, tag-driven release
  workflow producing binaries, checksums, CycloneDX SBOMs, container images and (when enabled)
  Sigstore signatures.
* Chaos/HA harness: node kill with cross-node resume, Redis Sentinel failover, PostgreSQL restart,
  stale-node and isolation checks (`tools/chaos/`, CI job on Docker Compose).
* Human documentation: five-minute quickstart, migration guides from Vivox, Agora and Photon Voice,
  Russian translations of the key chapters.

### Changed

* Native clients default to `Auto` media transport ordering QUIC → UDP → tunnel.
* Forwarded RTP sequence numbers keep short uplink gaps visible to receivers (concealment on the
  receiving side), collapsing only pauses and long jumps.
* System `libopus-dev` is no longer required to build; `cmake` is.
* The release workflow builds each container-image architecture on a runner of that
  architecture and merges them into one manifest list instead of compiling under QEMU.

### Fixed

* `RtpHeader::parse` could panic on a truncated header extension; `StunMessage` re-encoding kept
  stale `MESSAGE-INTEGRITY` / `FINGERPRINT` attributes and failed its own verification. Both found
  by the new fuzz targets; regression seeds live in `fuzz/corpus/`.
* Concurrent session destroy and replacement could run the SFU teardown twice and underflow
  `aurix_active_sessions`.
* `aurix` profiles that point `api_key_file` at a not-yet-created file no longer fail every
  command before `aurix app create` has written it.
* Race in E2E firewall tests (shared state now behind an `RwLock`).
* An app's default API key was created with the never-enforced `100` requests/minute budget and
  throttled as soon as `rate_limiting.per_key` applied; it now starts at `6000` like keys from
  `POST /v1/api-keys`.
* `POST /v1/recordings/{id}/transcribe` checked the node's `[stt]` configuration before the
  recording's tenant, so a foreign tenant got `400` instead of `404`.
* The Docker image build did not copy `api/openapi.json`, which `aurix-api` embeds.
* The Unity Concentus sample let Concentus pick a host `libopus` when one was present, making
  its behaviour machine-dependent; it now always runs the managed port.
* `/ready` reported ready while the Redis Pub/Sub subscriber was still reconnecting after a
  Sentinel failover, so a balancer could send players to a node that missed other nodes'
  roster/chat/moderation events for a few seconds. Readiness now requires the subscriber to be
  attached, and a master switch wakes the subscriber immediately instead of waiting out its
  5-second backoff.
* The Godot Web export preset shipped the desktop demo scene, whose script needs the native
  GDExtension that the Web build does not include.
* The native core counted an E2EE frame as undecryptable when it overtook its sender key at a
  rotation (media over UDP/QUIC, key over the control plane); such frames now wait up to
  500 ms for the key and are decrypted when it arrives.
* CI runs the second node the native QUIC/tunnel E2E tests require, with `server.external_url`
  set on both nodes (failover advertisement must match the URL clients dial) and the same chat
  persistence, channel limit and rate-limiting settings on the peer.
* The media node publishes `SessionBound` before answering the bind, so observers never learn of
  a bind after the client already treats the session as bound.

### Baseline

What the repository already contained when the shared version number was introduced:

* AURX v2 authenticated encryption for native media, signed `SessionBind`, session resume with
  one-time resume tokens, one-time action tokens.
* Channel, positional (radius / directional / ambient) and echo channels, listener role,
  per-receiver stream caps, native server mix, TCP/WS media tunnel fallback, PCMU fallback.
* Cross-node session failover, Redis Sentinel, cascade relay trees, IPv6 dual-stack, fleet-wide
  rate limits.
* Text chat with history, offline delivery and read markers; moderation; content safety
  (STT → classifier, lexicon filter, evidence export); webhooks and SSE.
* Recording, mixdown, post-hoc STT, live audio taps; transcripts, TTS, translation.
* Admin OIDC SSO and roles; usage analytics; retention and user erasure.
* Client SDKs: native core with C ABI, Web, Unity (native + WebGL), Unreal, Godot; client DSP
  (high-pass, AEC, neural noise suppression, AGC); per-participant PCM for engine spatialization.
* OpenAPI contract, mdBook documentation, Helm chart, Terraform example, load-test tool.

Earlier development was not tagged; `git log` before `3fe205e` is the only record.

[Unreleased]: https://github.com/aurix-voice/aurix/compare/v1.13.3...HEAD
[1.13.3]: https://github.com/aurix-voice/aurix/compare/v1.13.2...v1.13.3
[1.13.2]: https://github.com/aurix-voice/aurix/compare/v1.13.1...v1.13.2
[1.13.1]: https://github.com/aurix-voice/aurix/compare/v1.13.0...v1.13.1
[1.13.0]: https://github.com/aurix-voice/aurix/compare/v1.12.0...v1.13.0
[1.12.0]: https://github.com/aurix-voice/aurix/compare/v1.11.0...v1.12.0
[1.11.0]: https://github.com/aurix-voice/aurix/compare/v1.10.0...v1.11.0
[1.10.0]: https://github.com/aurix-voice/aurix/compare/v1.9.0...v1.10.0
[1.9.0]: https://github.com/aurix-voice/aurix/compare/v1.8.2...v1.9.0
[1.7.0]: https://github.com/aurix-voice/aurix/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/aurix-voice/aurix/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/aurix-voice/aurix/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/aurix-voice/aurix/compare/872f918...v1.4.0
[1.3.0]: https://github.com/aurix-voice/aurix/compare/31eb7a5...872f918
[1.2.0]: https://github.com/aurix-voice/aurix/tree/31eb7a5
