#!/usr/bin/env bash
# Seed twelve days of hourly reports, agent counts and board health for the Reports pictures.
# The fixture also records a settings change on the default branch for the charts to mark.
# NOW is the fixed UTC timestamp used for the capture.
set -euo pipefail

: "${NOW:?the moment of the pictures, in seconds}"

state=".git/symphony"
mkdir -p "$state/reports" "$state/agents" "$state/health"

# The settings change the charts mark, fourteen hours before NOW.
cat >>symphony.toml <<'TOML'

[limits]
machine_agents = 4
TOML
git add symphony.toml
GIT_AUTHOR_DATE="@$((NOW - 14 * 3600)) +0000" GIT_COMMITTER_DATE="@$((NOW - 14 * 3600)) +0000" \
    git -c user.name=Orchard -c user.email=orchard@example.invalid \
    commit --quiet --message "Four agents at once on this machine"

# The roll-up, the agents' hours and the board's health: an hour's figures follow from its place in
# the day and its number since 1970, so every run of this writes the same files.
jq -n -r --argjson now "$NOW" '
  def day_name: strftime("%Y-%m-%d");
  # How busy an hour of the day is, 0 to 3: the owner answers by day, the agents work on at night.
  def busy: [1,1,0,0,0,1,1,2,3,3,2,3,2,2,3,3,2,2,1,1,2,1,1,1][(. / 3600 | floor) % 24];
  def number: . / 3600 | floor;
  def tokens($role; $model; $calls):
    {role: $role, round: 0, model: $model, speed: "standard", input: ($calls * 310),
     cache_write_5m: ($calls * 2400), cache_write_1h: 0, cache_read: ($calls * 61000),
     output: ($calls * 720), calls: $calls};
  ["site/recipe-photos", "site/ingredient-list", "ops/nightly-backup", "site/step-timers",
   "docs/kitchen-glossary", "site/serving-sizes", "site/allergen-marks", "ops/image-resize",
   "site/shopping-list", "site/recipe-notes", "site/oven-units", "docs/photo-guide",
   "site/tag-pages", "ops/log-rotation", "site/reading-mode", "site/recipe-ratings",
   "site/season-banner", "docs/voice-and-tone", "site/print-margins", "ops/cache-headers",
   "site/related-recipes", "site/quick-filters", "site/cook-mode", "docs/contributor-notes",
   "site/pantry-list", "ops/uptime-check", "site/video-steps", "site/menu-cards",
   "site/leftover-ideas", "docs/recipe-template", "site/import-recipes", "ops/font-subset",
   "site/metric-toggle", "site/cuisine-index", "site/chef-notes", "ops/sitemap"] as $names
  | ($now - $now % 3600) as $this_hour
  | ($this_hour - 4 * 3600) as $favourites
  | ($now - $now % 86400) as $today
  | [range($today - 11 * 86400; $this_hour + 1; 3600)] as $hours
  | ($hours | map(select(
        . == $favourites
        or (. < $this_hour and . != $favourites - 3600 and . != $favourites + 3600
            and ((busy >= 2 and number % 7 == 3) or number % 19 == 5))))) as $done
  | def landed_slug: . as $hour
      | if $hour == $favourites then "site/favourites"
        else $names[($done | index($hour)) % ($names | length)] end;
    def hour: . as $start | number as $n | busy as $busy
      | ($done | index($start) != null) as $closed
      | (if $closed then 1 else 0 end) as $landed
      | (if $n % 23 == 7 then 1 else 0 end) as $bounced
      | {ready: (2 + $n % 5 % 3), in_progress: (1 + $n % 7 % 2 + (if $busy > 1 then 1 else 0 end)),
         review: ((if $n * 3 % 4 < 2 then 1 else 0 end) + (if $busy > 2 then 1 else 0 end)),
         blocked: 3} as $held
      | ($landed * 2 + (if $n % 6 == 0 then 1 else 0 end)) as $commits
      | {start: $start,
         top: {held: $held, entered: {}, done: $landed, task_hours: ($held | map_values(. * 1.0)),
               unclaimed_hours: 0.5, bounces: $bounced},
         subtasks: {held: {in_progress: 1}, done: 0, task_hours: {in_progress: 1.0}},
         landed: $landed, reds_filed: 0, reds_closed: 0,
         waits: {
           approved_to_landed:
             (if $closed then [{slug: ($start | landed_slug), seconds: (240 + $n % 5 * 60)}] else [] end),
           review_to_reviewer:
             (if $n % 5 == 1 then [{slug: "site/print-view", seconds: (600 + $n % 7 * 300)}] else [] end),
           changes_to_resumed:
             (if $bounced == 1 then [{slug: "site/print-view", seconds: 900}] else [] end),
           changes_to_review:
             (if $n % 23 == 9 then [{slug: "site/print-view", seconds: 5400}] else [] end)},
         decisions: {open: (3 + (if $n % 11 < 4 then 1 else 0 end)),
                     answered: (if $busy >= 3 and $n % 4 == 0 then 1 else 0 end),
                     auto_approved: (if $n % 13 == 2 then 1 else 0 end), withdrawn: 0},
         git: {commits: $commits, merges: $landed, added: ($commits * (40 + $n % 50)),
               removed: ($commits * (12 + $n % 17)), reverts: 0},
         tokens: [tokens("executor"; "claude-opus-5-5"; 14 + $busy * 22 + $n % 9),
                  tokens("reviewer"; "claude-sonnet-5-5"; 4 + $busy * 6 + $n % 5),
                  tokens("orchestrator"; "claude-fable-5-2"; 6 + $n % 4)]};
    def report: . as $day
      | ($hours | map(select(. >= $day and . < $day + 86400))) as $own
      | ($own | map(select(. as $hour | $done | index($hour) != null))) as $closed
      | (if $day < $today then $day + 86412 else $this_hour + 12 end) as $read
      | {file: "reports/\($day | day_name).json",
         line: {schema: 1, project: "orchard", day: ($day | day_name), start: $day, read: $read,
                until: $read, closed: ($day < $today), hours: ($own | map(hour)),
                top: {lead: (if ($closed | length) == 0 then null
                             else {n: ($closed | length),
                                   median: (93600 + ($day / 86400 | floor) % 5 * 7200),
                                   p90: (187200 + ($day / 86400 | floor) % 3 * 21600)} end),
                      longest: []},
                subtasks: {lead: null, longest: []},
                rounds: [{number: 1, changes: (($day / 86400 | floor) % 2), approved: ($closed | length)},
                         {number: 2, changes: 0, approved: (($day / 86400 | floor) % 2)}],
                reds: [], decisions: null, git: null, usage: null,
                landed: ($closed | map(. as $hour | ($hour | number) as $n
                  | {slug: ($hour | landed_slug), at: ($hour + 1500),
                     spent: [tokens("executor"; "claude-opus-5-5"; 180 + $n % 140),
                             (tokens("executor"; "claude-opus-5-5"; $n % 3 * 45) | .round = 1 + $n % 3),
                             tokens("reviewer"; "claude-sonnet-5-5"; 40 + $n % 30)]}
                  # Each kind in turn and one in seven with none; one landing in eleven before
                  # lines were kept, and its lines otherwise: more the dearer.
                  + ((["feature", "fix", "feature", "docs", "tests", "red", null])[$done | index($hour) % 7]
                     | if . == null then {} else {kind: .} end)
                  + (if $n % 11 == 4 then {}
                     else {lines: {added: (60 + $n % 140 * 4 + $n % 3 * 90), removed: (10 + $n % 37 * 3)}} end)))}};
    # An hour the server watched whole: its line is written as the hour ends, so the hour NOW is
    # in has none yet.
    def agents: . as $start | number as $n | busy as $busy
      | (1 + (if $busy > 1 then 1 else 0 end) + $n % 2) as $executors
      | {file: "agents/\($start | day_name).jsonl",
         line: {type: "hour", schema: 1, at: ($start + 3600), pid: 4242,
                generation: ($hours[0] + 12), start: $start, from: $start, to: ($start + 3600),
                observed_s: 3600, samples: 360,
                sessions: [{kind: "worker", model: "claude-opus-5-5",
                            started: (if $n % 4 == 0 then 1 else 0 end),
                            went_stale: (if $n % 9 == 4 then 1 else 0 end),
                            went_lost: (if $n % 37 == 11 then 1 else 0 end),
                            stale_s: (if $n % 9 == 4 then 840 else 0 end), lost_s: 0}],
                running_roles: [
                  {role: "orchestrator", peak: 1, mean: 1},
                  {role: "executor", peak: $executors, mean: ($executors - 0.4)},
                  {role: "reviewer", peak: 1, mean: (if $busy > 1 then 0.7 else 0.2 end)}],
                running_agents: {peak: ($executors + 2),
                                 mean: ($executors + 0.6 + (if $busy > 1 then 0.7 else 0.2 end))},
                load_1m: {peak: (2.4 + $busy * 1.9 + $n % 4 * 0.3), mean: (1.1 + $busy * 0.9)},
                load_15m: {peak: (1.8 + $busy * 1.2), mean: (1.0 + $busy * 0.8)}}};
    def health: . as $start | number as $n | busy as $busy
      | {file: "health/\($start | day_name).jsonl",
         line: {schema: 1, at: ($start + 3600), pid: 4242, generation: ($hours[0] + 12),
                start: $start, from: $start, to: ($start + 3600), partial: false,
                dispatch: {ok: 360, failed: (if $n % 41 == 17 then 1 else 0 end)},
                sweep: {ok: 12, failed: 0},
                requests: {count: (900 + $busy * 700 + $n % 90),
                           slow: (if $busy >= 3 then $n % 3 else 0 end),
                           unanswered: (if $n % 53 == 29 then 1 else 0 end)},
                writes: {count: (40 + $busy * 35), p50_ms: 4, p90_ms: (9 + $busy * 3)}}};
  ([range($today - 11 * 86400; $today + 1; 86400)] | map(report))[],
  ($hours | map(select(. < $this_hour)) | map(agents, health))[]
  | "\(.file)\t\(.line | tojson)"
' | while IFS=$'\t' read -r file line; do
    printf '%s\n' "$line" >>"$state/$file"
done
