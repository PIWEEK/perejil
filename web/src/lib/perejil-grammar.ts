import type { LanguageRegistration } from "shiki/core";

/** TextMate grammar for recipes, shared by the docs' code blocks and the playground. */
export const perejilGrammar: LanguageRegistration = {
  name: "perejil",
  scopeName: "source.perejil",
  repository: {},
  patterns: [
    {
      name: "meta.title.perejil",
      match: "^\\s*((?i:recipe))(?![^\\s:,~@])\\s*([^:,~@]*)",
      captures: {
        1: { name: "keyword.other.perejil" },
        2: { name: "entity.name.type.perejil" },
      },
    },
    {
      name: "support.type.property-name.perejil",
      match: "^\\s*[^\\s:,~@][^:,~@]*",
    },
    {
      name: "meta.ingredient.perejil",
      match: "([:,])\\s*([^:,~@]*)",
      captures: {
        1: { name: "punctuation.separator.perejil" },
        2: { name: "string.unquoted.perejil" },
      },
    },
    {
      name: "meta.duration.perejil",
      match: "(~)\\s*([^:,~@]*)",
      captures: {
        1: { name: "punctuation.separator.perejil" },
        2: { name: "constant.numeric.perejil" },
      },
    },
    {
      name: "meta.note.perejil",
      match: "(@)\\s*([^:,~@]*)",
      captures: {
        1: { name: "punctuation.separator.perejil" },
        2: { name: "comment.line.perejil" },
      },
    },
  ],
};
