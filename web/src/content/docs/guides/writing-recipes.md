---
title: Writing recipes
description: HOWTO write recipe diagrams with Perejil syntax.
---

**Perejil** uses a human-friendly syntax to write recipe diagrams. It generates <a href="https://mermaid.js.org/" target="_blank" rel="noopener" class="external">Mermaid</a> code out of very few lines.

## Title and steps

Every recipe starts with the `recipe` keyword and a **title**:

```perejil
recipe <Your recipe title here>
```

After that, you would list the different steps, one per line. A step is primarily an **action**, and it's the first word(s) that appear in the line.

```perejil
Heat
```

Steps can have **ingredients** that are added in that moment. Just append `:` and a list of comma-separated ingredients.

```perejil
Sauté: onion, olive oil
```

You can specify the duration of a step with `~` and the specifying for how long or until which event.

```perejil
Steep: peppermint leaves ~ 5 mins
```

```perejil
Pre-heat ~ 15 mins
```

Lastly, you can attach a note at the end of a step with the `@` symbol.

```perejil
Sauté: garlic @ Garlic burns fast!
```

## Example

This is an example of a full recipe:

```perejil
recipe Peppermint tea
Boil: water ~ 100 °C
Steep: peppermint leaves ~ 5 mins
```

Perejil would produce the following Mermaid code:

```perejil mermaid
recipe Peppermint tea
Boil: water ~ 100 °C
Steep: peppermint leaves ~ 5 mins
```

Then, you can use <a href="https://pele.run" target="_blank" rel="noopener" class="external">Pele</a> to render the Mermaid code above to SVG. See the [Rendering diagrams guide](/perejil/guides/rendering-diagrams/) for details.

```perejil svg
recipe Peppermint tea
Boil: water ~ 100 °C
Steep: peppermint leaves ~ 5 mins
```
