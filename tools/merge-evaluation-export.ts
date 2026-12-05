// Pack the report, the graph it displays and the graph's published screenshots into one HTML
// file. Without an OUTPUT this first refreshes the graph’s inert review, card and similarity data slots
// and the hosted report’s four card labels and review count from the published sources. Run tools/node.sh node tools/merge-evaluation-export.ts [OUTPUT].
// --check regenerates in memory and compares the published download byte for byte.
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { isDeepStrictEqual } from "node:util";

import { replaceStrategySlot, strategyContent, type ProductStrategy } from "./merge-evaluation-strategy.ts";

const root = fileURLToPath(new URL("../", import.meta.url));
const analysis = join(root, "docs/product/analysis");
const destination = join(analysis, "merge-evaluation/merge-evaluation.html");
const slot = '<script type="application/octet-stream" id="portable-graph">';
const github = "https://github.com/heavenstudio/symphony/blob/main/";

function replaceOnce(text: string, target: string, replacement: string): string {
  const first = text.indexOf(target);
  if (first === -1 || text.indexOf(target, first + target.length) !== -1) {
    throw new Error("Expected exactly one HTML marker: " + target);
  }
  return text.slice(0, first) + replacement + text.slice(first + target.length);
}

// The graph ships its data as inert script elements. An interim export must never pair a
// newly published card label in the report with an older review in the offline inspector.
function requireCurrentData(graph: string, id: string, expected: unknown): void {
  const marker = '<script type="application/json" id="' + id + '">';
  const start = graph.indexOf(marker);
  const end = graph.indexOf("</script>", start + marker.length);
  if (start === -1 || end === -1 || !isDeepStrictEqual(expected, JSON.parse(graph.slice(start + marker.length, end)))) {
    throw new Error("Refresh the embedded " + id + " in feature-map.html before exporting");
  }
}

// Refresh only the designated inert payloads in the existing graph. Check the original
// again directly before replacing the file and abort if the viewer changed during generation.
export function publishGraphData(folder = join(analysis, "merge-feature-map")): void {
  const file = join(folder, "feature-map.html");
  const original = readFileSync(file, "utf8");
  let graph = original;
  const payloads = [
    ["feature-cards", "feature-map.cards.json"],
    ["feature-recommendations", "feature-recommendations.json"],
    ["feature-similarity", "feature-similarity.json"],
  ];
  for (const [id, source] of payloads) {
    const marker = '<script type="application/json" id="' + id + '">';
    const start = graph.indexOf(marker);
    const end = graph.indexOf("</script>", start + marker.length);
    if (start === -1 || end === -1 || graph.indexOf(marker, start + marker.length) !== -1) {
      throw new Error("Expected one graph data element: " + id);
    }
    const value = JSON.parse(readFileSync(join(folder, source), "utf8"));
    const encoded = JSON.stringify(value).replaceAll("<", "\\u003c");
    graph = graph.slice(0, start + marker.length) + encoded + graph.slice(end);
  }
  if (graph === original) return;
  const temporary = file + "." + process.pid + ".tmp";
  writeFileSync(temporary, graph);
  if (readFileSync(file, "utf8") !== original) {
    rmSync(temporary, { force: true });
    throw new Error("The graph changed during export. Retry with the latest viewer.");
  }
  renameSync(temporary, file);
}

// The HTML reader anchors a native decision by its card slug. GitHub anchors the containing
// Markdown heading, so the optional online source opens at the decision in either reader.
function onlineSource(href: string, directory: string): { url: string; card?: string } {
  const [file, fragment] = href.split("#");
  const path = resolve(directory, file);
  const url = new URL(relative(root, path), github);
  if (!fragment) return { url: url.href };
  let heading = "";
  for (const line of readFileSync(path, "utf8").split("\n")) {
    const match = /^#{1,6} +(.+)$/.exec(line);
    if (match) heading = match[1];
    if (/^- \[[^\]]*\] /.test(line) && line.includes("**" + fragment + "**")) {
      url.hash = heading.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, "").replaceAll(" ", "-");
      return { url: url.href, card: fragment };
    }
  }
  url.hash = fragment;
  return { url: url.href };
}

function htmlText(value: string): string {
  return value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}

type Judgment = { id: string; decision: string };
type Study = { domain: string; features: Judgment[] };
type Inventory = { nodes: { id: string; s: string; k?: string }[]; domains: {id: string; name: string}[] };

function publicReviewRows(studies: Study[], graph: Inventory): string {
  const decisions = ["keep", "adopt", "adapt", "defer", "omit", "pending"];
  const judged = new Map(studies.flatMap(study => study.features.map(record => [record.id, record.decision] as const)));
  const systems = [["t3", "T3 Code"], ["ork", "Orkas"], ["sym", "Symphony"], ["pc", "Paperclip"]];
  return systems.map(([app, name]) => {
    const counts = new Map(decisions.map(decision => [decision, 0]));
    for (const node of graph.nodes) {
      if (node.s !== app || node.k === "m") continue;
      const decision = judged.get(node.id) ?? "pending";
      if (!counts.has(decision)) throw new Error("Unknown decision for " + node.id + ": " + decision);
      counts.set(decision, counts.get(decision)! + 1);
    }
    const cells = decisions.map(decision => {
      const label = decision[0].toUpperCase() + decision.slice(1);
      const count = counts.get(decision)!;
      const url = "#features?v=recommendations&amp;apps=" + app + "&amp;decision=" + decision;
      const value = count ? '<a href="' + url + '" aria-label="' + name + ', ' + label + ', ' + count + ' public features">' + count + '</a>' : "0";
      return '<td data-label="' + label + '">' + value + '</td>';
    });
    return '          <tr data-app="' + app + '"><th scope="row">' + name + '</th>' + cells.join("") + '</tr>';
  }).join("\n");
}

// The report gallery and graph use one image dictionary, keyed relative to the graph folder.
// The portable reader resolves these keys from the already packed graph; an image cited by both
// readers therefore has one encoded copy, including its full-size link. No file URL is fetched.
export function embedReportImages(report: string, reportDirectory: string, imageDirectory: string,
  images: Record<string, string>): string {
  return report.replace(/<(img|a) data-report-image (src|href)="([^"]+)"/g,
    (_, tag: string, attribute: string, path: string) => {
      if ((tag === "img") !== (attribute === "src")) throw new Error("Invalid report image attribute");
      const file = resolve(reportDirectory, path);
      const key = relative(imageDirectory, file);
      if (!images[key]) {
        const extension = file.split(".").at(-1);
        const mime = extension === "svg" ? "svg+xml" : extension;
        if (extension !== "png" && extension !== "webp" && extension !== "svg") throw new Error("Unsupported report image format: " + path);
        images[key] = "data:image/" + mime + ";base64," + readFileSync(file).toString("base64");
      }
      return '<' + tag + ' data-report-image data-portable-image="' + htmlText(key) + '"';
    });
}

function buildReportAndDownload(): { report: string; nativeStrategy: string; portable: string } {
  const reportDir = join(analysis, "merge-evaluation");
  const graphDir = join(analysis, "merge-feature-map");
  const graph = readFileSync(join(graphDir, "feature-map.html"), "utf8");
  const pictures: { screenshots: { image: string }[] } = JSON.parse(
    readFileSync(join(graphDir, "feature-screenshots.json"), "utf8"),
  );
  const images: Record<string, string> = {};
  for (const { image } of pictures.screenshots) {
    if (images[image]) continue;
    const type = image.split(".").at(-1);
    if (type !== "png" && type !== "webp") throw new Error("Unsupported screenshot format: " + image);
    images[image] = "data:image/" + type + ";base64," + readFileSync(resolve(graphDir, image)).toString("base64");
  }
  replaceOnce(graph, "</head>", "</head>");
  const cards: Record<string, { title: string; status: string }> = JSON.parse(
    readFileSync(join(graphDir, "feature-map.cards.json"), "utf8"),
  );
  const reviewed = JSON.parse(readFileSync(join(graphDir, "feature-recommendations.json"), "utf8"));
  requireCurrentData(graph, "feature-recommendations", reviewed);
  requireCurrentData(graph, "feature-cards", cards);
  requireCurrentData(graph, "feature-similarity", JSON.parse(readFileSync(join(graphDir, "feature-similarity.json"), "utf8")));
  const reviewedCount = reviewed.domains.reduce((count: number, study: Study) => count + study.features.length, 0);
  const inventory: Inventory = JSON.parse(readFileSync(join(graphDir, "feature-graph.json"), "utf8"));
  const records = inventory.nodes.length;
  const total = records.toLocaleString("en-US");
  const status = reviewedCount === records
    ? "All " + total + " records have an independently reviewed recommendation."
    : "Independent review covers " + reviewedCount.toLocaleString("en-US") + " of " + total + " records. The remaining records show Review pending.";
  const strategyFile = join(graphDir, "feature-strategy.json");
  const strategy: ProductStrategy | undefined = existsSync(strategyFile) ? JSON.parse(readFileSync(strategyFile, "utf8")) : undefined;
  const acceptedDomains = new Set(reviewed.domains.map((study: Study) => study.domain));
  const text = strategyContent(strategy, cards, inventory.domains.filter(domain => acceptedDomains.has(domain.id)), reviewedCount, records);
  const original = replaceStrategySlot(readFileSync(join(reportDir, "presentation.html"), "utf8"), text.html);
  const report = original.replace(/(data-feature="([^"]+)"><span>[^<]*<\/span>)<strong>[^<]*<\/strong><small>[^<]*<\/small>/g,
    (_, label: string, id: string) => {
      const card = cards[id];
      if (!card) throw new Error("Unknown report feature card: " + id);
      return label + "<strong>" + htmlText(card.title) + "</strong><small>" + htmlText(card.status) + "</small>";
    }).replace(/(<tbody id="review-counts">)[\s\S]*?<\/tbody>/,
      (_, opening: string) => opening + "\n" + publicReviewRows(reviewed.domains, inventory) + "\n        </tbody>")
    .replace(/(<p class="scope" id="recommendation-status">)[\s\S]*?<\/p>/,
      (_, opening: string) => opening + htmlText(status) + "</p>");
  const withSources = report.replace(/href="((?![a-z][a-z0-9+.-]*:)[^"#]+\.md(?:#[^"]*)?)"/g, (_, href: string) => {
    const { url, card } = onlineSource(href, reportDir);
    return (card ? 'data-card="' + card + '" ' : "") + 'href="' + url + '"';
  });
  const portableReport = embedReportImages(withSources, reportDir, graphDir, images);
  const assets = '<script type="application/json" id="portable-images">' +
    JSON.stringify(images).replaceAll("<", "\\u003c") + "</script>";
  const viewer = replaceOnce(graph, "</head>", assets + "\n</head>");
  const packed = gzipSync(Buffer.from(viewer), { level: 9 }).toString("base64");
  return { report, nativeStrategy: text.native, portable: replaceOnce(portableReport, slot + "</script>", slot + packed + "</script>") };
}

export function buildPortable(): string {
  return buildReportAndDownload().portable;
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  const check = args[0] === "--check";
  if (check) args.shift();
  if (args.length > 1) throw new Error("Expected [--check] [OUTPUT]");
  const output = args.length ? resolve(args[0]) : destination;
  const publishHere = output === destination;
  if (publishHere && !check) publishGraphData();
  const { report, nativeStrategy, portable } = buildReportAndDownload();
  const reportFile = join(analysis, "merge-evaluation/presentation.html");
  const hubFile = join(analysis, "merge-evaluation.md");
  const currentHub = publishHere ? readFileSync(hubFile, "utf8") : "";
  const hub = publishHere ? replaceStrategySlot(currentHub, nativeStrategy) : "";
  if (check) {
    if (publishHere && currentHub !== hub) throw new Error("Refresh the native report’s product strategy");
    if (publishHere && readFileSync(reportFile, "utf8") !== report) throw new Error("Refresh the report’s feature card labels");
    if (readFileSync(output, "utf8") !== portable) throw new Error("Regenerate the portable merge evaluation: " + output);
  } else {
    mkdirSync(dirname(output), { recursive: true });
    const temporary = output + "." + process.pid + ".tmp";
    writeFileSync(temporary, portable);
    renameSync(temporary, output);
    if (publishHere && readFileSync(reportFile, "utf8") !== report) writeFileSync(reportFile, report);
    if (publishHere && currentHub !== hub) writeFileSync(hubFile, replaceStrategySlot(readFileSync(hubFile, "utf8"), nativeStrategy));
  }
  console.log(output + " (" + Buffer.byteLength(portable).toLocaleString("en-US") + " bytes)");
}
