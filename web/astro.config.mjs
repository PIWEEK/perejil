// @ts-check
import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import starlightThemeFlexoki from "starlight-theme-flexoki";

import { satteri } from "@astrojs/markdown-satteri";
import { perejilGrammar } from "./src/lib/perejil-grammar";
import { perejilMarkdown } from "./src/lib/perejil-markdown";

// https://astro.build/config
export default defineConfig({
  site: "https://piweek.github.io",
  base: "/perejil",
  markdown: { processor: satteri({ mdastPlugins: [perejilMarkdown] }) },
  // Lets the dev server read the wasm from ../pkg.
  vite: { server: { fs: { allow: [".", "../pkg"] } } },
  integrations: [
    starlight({
      title: "Perejil",
      plugins: [starlightThemeFlexoki()],
      expressiveCode: { shiki: { langs: [perejilGrammar] } },
      customCss: ["./src/styles/styles.css"],
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/piweek/perejil",
        },
      ],
      sidebar: [
        { label: "Playground", link: "playground/" },
        {
          label: "Guides",
          items: [
            { label: "Writing recipes", slug: "guides/writing-recipes" },
            { label: "Rendering diagrams", slug: "guides/rendering-diagrams" },
          ],
        },
        {
          label: "Examples",
          items: [{ autogenerate: { directory: "examples" } }],
        },
      ],
    }),
  ],
});
