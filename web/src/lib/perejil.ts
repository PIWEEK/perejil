import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { render } from "pele";
import { initSync, run } from "perejil";

// Resolved from the project root: import.meta.url changes once Astro bundles this.
const require = createRequire(import.meta.url);
initSync({ module: readFileSync(require.resolve("perejil/perejil_bg.wasm")) });

export const toMermaid = (source: string): string => run(source);

export const toSvg = (source: string): string => {
  // A per-source prefix avoids SVG id clashes between diagrams on a page.
  const hash = createHash("sha256").update(source).digest("hex").slice(0, 8);
  return render(toMermaid(source), { idPrefix: `perejil-${hash}-` }).svg;
};
