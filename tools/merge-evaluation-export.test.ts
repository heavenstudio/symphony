// Run with tools/node.sh node --experimental-test-coverage --test tools/merge-evaluation-export.test.ts.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { gunzipSync } from "node:zlib";
import { runInNewContext } from "node:vm";
import { replaceStrategySlot, strategyContent } from "./merge-evaluation-strategy.ts";
import { buildPortable, embedReportImages, publishGraphData } from "./merge-evaluation-export.ts";

const analysis = fileURLToPath(new URL("../docs/product/analysis/", import.meta.url));
const graphDir = join(analysis, "merge-feature-map");
const portable = buildPortable();
const packed = /<script type="application\/octet-stream" id="portable-graph">([A-Za-z0-9+/=]+)<\/script>/.exec(portable);
assert.ok(packed, "portable edition has a gzip payload");
const graph = gunzipSync(Buffer.from(packed[1], "base64")).toString("utf8");

function jsonScript(html: string, id: string) {
  const marker = '<script type="application/json" id="' + id + '">';
  const start = html.indexOf(marker);
  assert.notEqual(start, -1, "embedded " + id);
  return JSON.parse(html.slice(start + marker.length, html.indexOf("</script>", start)));
}

test("the published download is reproducible from the report and viewer", () => {
  const published = readFileSync(join(analysis, "merge-evaluation/merge-evaluation.html"), "utf8");
  assert.ok(published === portable, "Regenerate with tools/node.sh node tools/merge-evaluation-export.ts");
  const standalone = readFileSync(join(graphDir, "feature-map.html"), "utf8");
  const viewer = graph.replace(/<script type="application\/json" id="portable-images">[^<]*<\/script>\n/, "");
  assert.ok(viewer === standalone, "portable and standalone graph viewers differ");
  assert.equal((portable.match(/<section id=/g) || []).length, 7);
  assert.equal((portable.match(/id="options-/g) || []).length, 16);
});

test("each feature has its explanation and each mapped image carries its original bytes once", () => {
  const data = jsonScript(graph, "feature-graph");
  const summaries = jsonScript(graph, "feature-summaries");
  const published = JSON.parse(readFileSync(join(graphDir, "feature-graph.json"), "utf8"));
  assert.deepEqual(data, published);
  assert.equal(data.nodes.length, 1662);
  assert.deepEqual(Object.keys(summaries).sort(), data.nodes.map((node: {id: string}) => node.id).sort());
  assert.ok(Object.values(summaries).every(s => typeof s === "string" && s.trim() !== ""));

  const catalog = JSON.parse(readFileSync(join(graphDir, "feature-screenshots.json"), "utf8"));
  assert.deepEqual(jsonScript(graph, "feature-screenshots"), catalog);
  const images = jsonScript(graph, "portable-images");
  const reportDir = join(analysis, "merge-evaluation");
  const report = readFileSync(join(reportDir, "presentation.html"), "utf8");
  const galleryPaths = [...report.matchAll(/<(?:img|a) data-report-image (?:src|href)="([^"]+)"/g)]
    .map(match => relative(graphDir, resolve(reportDir, match[1])));
  const paths = [...new Set<string>([...catalog.screenshots.map((shot: {image: string}) => shot.image), ...galleryPaths])].sort();
  assert.deepEqual(Object.keys(images).sort(), paths);
  for (const path of paths) {
    const ext = path.split(".").at(-1);
    const bytes = readFileSync(join(graphDir, path));
    assert.ok(images[path] === "data:image/" + (ext === "svg" ? "svg+xml" : ext) + ";base64," + bytes.toString("base64"), path);
  }
});

test("the offline similarity network covers every source record exactly once and retains its model and edges", () => {
  const network = jsonScript(graph, "feature-similarity");
  assert.deepEqual(network, JSON.parse(readFileSync(join(graphDir, "feature-similarity.json"), "utf8")));
  const nodes = jsonScript(graph, "feature-graph").nodes;
  const concepts = network.concepts as {id: string; features: string[]; cluster: string}[];
  const ids = new Set(concepts.map(concept => concept.id));
  const clusters = new Set(network.clusters.map((topic: {id: string}) => topic.id));
  assert.equal(ids.size, concepts.length);
  assert.deepEqual(concepts.flatMap(concept => concept.features).sort(), nodes.map((n: {id:string}) => n.id).sort());
  assert.ok(concepts.every(concept => clusters.has(concept.cluster)));
  assert.ok(network.method.model && Number.isInteger(network.method.dimensions) && network.method.dimensions > 0);
  assert.ok(network.links.length > 0);
  for (const {a, b, score} of network.links) {
    assert.ok(ids.has(a) && ids.has(b) && a !== b);
    assert.ok(Number.isFinite(score) && score >= -1 && score <= 1);
  }
});

test("the published map includes each topic and feature in one stable region and fits children inside their parents", () => {
  type Circle = {x: number; y: number; r: number};
  type Group = {id: string; layout: Circle};
  const network = jsonScript(graph, "feature-similarity");
  const regions = network.regions as (Group & {topics: string[]; count: number})[];
  const topics = network.clusters as (Group & {region: string})[];
  const concepts = network.concepts as (Group & {cluster: string})[];
  assert.ok(regions.length > 1 && topics.length > regions.length && concepts.length > topics.length);
  assert.equal(new Set(regions.map(r => r.id)).size, regions.length);
  assert.equal(new Set(topics.map(t => t.id)).size, topics.length);
  assert.deepEqual(regions.flatMap(r => r.topics).sort(), topics.map(t => t.id).sort());
  function fits(child: Circle, parent: Circle): boolean {
    return child.r > 0 && Math.hypot(child.x - parent.x, child.y - parent.y) + child.r <= parent.r;
  }
  const world = {x: 0.5, y: 0.5};
  for (const region of regions) {
    const {x, y, r} = region.layout;
    assert.ok(r > 0 && Math.abs(x - world.x) + r <= 0.5 && Math.abs(y - world.y) + r <= 0.5, region.id);
    const members = topics.filter(t => t.region === region.id);
    assert.deepEqual(members.map(t => t.id).sort(), region.topics.slice().sort());
    assert.ok(members.every(t => fits(t.layout, region.layout)), region.id);
    const featureCount = concepts.filter(c => region.topics.includes(c.cluster)).length;
    assert.equal(region.count, featureCount);
  }
  const worktrees = concepts.find(c => c.id === "f-8f2415ba59be");
  const topic = topics.find(t => t.id === worktrees?.cluster);
  assert.ok(topic && regions.some(r => r.id === topic.region));
  for (const id of [topic.region, topic.id]) {
    assert.ok(portable.includes('href="#features?v=graph&amp;g=' + id + '"'), "worktrees drill link " + id);
  }
  const parent = new Map(topics.map(t => [t.id, t.layout]));
  for (const concept of concepts) {
    const topic = parent.get(concept.cluster);
    assert.ok(topic && fits(concept.layout, topic), concept.id);
  }
});

test("the native compact worktree comparison resolves to the same multi-app concept and metadata offline", () => {
  const hub = readFileSync(join(analysis, "merge-evaluation.md"), "utf8");
  const example = /\[([^\]]+)\]\(merge-feature-map\/feature-map\.html#v=card&f=(f-[a-f0-9]{12}) "symphony-feature"\)/.exec(hub);
  assert.ok(example, "native hub has a compact comparison card");
  const [, title, id] = example;
  const concepts = jsonScript(graph, "feature-similarity").concepts as {id: string; title: string; features: string[]}[];
  const concept = concepts.find(c => c.id === id);
  assert.ok(concept && new Set(concept.features.map(feature => feature.split(":")[0])).size > 1);
  assert.equal(concept.title, "Isolate concurrent work in Git worktrees");
  assert.equal(title, concept.title);
  const card = jsonScript(graph, "feature-cards")[id];
  assert.equal(card.title, title);
  assert.ok(card.status.trim().length > 0);
});

test("the opening compares the same three actions in four systems and links to the matching records", () => {
  const nodes = jsonScript(graph, "feature-graph").nodes;
  const table = /<table aria-label="Selected workflow in each app">([\s\S]*?)<\/table>/.exec(portable);
  assert.ok(table);
  const links = [...table[1].matchAll(/href="#features\?([^"]+)"/g)];
  assert.deepEqual(links.map(match => {
    const params = new URLSearchParams(match[1].replaceAll("&amp;", "&"));
    const selected = nodes.find((node: {id: string}) => node.id === params.get("f"));
    assert.ok(selected);
    assert.equal(params.get("d"), selected.d);
    assert.equal(params.get("apps"), null, "opening a source feature keeps all four comparison apps visible");
    return selected.s;
  }), ["t3", "ork", "sym", "pc"]);
  for (const action of ["assign", "follow", "review"]) {
    assert.equal(table[1].split('data-job="' + action + '"').length - 1, 4);
  }
});

test("portable recommendations match the accepted domain studies and previews match the published card index", () => {
  const reviewed = JSON.parse(readFileSync(join(graphDir, "feature-recommendations.json"), "utf8"));
  assert.deepEqual(jsonScript(graph, "feature-recommendations"), reviewed);
  assert.ok(portable.includes('href="#features?v=recommendations"'));
  assert.ok(portable.includes('href="#features?v=recommendations&amp;what=internals"'));
  const cards = JSON.parse(readFileSync(join(graphDir, "feature-map.cards.json"), "utf8"));
  assert.deepEqual(jsonScript(graph, "feature-cards"), cards);
  const previews = [...portable.matchAll(/href="#features\?v=card&amp;f=([^"]+)" data-feature="([^"]+)"><span>[^<]*<\/span><strong>([^<]*)<\/strong><small>([^<]*)<\/small>/g)];
  assert.equal(previews.length, 4);
  for (const [, linkedId, id, title, status] of previews) {
    assert.equal(id, linkedId);
    assert.deepEqual({ title, status }, cards[id]);
  }
});

test("every public decision count uses the inventory and opens the matching recommendation filter", () => {
  const nodes: {id: string; s: string; k?: string}[] = jsonScript(graph, "feature-graph").nodes;
  const reviewed: {features: {id: string; decision: string}[]}[] = jsonScript(graph, "feature-recommendations").domains;
  const accepted = new Map(reviewed.flatMap(study => study.features.map(record => [record.id, record.decision] as const)));
  const table = /<tbody id="review-counts">([\s\S]*?)<\/tbody>/.exec(portable);
  assert.ok(table);
  const rows = [...table[1].matchAll(/<tr data-app="([^"]+)">([\s\S]*?)<\/tr>/g)];
  assert.deepEqual(rows.map(row => row[1]), ["t3", "ork", "sym", "pc"]);
  let total = 0;
  for (const [, app, row] of rows) {
    const decisions = [...row.matchAll(/<td data-label="([^"]+)">([\s\S]*?)<\/td>/g)];
    assert.deepEqual(decisions.map(cell => cell[1]), ["Keep", "Adopt", "Adapt", "Defer", "Omit", "Pending"]);
    for (const [, label, cell] of decisions) {
      const decision = label.toLowerCase();
      const count = nodes.filter(n => n.s === app && n.k !== "m" && (accepted.get(n.id) ?? "pending") === decision).length;
      total += count;
      if (!count) { assert.equal(cell, "0"); continue; }
      const link = /href="#features\?([^"]+)"[^>]*>([0-9]+)<\/a>/.exec(cell);
      assert.ok(link);
      assert.equal(Number(link[2]), count);
      assert.deepEqual(Object.fromEntries(new URLSearchParams(link[1].replaceAll("&amp;", "&"))), {v:"recommendations", apps:app, decision});
    }
  }
  assert.equal(total, 1619);
});

test("report addresses preserve a filtered graph's decision, domain and selected feature in the current file", () => {
  // The report and its single-file edition execute this same inline route handler.
  const declaration = /function graphAddressForState\([\s\S]*?\n}/.exec(portable);
  assert.ok(declaration);
  const route = runInNewContext("(" + declaration[0] + ")", {URLSearchParams});
  const entry = "v=graph&d=agent-roles";
  const feature = "sym:board-agents.worktree-per-task";
  const params = new URLSearchParams({v: "graph", d: "agent-roles", f: feature, apps: "sym,t3", q: "work & review"});
  for (const decision of ["add", "later", "keep", "adopt", "adapt", "defer", "omit"]) {
    params.set("graphDecision", decision);
    const message = {initial: entry, hash: "#" + params};
    assert.equal(route("#features?" + entry, entry, message), "#features?" + params);
  }
  const filtered = "#features?" + params;
  params.delete("graphDecision");
  const cleared = {initial: entry, hash: "#" + params};
  assert.equal(route(filtered, entry, cleared), "#features?" + params);
  assert.equal(route("#features", entry, cleared), undefined, "opening the unfiltered graph keeps its chapter address");
  assert.equal(route("#features?" + entry, "v=graph&d=other", {initial: entry, hash: "#v=graph&graphDecision=add"}), undefined);
  for (const chapter of ["#agents", "#features?v=card&f=example", "#features?v=recommendations&decision=omit"])
    assert.equal(route(chapter, entry, {initial: entry, hash: "#v=graph&graphDecision=add"}), undefined);
  assert.equal(route(filtered, entry, {initial: entry, hash: "#v=card&f=example"}), undefined);
  assert.ok(portable.includes('href="#features?v=graph&amp;mode=missing&amp;graphDecision=add"'));
});

test("full-source references in the portable report open online at their document or decision heading", () => {
  const sources = [...replaceStrategySlot(portable, "").matchAll(/href="([^"]*\.md(?:#[^"]*)?)"/g)].map(match => match[1]);
  assert.ok(sources.length > 16);
  assert.ok(sources.every(href => href.startsWith("https://github.com/heavenstudio/symphony/blob/main/docs/")));
  assert.ok(portable.includes('data-card="merge-backend" href="https://github.com/heavenstudio/symphony/blob/main/docs/engineering/analysis/merge-one-backend.md#the-choice"'));
  assert.ok(sources.some(href => href.endsWith("/merge-client.md#what-each-client-costs-a-browser")));
});

test("the native, hosted and portable strategy preserve caveats, source URLs and exact feature IDs", () => {
  const cards = {"sym:fixture.handoff": {title: "Handoff [audit]", status: "Implemented in Symphony · Recommend keeping"}};
  const domains = [{id:"handoffs", name:"Handoffs & recovery"}];
  const summary = "Keep the handoff explicit.\n\nThe offline rehearsal covered a single workspace.";
  const source = { summary, sections: [{title: "Reuse the handoff", rationale:
    "A [trial log](handoff.md#trial) documents the recovery. See the [upstream note](https://example.org/research.md).",
    features: ["sym:fixture.handoff"]}, {title:"Open question", rationale:"Cross-team use remains unmeasured.", features:[]}] };
  const result = strategyContent(source, cards, domains, 1, 1);
  assert.ok(result.native.includes(summary));
  assert.ok(result.native.includes("Independent review covers all 1 record."));
  assert.ok(result.native.includes('[Handoff \\[audit\\]](merge-feature-map/feature-map.html#v=card&f=sym%3Afixture.handoff "symphony-feature")'));
  assert.ok(result.native.includes("[trial log](handoff.md#trial)"));
  assert.ok(result.native.includes("merge-feature-map/feature-map.html?raw#v=recommendations&dom=handoffs"));
  assert.ok(result.html.includes("Keep the handoff explicit.</p>\n<p>The offline rehearsal covered a single workspace."));
  assert.ok(result.html.includes('href="../handoff.md#trial"'));
  assert.ok(result.html.includes('href="https://example.org/research.md"'));
  assert.ok(result.html.includes('href="#features?v=card&amp;f=sym%3Afixture.handoff"'));
  assert.ok(result.html.includes('href="#features?v=recommendations&amp;dom=handoffs"'));
  for (const output of [result.native, result.html]) assert.ok(output.includes("Cross-team use remains unmeasured."));
  assert.throws(() => strategyContent({...source, sections:[{...source.sections[0], features:["missing"]}]}, cards, domains, 1, 1), /Unknown product strategy feature/);
  assert.throws(() => strategyContent({...source, sections:[{...source.sections[0], rationale:"Invalid [reference](#nowhere)"}]}, cards, domains, 1, 1), /Unknown strategy reference/);
  const pending = strategyContent(undefined, cards, [], 0, 1);
  assert.equal(pending.html, "");
  assert.ok(pending.native.includes("Independent review covers 0 of 1 record"));
  assert.ok(strategyContent(undefined, cards, [], 1, 1).native.includes("after independent review"));
  const region = "<!-- product-strategy:start -->\nOLD\n<!-- product-strategy:end -->";
  assert.equal(replaceStrategySlot("saved\n" + region + "\nafter","review"), "saved\n" + region.replace("OLD","\nreview\n") + "\nafter");
  assert.throws(() => replaceStrategySlot(region+region,"mistake"), /Expected one/);
});

test("the command writes a requested path and refuses a stale download without changing it", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-merge-export-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const file = join(folder, "shared", "report.html");
  const tool = fileURLToPath(new URL("./merge-evaluation-export.ts", import.meta.url));
  function run(args: string[]) { return spawnSync(process.execPath, [tool, ...args], {encoding: "utf8"}); }
  const wrote = run([file]);
  assert.equal(wrote.status, 0, wrote.stderr);
  assert.ok(readFileSync(file, "utf8") === portable);
  assert.equal(run(["--check", file]).status, 0);
  writeFileSync(file, "old content");
  const stale = run(["--check", file]);
  assert.notEqual(stale.status, 0);
  assert.match(stale.stderr, /Regenerate the portable merge evaluation/);
  assert.equal(readFileSync(file, "utf8"), "old content");
  const invalid = run(["--check", file, "extra"]);
  assert.notEqual(invalid.status, 0);
  assert.match(invalid.stderr, /Expected \[--check\]/);
});

test("an unrecognised viewer or screenshot format fails before producing a partial file", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-merge-fixture-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const tools = join(folder, "tools");
  const graph = join(folder, "docs/product/analysis/merge-feature-map");
  mkdirSync(tools);
  mkdirSync(graph, { recursive: true });
  const tool = join(tools, "merge-evaluation-export.ts");
  copyFileSync(fileURLToPath(new URL("./merge-evaluation-export.ts", import.meta.url)), tool);
  copyFileSync(fileURLToPath(new URL("./merge-evaluation-strategy.ts", import.meta.url)), join(folder, "tools/merge-evaluation-strategy.ts"));
  const catalog = join(graph, "feature-screenshots.json");
  const output = join(folder, "output.html");
  writeFileSync(output, "prior portable file");
  writeFileSync(join(graph, "feature-map.html"), "<head></head><head></head>");
  for (const [screenshots, expected] of [
    [[], /Expected exactly one HTML marker/],
    [[{image: "unexpected.tiff"}], /Unsupported screenshot format/],
  ] as const) {
    writeFileSync(catalog, JSON.stringify({screenshots}));
    const result = spawnSync(process.execPath, [tool, output], {encoding: "utf8"});
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, expected);
    assert.equal(readFileSync(output, "utf8"), "prior portable file");
  }
});

test("updating the graph changes only its three generated inert payloads and safely quotes markup in their strings", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-merge-graph-slots-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const file = join(folder, "feature-map.html");
  const meta = (id: string, value: string) => '<script type="application/json" id="' + id + '">' + value + "</script>";
  const cards = {example: {title: "</script><div>Source text", status: "Review pending"}};
  const accepted = {domains: []};
  writeFileSync(join(folder, "feature-map.cards.json"), JSON.stringify(cards));
  writeFileSync(join(folder, "feature-recommendations.json"), JSON.stringify(accepted));
  const similarity = {concepts: [{id: "handoffs", label: "Task <handoff>"}]};
  writeFileSync(join(folder, "feature-similarity.json"), JSON.stringify(similarity));
  const beginning = "<!doctype html><title>Current viewer</title>";
  const middle = "<main>Concurrent atlas update</main>";
  const ending = "<script>startViewer()</script>";
  const source = beginning + meta("feature-cards", "{}") + middle + meta("feature-recommendations", "{}") + meta("feature-similarity","{}") + ending;
  writeFileSync(file, source);
  publishGraphData(folder);
  const current = readFileSync(file, "utf8");
  assert.deepEqual(jsonScript(current, "feature-cards"), cards);
  assert.deepEqual(jsonScript(current, "feature-recommendations"), accepted);
  assert.equal(current, beginning + meta("feature-cards", JSON.stringify(cards).replaceAll("<", "\\u003c")) + middle +
    meta("feature-recommendations", JSON.stringify(accepted)) + meta("feature-similarity", JSON.stringify(similarity).replaceAll("<", "\\u003c")) + ending);
  publishGraphData(folder);
  assert.equal(readFileSync(file, "utf8"), current);
  for (const invalid of [source + meta("feature-cards", "{}"), source.replace('id="feature-cards"', 'id="renamed"')]) {
    writeFileSync(file, invalid);
    assert.throws(() => publishGraphData(folder), /Expected one graph data element: feature-cards/);
    assert.equal(readFileSync(file, "utf8"), invalid);
  }
});

test("publishing refreshes hosted and portable review counts and card labels from their shared sources", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-merge-labels-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const tool = join(folder, "tools/merge-evaluation-export.ts");
  const graph = join(folder, "docs/product/analysis/merge-feature-map");
  const report = join(folder, "docs/product/analysis/merge-evaluation");
  for (const directory of [join(folder, "tools"), graph, report]) mkdirSync(directory, { recursive: true });
  copyFileSync(fileURLToPath(new URL("./merge-evaluation-export.ts", import.meta.url)), tool);
  copyFileSync(fileURLToPath(new URL("./merge-evaluation-strategy.ts", import.meta.url)), join(folder, "tools/merge-evaluation-strategy.ts"));
  writeFileSync(join(graph, "feature-screenshots.json"), '{"screenshots":[]}');
  const graphFile = join(graph, "feature-map.html");
  writeFileSync(join(graph, "feature-similarity.json"), JSON.stringify({concepts: []}));
  const region = "<!-- product-strategy:start -->\n<!-- product-strategy:end -->";
  const hubFile = join(folder, "docs/product/analysis/merge-evaluation.md");
  writeFileSync(hubFile, "# Comparison\n\n" + region);
  writeFileSync(join(graph, "feature-graph.json"), JSON.stringify({domains: [{id:"processes",name:"Processes"}], nodes: [{id:"sym:fixture.handoff",s:"sym"},{id:"ork:fixture.recovery",s:"ork"}]}));
  const status = "Equivalent · Recommend adapting";
  const cards = JSON.stringify({
    "sym:fixture.handoff": {title: "One < two", status}, "ork:fixture.recovery": {title: "Two", status: "Review pending"},
    "f-123456789abc": {title: "Recovery", status: "2 source implementations"},
  });
  writeFileSync(join(graph, "feature-map.cards.json"), cards);
  const reportFile = join(report, "presentation.html");
  const source = region + '<p class="scope" id="recommendation-status">Pending</p>' +
    '<a data-feature="sym:fixture.handoff"><span>Fixture</span><strong>Old title</strong><small>Old status</small></a>' +
    '<script type="application/octet-stream" id="portable-graph"></script>';
  writeFileSync(reportFile, source);
  for (const [accepted, expected] of [
    [["sym:fixture.handoff"], "Independent review covers 1 of 2 records."],
    [["sym:fixture.handoff", "ork:fixture.recovery"], "All 2 records have an independently reviewed recommendation."],
  ] as const) {
    const reviewed = JSON.stringify({domains: [{domain:"processes",features: accepted.map(id => ({id, decision:"adapt"}))}]});
    writeFileSync(join(graph, "feature-recommendations.json"), reviewed);
    const head = '<html><head></head><body><script type="application/json" id="feature-cards">' + cards + '</script>';
    writeFileSync(graphFile, head + '<script type="application/json" id="feature-recommendations">{"domains":[]}</script><script type="application/json" id="feature-similarity">{}</script></body></html>');
    const stale = spawnSync(process.execPath, [tool, "--check"], {encoding: "utf8"});
    assert.notEqual(stale.status, 0);
    assert.match(stale.stderr, /Refresh the embedded feature-recommendations/);
    const result = spawnSync(process.execPath, [tool], {encoding: "utf8"});
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(jsonScript(readFileSync(graphFile, "utf8"), "feature-recommendations"), JSON.parse(reviewed));
    for (const file of [reportFile, join(report, "merge-evaluation.html")]) {
      const page = readFileSync(file, "utf8");
      assert.ok(page.includes(expected));
      assert.ok(page.includes("<strong>One &lt; two</strong><small>" + status + "</small>"));
    }
  }
  writeFileSync(join(folder, "docs/product/analysis/handoff.md"), "# Handoffs\n\n## Trial\n");
  writeFileSync(join(graph, "feature-strategy.json"), JSON.stringify({
    summary: "Share the handoff record.", sections: [{title:"Keep the audit", rationale:"Only one team participated in the [trial](handoff.md#trial).",
      features:["sym:fixture.handoff"]}],
  }));
  const accepted = spawnSync(process.execPath, [tool], {encoding:"utf8"});
  assert.equal(accepted.status, 0, accepted.stderr);
  const hub = readFileSync(hubFile, "utf8");
  const hosted = readFileSync(reportFile, "utf8");
  const download = readFileSync(join(report, "merge-evaluation.html"), "utf8");
  for (const file of [hub, hosted, download]) {
    assert.ok(file.includes("Share the handoff record.") && file.includes("Only one team participated"));
    assert.ok(file.includes("dom=processes"));
  }
  assert.ok(hub.includes("symphony-feature") && !hub.includes("will appear here"));
  assert.ok(hosted.includes('href="../handoff.md#trial"'));
  assert.ok(download.includes('href="https://github.com/heavenstudio/symphony/blob/main/docs/product/analysis/handoff.md#trial"'));
  writeFileSync(reportFile, source);
  const check = spawnSync(process.execPath, [tool, "--check"], {encoding: "utf8"});
  assert.notEqual(check.status, 0);
  assert.match(check.stderr, /Refresh the report/);
});


test("report full-size links and gallery images share encoded bytes and never fetch local files offline", () => {
  const images = jsonScript(graph, "portable-images");
  const gallery = [...portable.matchAll(/<(img|a) data-report-image data-portable-image="([^"]+)"/g)];
  assert.ok(gallery.filter(match => match[1] === "img").length >= 12);
  assert.ok(gallery.every(match => images[match[2]]?.startsWith("data:image/")));
  assert.ok(!/<(?:img|a) data-report-image (?:src|href)=/.test(portable));
  for (const key of ["../merge-code-changes/t3-diff-small-hunk-dark.webp", "../merge-code-changes/symphony-diff-small-hunk-dark.webp"]) {
    assert.ok(gallery.some(match => match[1] === "img" && match[2] === key));
    assert.equal(Object.keys(images).filter(path => path === key).length, 1);
  }
  const native = readFileSync(join(analysis, "../../engineering/analysis/merge-client.md"), "utf8");
  const hub = readFileSync(join(analysis, "merge-evaluation.md"), "utf8");
  for (const document of [native, hub, portable]) {
    for (const metric of ["184,926", "4,458,120", "0.040", "0.490", "1,635,659", "2,280,809", "276,896"]) assert.ok(document.includes(metric), metric);
    assert.ok(document.includes("merge-client-workspace"));
  }
});

test("report image embedding handles shared paths, SVG, invalid attributes, unsupported formats and missing files", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-report-images-"));
  t.after(() => rmSync(folder, {recursive:true, force:true}));
  writeFileSync(join(folder, "proposal.svg"), '<svg xmlns="http://www.w3.org/2000/svg"/>');
  const images = {"../shared.webp": "data:image/webp;base64,AAAA"};
  const source = '<img data-report-image src="../shared.webp" alt="Existing capture">' +
    '<a data-report-image href="proposal.svg">Original</a><img data-report-image src="proposal.svg" alt="Proposal">';
  const result = embedReportImages(source, folder, folder, images);
  assert.equal(Object.keys(images).length, 2);
  assert.equal((result.match(/data-portable-image="proposal.svg"/g) || []).length, 2);
  assert.ok(result.includes('alt="Existing capture"'));
  assert.ok(images["proposal.svg"].startsWith("data:image/svg+xml;base64,"));
  for (const tag of ['<img data-report-image href="bad.png"', '<a data-report-image src="bad.png"']) {
    assert.throws(() => embedReportImages(tag, folder, folder, {}), /Invalid report image attribute/);
  }
  assert.throws(() => embedReportImages('<img data-report-image src="bad.tiff"', folder, folder, {}), /Unsupported report image format/);
  assert.throws(() => embedReportImages('<img data-report-image src="missing.png"', folder, folder, {}), /ENOENT/);
  assert.equal(embedReportImages('<a href="source.md">Source</a>', folder, folder, {}), '<a href="source.md">Source</a>');
});
