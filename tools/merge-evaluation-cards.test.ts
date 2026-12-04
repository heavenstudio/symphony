import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { cardIndex } from "./merge-evaluation-cards.ts";

const nodes = ["sym:one", "t3:one", "pc:one", "ork:one"].map((id) => ({
  id, s: id.split(":")[0], name: "Feature " + id,
}));
const pending = { domains: [] };
const oneConcept = { id: "f-one", title: "Shared job", features: nodes.map(node => node.id) };

test("a feature from another app can implement the same job, in either direction", () => {
  const edges = [
    { a: "t3:one", b: "sym:one", r: "partial" },
    { a: "sym:one", b: "t3:one", r: "same" },
    { a: "pc:one", b: "ork:one", r: "same" },
    { a: "sym:one", b: "ork:one", r: "depends" },
  ];
  const index = cardIndex({ nodes, edges }, pending);
  assert.deepEqual(index["sym:one"], { title: "Feature sym:one", status: "Implemented in Symphony · Review pending" });
  assert.equal(index["t3:one"].status, "Equivalent in Symphony · Review pending");
  assert.equal(index["pc:one"].status, "No mapped equivalent in Symphony · Review pending");
  assert.equal(index["ork:one"].status, index["pc:one"].status);
});

test("partial, different and complementary behaviors retain distinct statuses", () => {
  const edges = [
    { a: "pc:one", b: "sym:one", r: "complements" },
    { a: "sym:one", b: "t3:one", r: "conflict" },
    { a: "ork:one", b: "sym:one", r: "partial" },
  ];
  const index = cardIndex({ nodes, edges }, { domains: [{ features: [{ id: "pc:one", decision: "adapt" }] }] });
  assert.equal(index["pc:one"].status, "Complements Symphony · Recommend adapting");
  assert.equal(index["t3:one"].status, "Different approach in Symphony · Review pending");
  assert.equal(index["ork:one"].status, "Partial in Symphony · Review pending");
});

test("each reviewed recommendation is independent of implementation status", () => {
  for (const [decision, label] of [
    ["keep","keeping"], ["adopt","adopting"], ["adapt","adapting"], ["defer","deferring"], ["omit","omitting"],
  ]) {
    const index = cardIndex({ nodes, edges: [] }, { domains: [{ features: [{ id: "t3:one", decision }] }] });
    assert.equal(index["t3:one"].status, "No mapped equivalent in Symphony · Recommend " + label);
  }
});

test("invalid input cannot publish a recommendation or comparison under the wrong feature", () => {
  assert.throws(() => cardIndex({ nodes: [...nodes, nodes[0]], edges: [] }, pending), /unique/);
  assert.throws(() => cardIndex({ nodes, edges: [{ a:"absent", b:"sym:one", r:"same" }] }, pending), /endpoint/);
  assert.throws(() => cardIndex({ nodes, edges: [{ a:"t3:one", b:"sym:one", r:"unknown" }] }, pending), /comparison/);
  for (const features of [
    [{ id:"absent", decision:"keep" }],
    [{ id:"sym:one", decision:"keep" }, { id:"sym:one", decision:"adapt" }],
    [{ id:"t3:one", decision:"unknown" }],
  ]) assert.throws(() => cardIndex({ nodes, edges: [] }, { domains: [{ features }] }), /recommendation/);
});

test("a concept reports the standing and recommendation of its implementations", () => {
  const graph = { nodes, edges: [
    { a: "sym:one", b: "t3:one", r: "same" },
    { a: "sym:one", b: "pc:one", r: "partial" },
  ] };
  function status(features: string[], decisions: string[] = []) {
    const reviewed = { domains: [{ features: decisions.map((decision, i) => ({ id: features[i], decision })) }] };
    const concepts = [
      { ...oneConcept, features },
      ...nodes.filter(n => !features.includes(n.id)).map(n => ({ id: "f-" + n.s, title: n.name, features: [n.id] })),
    ];
    const index = cardIndex(graph, reviewed, { concepts });
    assert.equal(index["f-one"].title, "Shared job");
    for (const node of nodes) assert.deepEqual(index[node.id], cardIndex(graph, reviewed)[node.id]);
    return index["f-one"].status;
  }
  assert.equal(status(["sym:one", "t3:one"], ["keep", "keep"]), "Implemented in Symphony · Recommend keeping");
  assert.equal(status(["sym:one", "pc:one"], ["keep", "adapt"]), "Includes a Symphony implementation · Recommendations vary by implementation");
  assert.equal(status(["t3:one", "ork:one"], ["adopt"]), "Symphony coverage varies by implementation · Review incomplete");
  assert.equal(status(["pc:one"]), "Partial in Symphony · Review pending");
  assert.equal(status(["ork:one"], ["defer"]), "No mapped equivalent in Symphony · Recommend deferring");
  assert.equal(status(["sym:one", "pc:one", "ork:one"], ["keep", "adapt"]), "Includes a Symphony implementation · Recommendations vary by implementation");
});

test("concepts partition every source and cannot overwrite either type of card", () => {
  const graph = { nodes, edges: [] };
  const index = (...concepts: typeof oneConcept[]) => cardIndex(graph, pending, { concepts });
  assert.throws(() => index({ ...oneConcept, id: nodes[0].id }), /Duplicate card ID/);
  assert.throws(() => index(oneConcept, oneConcept), /Duplicate card ID/);
  for (const invalid of [{ id: "invalid" }, { title: " " }, { features: [] }]) {
    assert.throws(() => index({ ...oneConcept, ...invalid }), /Invalid concept/);
  }
  assert.throws(() => index({ ...oneConcept, features: ["missing"] }), /Unknown or repeated concept feature: missing/);
  assert.throws(() => index({ ...oneConcept, features: ["sym:one", "sym:one"] }), /repeated concept feature: sym:one/);
  assert.throws(() => index(oneConcept, { ...oneConcept, id: "f-two" }), /repeated concept feature/);
  assert.throws(() => index({ ...oneConcept, features: ["sym:one"] }), /Feature missing from concepts: t3:one/);
});

test("the published index covers every source and concept with its released title and assessment", () => {
  const directory = new URL("../docs/product/analysis/merge-feature-map/",import.meta.url);
  const read = (name: string) => JSON.parse(readFileSync(new URL(name, directory), "utf8"));
  const graph = read("feature-graph.json");
  const cards = read("feature-map.cards.json");
  const similarity = read("feature-similarity.json");
  const reviewed = read("feature-recommendations.json");
  assert.deepEqual(Object.entries(cards), Object.entries(cardIndex(graph, reviewed, similarity)));
  const sources = Object.entries(cardIndex(graph, reviewed));
  assert.deepEqual(Object.entries(cards).slice(0, sources.length), sources);
  assert.equal(Object.keys(cards).length, graph.nodes.length + similarity.concepts.length);
});

test("the catalog command checks the publication and rejects unexpected arguments", () => {
  const script = fileURLToPath(new URL("./merge-evaluation-cards.ts", import.meta.url));
  assert.equal(spawnSync(process.execPath, [script, "--check"]).status, 0);
  const invalid = spawnSync(process.execPath, [script, "--unknown"], { encoding: "utf8" });
  assert.equal(invalid.status, 1);
  assert.match(invalid.stderr, /Expected merge-evaluation-cards/);
});

test("the command replaces a stale index and preserves it when source validation fails", t => {
  const folder = mkdtempSync(join(tmpdir(), "symphony-feature-index-"));
  t.after(() => rmSync(folder, {recursive: true, force: true}));
  const tools = join(folder, "tools");
  const data = join(folder, "docs/product/analysis/merge-feature-map");
  mkdirSync(tools, {recursive: true});
  mkdirSync(data, {recursive: true});
  const script = join(tools, "merge-evaluation-cards.ts");
  copyFileSync(fileURLToPath(new URL("./merge-evaluation-cards.ts", import.meta.url)), script);
  writeFileSync(join(data, "feature-graph.json"), JSON.stringify({nodes, edges: []}));
  const similarity = join(data, "feature-similarity.json");
  writeFileSync(similarity, JSON.stringify({ concepts: [oneConcept] }));
  const reviewed = join(data, "feature-recommendations.json");
  writeFileSync(reviewed, JSON.stringify(pending));
  const file = join(data, "feature-map.cards.json");
  writeFileSync(file, "Stale catalog");
  const stale = spawnSync(process.execPath, [script, "--check"], {encoding: "utf8"});
  assert.equal(stale.status, 1);
  assert.match(stale.stderr, /Regenerate feature-map.cards.json/);
  assert.equal(readFileSync(file, "utf8"), "Stale catalog");
  const generated = spawnSync(process.execPath, [script], {encoding: "utf8"});
  assert.equal(generated.status, 0, generated.stderr);
  const bytes = readFileSync(file, "utf8");
  const cards = JSON.parse(bytes);
  assert.deepEqual(Object.keys(cards), [...nodes.map(n => n.id), "f-one"]);
  assert.equal(cards["f-one"].status, "Includes a Symphony implementation · Review pending");
  assert.deepEqual(cards["sym:one"], {title: "Feature sym:one", status: "Implemented in Symphony · Review pending"});
  assert.equal(spawnSync(process.execPath, [script, "--check"]).status, 0);
  writeFileSync(reviewed, JSON.stringify({domains: [{features: [{id: "absent", decision: "keep"}]}]}));
  const rejected = spawnSync(process.execPath, [script], {encoding: "utf8"});
  assert.notEqual(rejected.status, 0);
  assert.match(rejected.stderr, /Unknown or repeated recommendation/);
  assert.equal(readFileSync(file, "utf8"), bytes);
  writeFileSync(reviewed, JSON.stringify(pending));
  writeFileSync(similarity, JSON.stringify({ concepts: [] }));
  assert.equal(spawnSync(process.execPath, [script]).status, 1);
  assert.equal(readFileSync(file, "utf8"), bytes);
  assert.deepEqual(readdirSync(data).sort(), ["feature-graph.json", "feature-map.cards.json", "feature-recommendations.json", "feature-similarity.json"]);
});
