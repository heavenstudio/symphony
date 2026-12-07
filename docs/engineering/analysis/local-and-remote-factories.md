# Local and connected factories

The product must run both a factory and its client on **iOS, Android, macOS, Linux and Windows**.
A phone must do simple work on its own files and also control a factory on another device.
A remote-only client or a SQLite read cache does not meet that requirement.

**Architecture recommendation, not a native UI baseline:** share an in-process Rust application
library, an authoritative local SQLite store and bundled/native tools across all five OSes.
Keep the React/TypeScript web UI and reusable desktop workspace; evaluate **Tauri 2** first for
desktop packaging. Use the existing T3 Expo/React Native mobile UI as the first implementation
baseline, adding a local Rust adapter. Compare it and the WebView candidate over that identical
engine with SwiftUI on iPhone and Kotlin/Compose on Android before choosing the phone UI toolkit.
Native file, credential and lifecycle adapters are needed
either way. Sharing a product engine does not require one UI toolkit, and every platform must
still host and connect to factories independently. This preserves behavior through adapters;
it does not embed the whole Symphony server, board CLI, PostgreSQL installation or desktop agent
runtime in a phone. [Tauri's platform/bridge documentation](https://v2.tauri.app/start/) establishes
a construction route, not five-OS UI suitability or readiness for this product.

## Native workspace and remote execution

The [native workspace design task](/task/design/native-workspace-ux) covers all Symphony
features plus T3 Code threads across Electron desktop, iPhone and iPad. It starts from a
fresh visual concept and progresses to polished static views at those three sizes, with
independent visual critique against the supplied T3 Code and FreeHand references. It has no
implementation prerequisite. The rejected workspace, studio, Session Desk and Work Journal
studies are [historical evidence only](/task/design/native-workspace-ux#message-32167).

Production native UI waits for owner approval of the exact workspace design and its evidence.
The Electron and iPhone prototypes establish technical feasibility, not a product UI baseline.
The iPad implementation also needs the landed iPhone app it extends. The shared workspace
and thread-parity implementation tasks supply contracts for the platform clients. The separate
[browser task conversation landing](../../product/analysis/merge-agent-sessions.md#task-codex-thread-landing)
needs a revised UI. Its landing verdict does not decide the native design.

The [remote execution design task](/task/app/remote-factory-execution) can progress independently.
Both private HTTPS and managed outbound access use the same host authority. The host contract
must land before native remote integration, which also needs approved native UX. The
[managed service ownership decision](/@t3~remote-factory-execution/docs/engineering/analysis/remote-factory-execution.md#remote-factory-managed-operator)
is pending at the design tip `3bbe6da020f2cd276e08765eb522d3b6cddc33cf`. It gates managed
production provisioning only, not private backend work or the design of either route. Existing
[native sign-in](../../operations/NATIVE_SIGN_IN.md) does not establish device approval,
revocation or the durable host job protocol.

## One factory authority, two client adapters

The same user actions select **This iPhone / This Android / This Mac / This Linux PC / This
Windows PC** or a named paired factory. Show the source factory on tasks, threads, approvals and
results, including cached views. Identifiers, drafts and pending actions are scoped to that
factory. Switching factories never transfers a grant or silently moves a job.

| Boundary | Recommended responsibility |
|---|---|
| Local adapter | Call the Rust application library through the native bridge; receive its events. The local app needs no HTTP listener to use its own factory. |
| Local factory | Own SQLite transactions for tasks, named agents, turns, approvals, revisions and durable tool receipts; read/write only authorized local files. Validate actions here, including locally originated ones. |
| Opt-in peer listener | Expose that same factory through an actual authenticated HTTP API and event stream, independently of the native bridge. Pair/revoke devices, scope credentials and grants to this factory, validate revisions and deduplicate requests. Network binding, TLS, origin checks and reachability need implementation and device evidence. |
| Remote adapter | Connect to a selected factory's API; retain drafts/read caches separately. Its host authorizes each action and owns execution and durable state. A company host can retain PostgreSQL and its existing grants/revision checks. |

The hosted gateway's native browser sign-in, factory credential lifecycle and optional
Auth0/OIDC configuration are [NATIVE_SIGN_IN](../../operations/NATIVE_SIGN_IN.md). That
contract assigns no membership and does not replace local device identity or peer pairing.

SQLite is the personal factory's **authority**, not a replica of every connected host. Remote
company records remain authoritative there. These modes require neither distributed database
sync nor automatic conflict merging. Explicitly sending files or delegating a job to another
factory is a separate operation with a destination and receipt. A later synchronization feature
would need its own semantics. The [store analysis](../../operations/analysis/merge-store.md)
retains the existing PostgreSQL migration choices and trial limits.

Bundle trusted UI assets locally. Give its native bridge only the commands it needs; keep remote
documents, previews and factory content outside that privilege boundary. Tauri's
[capabilities](https://v2.tauri.app/security/capabilities/) restrict bridge access; they do not
implement peer authentication or factory authorization. A web browser uses the remote adapter;
it does not acquire native local tools by loading the page.

## Frontend choice to prove

The deployed examples support several approaches; they do not establish a universal winner or
market share. Keep framework suitability separate from the required local/remote factory model.

| Evidence | What it means for this recommendation |
|---|---|
| T3 ships Electron desktop and Expo/React Native mobile. Its founder cites cross-platform performance ([statement](https://x.com/theo/status/2030780730582933635)); no comparative timings are supplied there. | Existing Node server startup and native bridge behavior carry real integration work; the founder's judgment is not a benchmark of Symphony. |
| Orkas's studied source uses Electron/Node for its window and agents ([manifest](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/package.json)). No maintainer rationale against Tauri is established by the checked sources. | Preserving its process/native-module integrations is an engineering reason to keep that stack, not an attributed rejection of Tauri. |
| Paperclip's proposed [Tauri shell PR](https://github.com/paperclipai/paperclip/pull/15122#issuecomment-6829347533) launches its existing server. Closure cites inactivity/codebase drift. | It is an unmerged packaging proposal; that closure does not decide the technical merits of Tauri. |
| [OpenCode's engineer](https://dev.to/brendonovich/moving-opencode-desktop-to-electron-4hip) reports a Tauri-to-Electron move over their WebKit rendering/styling and separate CLI startup. [Fluxzy's maintainer](https://www.fluxzy.io/resources/blogs/electron-to-tauri-migration-fluxzy-desktop) reports shipping Electron-to-Tauri with its Angular UI/.NET engine, reducing its Windows installer from about 190 MB to 55 MB. | Rendering and process architecture matter. Opposite migrations and one installer result cannot predict this editor's latency, memory or phone behavior. |
| [Shopify](https://shopify.engineering/shopify-app-rebuild) reports a deployed 2026 React Native-to-Swift/Kotlin rebuild. [Discord's production notes](https://discord.com/blog/discord-patch-notes-september-8-2026) report continued mobile React Native upgrades. | Native migration is real; so is continuing production use of React Native. Neither establishes the right phone UI for this workload. |
| [1Password's engineering account](https://1password.com/blog/1password-8-the-story-so-far) separates a Rust core across five OSes from native phone UIs and Electron desktop, sharing view models and component design across multiple renderer implementations. | Share application behavior and design without assuming every view is shared code. Its Mac SwiftUI work also encountered component/feature duplication. |

Use the same Rust/SQLite core, fixed long thread and large diff on the oldest supported iPhone
and a midrange Android phone. Compare the existing T3 mobile UI through a new local-engine
adapter, the packaged WebView candidate, and SwiftUI on iPhone / Kotlin/Compose on Android.
Include editable cold launch, typing/selection during streaming, scroll/frame times,
peak memory, Files/SAF import/save, lock/resume, keyboards and screen-reader navigation. On
desktop compare the React workload in WebKit/WebKitGTK and Chromium, including Linux; Tauri's
[WebView versions](https://v2.tauri.app/reference/webview-versions/) follow different platform
update paths. Keep existing budgets and measure native adapter cost. Adopt shared views where
that slice passes; retain the same engine/protocol if phones need native screens. This comparison
is proposed, not a new owner card or an assertion that any integrated UI has passed.

### T3 mobile reuse

**Reuse experiment, not an app implementation baseline:** connect one existing T3 mobile/RN
thread to the local Rust factory and run it beside the native reference with the same data and
commands. A SwiftUI application can carry its interactions and some native implementation,
but cannot import its React Native screens as SwiftUI views. Keep the desktop React choice
separate. In either phone UI, the local adapter and remote connection select the same factory
actions and enforce the authority boundaries above.
Shared view models should describe ordered messages, tool activity and whether an approval
remains actionable; navigation, editing and accessibility focus stay with each renderer. A
matching T3 command shape does not itself implement factory grants, revisions or retry rules.

| Existing T3 layer at the study's `ec128fa4` pin | What carries into a SwiftUI reference |
|---|---|
| [Swift/UIKit diff layout](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/modules/t3-review-diff/ios/ReviewDiffCodeLayout.swift) | The drawing/layout code can run outside Expo/RN; the isolated simulator test below establishes that narrow reuse. A full diff needs row building, scrolling, events, actions and accessibility adapters. |
| [UIKit composer](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/modules/t3-composer-editor/ios/T3ComposerEditorView.swift) and its [Expo module](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/modules/t3-composer-editor/ios/T3ComposerEditorModule.swift) | Reuse the native editing pieces through a UIKit/SwiftUI host, replacing controlled-property/event, clipboard and lifecycle bindings. The partial Catalyst test below is not a complete composer port. |
| React Native [thread/composer screen](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/src/features/threads/ThreadDetailScreen.tsx), navigation, approval cards | New SwiftUI views around the retained behavior/state contract. Keeping RN instead preserves those renderers, with a new Rust local adapter still due. Neither route automatically adds standalone execution. |
| TypeScript `client-runtime`, connection and domain logic | Retain it through a JavaScript runtime with an explicit bridge, or implement the necessary native adapter. It does not turn into Swift with the UI. Keep Rust responsible for local authority and durable effects. |

**Upstream trial, separately pinned:** T3's
[Nitro UI README at `758c14b3`, lines 3–15](https://github.com/pingdotgg/t3code/blob/758c14b397b917d90c09ef0c86db0e12852f5c3f/apps/mobile-nitro/README.md#L3-L15)
describes a different native host using Hermes, retaining TypeScript and unchanged
`@t3tools/client-runtime` without React Native. Its
[diff section, lines 59–64](https://github.com/pingdotgg/t3code/blob/758c14b397b917d90c09ef0c86db0e12852f5c3f/apps/mobile-nitro/README.md#L59-L64)
documents copying iOS diff drawing unchanged behind a HybridView, with row/event adapters;
Android's diff is a stub. This is evidence of an upstream reuse approach, not a SwiftUI port,
production migration, measured advantage or a trial run by this study. It preserves a JS runtime
rather than requiring all TypeScript logic to be rewritten in Swift.

## Files, models and tools

Simple local jobs include reading/editing user-authorized files, writing Markdown summaries,
keeping durable tasks and named agents, and asking for and recording approvals. Bundle the
file/Markdown/task tools into the app rather than requiring a shell, Node, Python or a desktop
coding CLI on a phone. Keep pending tool operations and their results durable so a resumed agent
can reconcile an interrupted effect instead of repeating it blindly.

Use app-owned folders by default. On Apple platforms, Files-picker grants give access to selected
external folders through security-scoped URLs/bookmarks; native code must manage access and file
coordination, and handle revoked or stale grants. A picked cloud-provider folder is usable offline
only when its required files are actually available locally.
[Apple's directory-access guide](https://developer.apple.com/documentation/uikit/providing-access-to-directories)
describes that boundary. On Android, use the
[Storage Access Framework](https://developer.android.com/training/data-storage/shared/documents-files)
and persist offered URI grants; provider URIs need a native adapter, not conversion into arbitrary
filesystem paths. Handle provider absence, moved files and revoked grants on relaunch.

| Execution choice | What it supplies and what must be provisioned |
|---|---|
| Device model | Optional local inference for short language work, using an available system model or a separately provisioned compatible model/runtime. Check hardware/OS eligibility, downloaded assets and model availability before advertising offline generation. |
| Direct cloud model | Optional calls from this device to a configured provider using credentials held in native secure storage. The local factory still owns tasks/tools; inference needs a network and the user's provider access. It requires no desktop relay. |
| Durable local tools | Deterministic file and task operations work offline with bundled code and local inputs even without a model. An unavailable model leaves generation pending with a clear reason. |
| Mac/other worker | Long builds, desktop coding CLIs and sustained jobs can run on an explicitly selected capable factory/worker. Its durable job survives the phone connection; this is an execution choice, not a prerequisite for local phone work. |

Apple's [Foundation Models guide](https://developer.apple.com/documentation/foundationmodels/generating-content-and-performing-tasks-with-foundation-models)
requires checking availability and describes summarization while cautioning against code-generation
use. No local-model choice establishes desktop coding quality. Offline acceptance requires
preinstalled UI/tools, local files and, for generated summaries, a ready device model; a fresh
install may need provisioning online. No provider subscription is selected by this recommendation.

## Hosting and lifetime by platform

Running a local engine, accepting inbound peers, controlling a remote host, and staying awake
are four distinct capabilities. A native package or a successful bind establishes none of the
others. A listener also needs an admitted network path; a phone on a private network is not
automatically reachable from the internet.
Apple's [local-network privacy note](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy)
distinguishes incoming TCP listening from native outgoing connections and Bonjour discovery.
Test applicable permission denial/recovery on real devices; the simulator does not implement
that privacy boundary.

| Platform | Proposed execution and hosting contract |
|---|---|
| macOS, Linux, Windows | Run the core inside the app for personal work. A separately managed service can own the same factory when work must outlive the UI; use one writer/owner, not simultaneous app and service authorities. Sleep, shutdown and service recovery still need handling. |
| iOS | Run simple local jobs and the opt-in peer listener while the app is active. Checkpoint before suspension and reconcile on relaunch. Do not promise an always-on server or inbound availability while asleep. Background APIs cover eligible bounded work, not a general desktop daemon. |
| Android | Run local jobs and foreground peer hosting. Continued user-visible work needs an applicable foreground-service type, permissions and notification, with start/time restrictions and user/system stops handled. No service type or blanket background-server entitlement is established for this factory. |

Apple documents [suspension](https://developer.apple.com/documentation/uikit/about-the-background-execution-sequence)
and [bounded/system-scheduled background work](https://developer.apple.com/documentation/backgroundtasks/choosing-background-strategies-for-your-app).
Android documents [foreground-service types](https://developer.android.com/develop/background-work/services/fgs/service-types)
and [launch restrictions and notifications](https://developer.android.com/develop/background-work/services/fgs/launch).
Neither mobile platform promises desktop uptime. A remote job survives a phone disconnect only
because its execution host persists and runs it independently.

## What the existing products establish

The [client inventory](merge-client.md#the-desktop-app-and-phones) and
[desktop trials](../../product/analysis/merge-desktop.md) retain their original pins and methods.
T3's Expo/React Native phone app is a paired **remote client**, not a local factory; sharing its
connection runtime does not reuse React DOM screens or desktop execution. Orkas's studied
Electron main process owns desktop agents and scoped memory; its public-release
[service description](https://orkas.ai/views/legal/terms.html) says the iOS remote-control relay
is disabled. Paperclip supplies responsive web/PWA and scoped company approvals; its
[service worker](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/public/sw.js)
bypasses API/non-GET work, so cached assets do not establish offline task execution. Symphony's
current Mac shell uses system WebKit to show server pages (`apps/symphony-desktop/src/bin/symphony-desktop/app.rs`);
it is not this proposed local engine or a Tauri app. Carry the useful behaviors without claiming
that any complete runtime is mobile-embeddable.

## Evidence and acceptance

**Actual proof, separate experiments:** receipts and hashed sources are retained under
`artifacts/docs/apple-app-architecture/` in the main checkout.

| Receipt / target | Observed result and boundary |
|---|---|
| `probe-20261205-bUYG8F/receipt.json` · iPhone 17 Simulator, iOS 26.1 | UIKit called Rust through C ABI; SQLite data survived a new process; native URLSession reached one foreground loopback route. A separate arm64 iOS executable linked, without release signing or physical-device execution. |
| `offline-factory-xLfMg2/receipt.json` · iPhone 17 Simulator, iOS 26.1 | SwiftUI buttons drove in-process Rust/system SQLite: create a task/thread, propose a deterministic ASCII edit, approve its displayed revision, suppress a duplicate, reject a stale proposal, export real Markdown, terminate/reopen and reread history/file. This used app-owned Documents, no model or application network dependency; the simulator network was not disabled. It did not test Files grants or a connected factory. |
| `connected-simulator-xLfMg2/receipt.json` · separate macOS process to foreground iOS Simulator | One HTTP health request reached the app's Rust listener over same-machine loopback. This separate bundle did not integrate the task prototype, authentication, TLS, physical LAN peers, simultaneous clients or background availability. |
| `on-device-model/README.md`, `macos.json`, `ios-simulator.json` · Apple Silicon Mac/macOS 26.6.2 and iPhone 16 Pro Simulator/iOS 26.5 | Separate Foundation Models probes called a local read-only tool for a synthetic task title and returned it. Each called the tool twice; model-driven writes still need duplicate protection. This was not the deterministic factory test or an airplane-mode physical phone. |
| `t3-native-diff/README.md`, `probe.swift` · iPhone 17 Simulator/iOS 26.1 | The pinned `ec128fa4` layout file was verified byte-identical to upstream, compiled without Expo/RN and passed ASCII wrapping, Unicode/tab TextKit layout and decorated rendering checks. This exercised one layout/drawing unit, not a complete review screen or physical phone. |
| `native-thread-reuse/composer-catalyst/README.md`, `sources.json`, `run.log`, `paste-diagnostic.log` · Mac Catalyst | Pinned upstream composer tests with Expo/clipboard stubs passed editing and image-drop eligibility groups. The full suite exited 1 at pasted-image equality: the diagnostic observed a readable 16×16 HEIC instead of the expected PNG bytes. Pixel equality was not measured; later async paste checks did not complete. This is a partial result, not a green composer suite or iPhone UI proof. |
| `native-thread-reuse/swiftui-approval/receipt.json`, `oracle-result.json` · iPhone 17 Simulator/iOS 26.1, T3 contracts at `758c14b3` | Two XCUITests passed for newly written SwiftUI message/approval views: show user/assistant text and a streaming flag, disable nonresumable/read-only actions, capture Allow once as `runtime-request.respond`. Original pinned T3 decoders accepted four synthetic input records and the captured command, and rejected invalid role/state/decision controls. No TSX renderer was imported; the command was not dispatched. No Rust/SQLite, live stream, network, provider or integrated authorization ran in this fixture. |

The factory harness and the new SwiftUI UI fixture prove their separate listed operations, not
an integrated phone client or the candidate React/Tauri UI. None
ported the Symphony board, tested mobile background hosting or measured Android, Linux or Windows
execution. A simulator running on a Mac is not a physical iPhone or a second physical network
device, and these separate successes do not constitute one integrated factory acceptance run.

**Proposed acceptance flow:** provision local tools/model and two local Markdown files. In airplane
mode choose This iPhone, create a durable task and named agent, produce a summary with the ready
device model, inspect/approve its file write and save the result locally. Terminate/reopen the app:
task, agent, approval and tool receipt remain, and an interrupted write is reconciled without a
duplicate effect. Repeat on Android and the three desktop systems. Online, explicitly enable
one factory's peer listener and pair another device to it; start a remote job, disconnect the
phone, then reconnect and read the host's continuing result with its source factory and revision.
Reject a stale or revoked approval there. Test a phone as the foreground host too, then suspend
it and show unavailability/recovery rather than claiming uninterrupted service.

This slice owes real-device Files/SAF, network and suspend/relaunch evidence; the candidate UI
comparison, touch, accessibility and existing browser byte/interaction budgets; model identity, provisioning,
quality, memory and thermal evidence; and desktop service tests on all three OSes. Simulator
link/persistence proof, source inventories and a model answer cannot sign off those capabilities
or desktop coding quality. The architecture is a recommendation; no architecture option, store
submission, new subscription or production implementation is approved here.
