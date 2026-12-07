# T3 delegate host transport

Symphony can register and track a delegate started by a T3 parent, but no supported host
surface examined gives a board recipe the same launch, recovery and cancellation authority.
Keep the [native handoff](../TASKS.md#delegates-owned-by-t3-code) in use. Do not build a
host adapter until T3 publishes the missing contract.

## Evidence and capability matrix

The installed CLI reports `t3 v0.1.13`. Read-only help for `t3`, `t3 thread`, `t3 thread
start`, `t3 thread show`, `t3 workflow` and `t3 workflow cancel` exposes independent
thread launch and inspection, including worktree and model selection, and workflow-run
cancellation. The installed desktop bundle reports 0.1.14. The [v0.1.14 release source][release]
also separates [host thread scripts][outside] from tools acting as the running T3 caller.
The tagged [thread CLI implementation][cli] submits a thread launch, not a delegate request.
The public [CLI proposal][proposal] is a request for capability, not its delivery.

**Observed** means read-only help or a capability response was seen. **Documented** means a
published tool contract or the tagged source describes the behavior. **Unavailable** means
no supported surface examined provides the required guarantee in that column.

| Requirement | Native parent surface | Host CLI or outside MCP |
| --- | --- | --- |
| Parent-owned delegate and authorized parent identity | **Observed** capability discovery reports app-owned subagents and a bound parent with Codex `gpt-6.2-sol` available. **Documented** launch derives caller scope and requires an eligible parent run owned by that provider session. | **Unavailable**. A thread ID supplied to outside MCP identifies a thread to operate on, not a parent to act as. |
| Durable launch key | **Documented** `clientRequestId` and a scoped command receipt in the local launch path. The active parent check precedes receipt handling. | **Unavailable** for delegates. |
| Recovery by parent and key, including after restart | **Documented** launch can use an accepted command receipt in caller scope. **Unavailable** as a documented independent lookup by parent and key after the parent run ends. Native status takes the already-known task ID. | **Unavailable**. Thread list or search by title cannot resolve a lost acceptance. |
| Actual child task and thread IDs, isolated checkout, branch and model | **Documented** launch returns task and child thread identity and can request a separate worktree. Task status exposes model and executed model when known. Thread metadata is supplementary evidence for the actual checkout and branch once prepared. | **Unavailable** as one recoverable delegate binding. Configuring a top-level thread's Git base and model does not provide native delegate identity. |
| Definitive rejection versus unknown outcome | **Documented** typed refusals include an ineligible parent. **Unavailable** as a durable host outcome lookup that proves no child was accepted after a lost reply. | **Unavailable** for delegates. |
| Observation through terminal completion | **Documented** native completion delivery and task status distinguish work waiting on children from a result available. A status read can mark the result delivered. | **Unavailable** for durable delegate observation. Outside MCP documents a bounded, in-memory milestone buffer, not a delegate result ledger or replay guarantee. |
| Cancellation by native task ID and confirmed outcome | **Observed** capability discovery reports cancellation. **Documented** `task_cancel` can return `cancel_requested` or a terminal status. A request acknowledgement is not a cancellation result. | **Unavailable**. CLI workflow cancellation uses a workflow run ID. Stopping a thread is not delegate cancellation. |

Native evidence comes from the live read-only `orchestrator_capabilities` response, the
[tagged tool access bindings][handlers], [tool types][contracts] and [service implementation][service].
No launch, cancellation, live lifecycle probe, settings change or private state inspection
was used. The source is evidence of the boundary, not an API recommendation.

## Minimum contract to resume implementation

T3 maintainers own the missing host interface. The smallest usable surface is a supported
noninteractive launch and reconciliation interface on T3's existing delegate authority. It
can be a CLI or documented API. The operations below describe required semantics, not proposed
command names or RPCs.

1. **Submit under an authorized parent.** Persist the launch intent before sending it. Scope a
   stable request key to the T3 environment and authorized parent. Bind it to one immutable
   launch payload: project, requested provider and model, isolation, and the board role's
   skill-only prompt. Concurrent or restarted same-key retries resolve the same request.
   Reuse with a changed payload must not launch anything.
2. **Reconcile by parent and key.** Return accepted, definitively rejected, or unknown. Accepted
   binds the same native task and child thread IDs across restarts, including when provisioning
   is still pending or the parent run is no longer active. Once prepared, expose the actual
   worktree, branch, initial commit and effective provider/model, not guessed names or
   requested settings. A no-record answer is definitive only if T3 guarantees no earlier
   acceptance can still appear. A timeout, disconnect or ambiguous failure remains unknown.
   Reconcile or safely retry with the same key. Never allocate a second key to resolve it.
3. **Recover lifecycle by native task ID.** Provide a durable authoritative read of the
   delegate state, or replay with a recoverable cursor and read fallback. A live event can
   wake the board but cannot be the only evidence. Native waiting, active descendants and
   pending work are nonterminal even after an individual turn ends. Reconciling must not
   consume the parent's result. Only a confirmed terminal state releases the board binding.
4. **Cancel and confirm.** Authorize cancellation under the same parent, by native task ID,
   and make retries safe across lost replies. Pending, refused and unknown cancellation are
   distinct from terminal cancelled. Observe the resulting native terminal state. If work
   completed before cancellation won, record the actual completion instead. If launch is
   still unknown, recover the native task ID first rather than launching again or stopping
   a similarly named thread.

Keep launch intent separate from the existing registration. Only register after T3 confirms
the actual isolated checkout and identity, through the ordinary role checks. A retry after
a registration response is lost must keep the original starting tip. Confirm that the
initial commit is still provable if the child has already advanced the branch before board
registration. A confirmed terminal failure before checkout preparation belongs to the
launch intent, not to a fabricated binding. Continue to use the board inbox, role claims,
stamps, verdicts and canonical delivery ref exactly as before. Neither native completion
nor a lost heartbeat changes the board stage.

**Implementation is blocked on T3.** Resume when T3 maintainers name a released version and
document the authorized host surface above, and a bounded nonproduction fixture verifies
same-key retries and payload conflict, commit-before-lost-response recovery across restart,
definitive refusal, actual isolated identity, terminal replay after a missed event, and
cancel acknowledgement versus terminal cancellation (including the completion race).
The Symphony orchestrator owns tracking that prerequisite. Native delegation with explicit
board registration and observations remains available meanwhile. No UI decision follows
from this finding.

[release]: https://github.com/pingdotgg/t3code/releases/tag/v0.1.14
[outside]: https://github.com/pingdotgg/t3code/blob/v0.1.14/docs/user/outside-agents.md#available-tools-and-limits
[cli]: https://github.com/pingdotgg/t3code/blob/v0.1.14/apps/server/src/cli/thread.ts#L1053-L1084
[proposal]: https://github.com/pingdotgg/t3code/discussions/36281
[handlers]: https://github.com/pingdotgg/t3code/blob/v0.1.14/apps/server/src/mcp/toolkits/orchestrator/handlers.ts#L24-L44
[contracts]: https://github.com/pingdotgg/t3code/blob/v0.1.14/packages/contracts/src/orchestratorMcp.ts#L194-L280
[service]: https://github.com/pingdotgg/t3code/blob/v0.1.14/apps/server/src/mcp/OrchestratorMcpService.ts#L3057-L3495
