import { defineMdastPlugin } from "satteri";
import { toMermaid, toSvg } from "./perejil";

export const perejilMarkdown = defineMdastPlugin({
  name: "perejil",
  code(node, ctx) {
    if (node.lang !== "perejil") return;
    const modes = node.meta?.split(/\s+/) ?? [];

    if (modes.includes("mermaid")) {
      ctx.replaceNode(node, {
        type: "code",
        lang: "mermaid",
        value: toMermaid(node.value),
      });
    } else if (modes.includes("svg")) {
      ctx.replaceNode(node, {
        type: "html",
        value: `<figure class="perejil">${toSvg(node.value)}</figure>`,
      });
    }
  },
});
