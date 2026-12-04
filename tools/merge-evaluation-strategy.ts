// Both presentations use the same independently published text and real inventory IDs.
export type FeatureCard = { title: string; status: string };
export type ProductStrategy = { summary: string; sections: { title: string; rationale: string; features: string[] }[] };
type Domain = { id: string; name: string };

const apps: Record<string, string> = {t3: "T3 Code", ork: "Orkas", sym: "Symphony", pc: "Paperclip"};
const graph = "merge-feature-map/feature-map.html";
const html = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const markdown = (text: string) => text.replace(/[\\\[\]*_`<>]/g, "\\$&");

function prose(text: string, native: boolean): string {
  // Optional source links are relative to the Markdown hub. In the portable report the
  // exporter converts those local documents to online references at their original headings.
  const escape = native ? markdown : html;
  return text.split(/\n\s*\n/).map(paragraph => {
    let result = "";
    let end = 0;
    for (const match of paragraph.matchAll(/\[([^\]\n]+)\]\(([^\s()]+)\)/g)) {
      const [whole, label, href] = match;
      const url = /^https?:\/\//.test(href) ? href :
        /^(?!\/)(?:[\w.-]+\/)*[\w.-]+\.md(?:#[\w.-]+)?$/.test(href) ? (native ? href : "../" + href) : undefined;
      if (!url) throw new Error("Unknown strategy reference: " + href);
      result += escape(paragraph.slice(end, match.index)) + (native ? "[" + markdown(label) + "](" + url + ")"
        : '<a data-study-source href="' + html(url) + '">' + html(label) + "</a>");
      end = match.index + whole.length;
    }
    result += escape(paragraph.slice(end));
    return native ? result : "<p>" + result + "</p>";
  }).join(native ? "\n\n" : "\n");
}

export function strategyContent(strategy: ProductStrategy | undefined, cards: Record<string, FeatureCard>,
  domains: Domain[], reviewed: number, total: number): { html: string; native: string } {
  const body: string[] = [];
  const native: string[] = [];
  const count = (n: number) => n.toLocaleString("en-US");
  const unit = total === 1 ? "record" : "records";
  native.push(reviewed === total ? "Independent review covers all " + count(total) + " " + unit + "."
    : "Independent review covers " + count(reviewed) + " of " + count(total) + " " + unit + ". Other records show **Review pending**.");
  if (strategy) {
    if (typeof strategy.summary !== "string" || !strategy.summary.trim() || !Array.isArray(strategy.sections)) throw new Error("Invalid product strategy");
    body.push('<div class="product-strategy"><h3>Product strategy</h3>', prose(strategy.summary, false));
    native.push("### Product strategy", prose(strategy.summary, true));
    for (const section of strategy.sections) {
      if (!section.title?.trim() || !section.rationale?.trim() || !Array.isArray(section.features)) throw new Error("Invalid product strategy section");
      body.push("<h4>" + html(section.title) + "</h4>", prose(section.rationale, false));
      native.push("#### " + markdown(section.title), prose(section.rationale, true));
      const links = [];
      for (const id of section.features) {
        const card = cards[id];
        if (!Object.hasOwn(cards, id) || !card) throw new Error("Unknown product strategy feature: " + id);
        const fragment = "v=card&f=" + encodeURIComponent(id);
        links.push('<a class="card-preview" href="#features?' + html(fragment) + '"><span>' + html(apps[id.split(":")[0]]) +
          "</span><strong>" + html(card.title) + "</strong><small>" + html(card.status) + "</small></a>");
        native.push("[" + markdown(card.title) + "](" + graph + "#" + fragment + ' "symphony-feature")');
      }
      if (links.length) body.push('<div class="card-row">' + links.join("\n") + "</div>");
    }
    body.push("</div>");
  } else if (reviewed === total) {
    native.push("The cross-product strategy will appear here after independent review.");
  }
  if (domains.length) {
    const links = domains.map(domain => {
      const fragment = "v=recommendations&dom=" + encodeURIComponent(domain.id);
      return {
        html: '<a href="#features?' + html(fragment) + '">' + html(domain.name) + "</a>",
        native: "[" + markdown(domain.name) + "](" + graph + "?raw#" + fragment + ")",
      };
    });
    const title = "Read the " + domains.length + " published domain " + (domains.length === 1 ? "comparison" : "comparisons");
    body.push('<details class="domain-studies"><summary>' + title + '</summary><ul>' + links.map(link => "<li>" + link.html + "</li>").join("") + "</ul></details>");
    native.push("### Domain comparisons", links.map(link => link.native).join(" · "));
  }
  return { html: body.join("\n"), native: native.join("\n\n") };
}

export function replaceStrategySlot(document: string, value: string): string {
  const start = "<!-- product-strategy:start -->";
  const end = "<!-- product-strategy:end -->";
  const left = document.indexOf(start);
  const right = document.indexOf(end);
  if (left === -1 || right < left || document.lastIndexOf(start) !== left || document.lastIndexOf(end) !== right) {
    throw new Error("Expected one product strategy region");
  }
  return document.slice(0, left + start.length) + "\n\n" + value + "\n\n" + document.slice(right);
}
