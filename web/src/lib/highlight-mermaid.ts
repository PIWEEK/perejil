import { createHighlighterCore } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import mermaid from "shiki/langs/mermaid.mjs";
// Relative paths, because the theme package doesn't export these files.
import dark from "../../node_modules/starlight-theme-flexoki/syntax-themes/flexoki-dark.json";
import light from "../../node_modules/starlight-theme-flexoki/syntax-themes/flexoki-light.json";

// Both themes are named "Flexoki", and Shiki needs unique names.
const highlighter = await createHighlighterCore({
  engine: createJavaScriptRegexEngine(),
  langs: [mermaid],
  themes: [
    {
      ...light,
      name: "flexoki-light",
      type: "light",
      // The site's code blocks darken these two colors for contrast.
      colorReplacements: { "#66800b": "#586e09", "#24837b": "#1f726b" },
    },
    { ...dark, name: "flexoki-dark", type: "dark" },
  ],
});

/** Highlights Mermaid code as HTML, with the same colors as the site's code blocks. */
export const highlightMermaid = (code: string): string =>
  highlighter.codeToHtml(code, {
    lang: "mermaid",
    themes: { light: "flexoki-light", dark: "flexoki-dark" },
    defaultColor: "light-dark()",
  });
