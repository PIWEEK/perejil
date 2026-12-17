// @ts-check
import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import starlightThemeFlexoki from "starlight-theme-flexoki";

// https://astro.build/config
export default defineConfig({
  site: "https://piweek.github.io",
  base: "/perejil",
  integrations: [
    starlight({
      title: "Perejil",
      plugins: [starlightThemeFlexoki()],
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
          items: [{ label: "Writing recipes", slug: "guides/writing-recipes" }],
        },
        {
          label: "Examples",
          items: [{ autogenerate: { directory: "examples" } }],
        },
      ],
    }),
  ],
});
