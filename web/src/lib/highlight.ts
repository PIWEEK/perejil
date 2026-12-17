import { StateField } from "@codemirror/state";
import { Decoration, EditorView } from "@codemirror/view";
import { createHighlighterCore, stringifyTokenStyle } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import mermaid from "shiki/langs/mermaid.mjs";
// Relative paths, because the theme package doesn't export these files.
import dark from "../../node_modules/starlight-theme-flexoki/syntax-themes/flexoki-dark.json";
import light from "../../node_modules/starlight-theme-flexoki/syntax-themes/flexoki-light.json";
import { perejilGrammar } from "./perejil-grammar";

// Both themes are named "Flexoki", and Shiki needs unique names.
const highlighter = await createHighlighterCore({
  engine: createJavaScriptRegexEngine(),
  langs: [mermaid, perejilGrammar],
  themes: [
    {
      ...light,
      name: "flexoki-light",
      type: "light",
      // The site's code blocks adjust these colors for contrast.
      colorReplacements: {
        "#66800b": "#586e09",
        "#24837b": "#1f726b",
        "#ad8301": "#826201",
        "#bc5215": "#aa4a13",
        "#6f6e69": "#686762",
      },
    },
    {
      ...dark,
      name: "flexoki-dark",
      type: "dark",
      colorReplacements: { "#878580": "#8c8a85", "#8b7ec8": "#8d80c9" },
    },
  ],
});

const colors = {
  themes: { light: "flexoki-light", dark: "flexoki-dark" },
  defaultColor: "light-dark()",
} as const;

/** Highlights Mermaid code as HTML, with the same colors as the site's code blocks. */
export const highlightMermaid = (code: string): string =>
  highlighter.codeToHtml(code, { lang: "mermaid", ...colors });

const decorate = (recipe: string) => {
  const { tokens } = highlighter.codeToTokens(recipe, { lang: "perejil", ...colors });
  return Decoration.set(
    tokens.flat().map(({ offset, content, htmlStyle = {} }) =>
      Decoration.mark({
        attributes: { style: stringifyTokenStyle(htmlStyle) },
      }).range(offset, offset + content.length),
    ),
  );
};

/** CodeMirror extension that highlights the whole recipe, since recipes are short. */
export const recipeHighlighting = StateField.define({
  create: ({ doc }) => decorate(doc.toString()),
  update: (decorations, { docChanged, state }) =>
    docChanged ? decorate(state.doc.toString()) : decorations,
  provide: (field) => EditorView.decorations.from(field),
});
