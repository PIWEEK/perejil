---
title: Writing recipes
description: HOWTO write recipe diagrams with Perejil syntax.
---

**Perejil** uses a human-friendly syntax to write recipe diagrams.

Every recipe starts with the `recipe` keyword and a **title**:

```
recipe <Your recipe title here>
```

After that, you would list the different steps, one per line. A step is primarily an **action**, and it's the first word(s) that appear in the line.

```
Heat
```

Steps can have **ingredients** that are added in that moment. Just append `:` and a list of comma-separated ingredients.

```
Sauté: onion, olive oil
```

You can specify the duration of a step with `~` and the specifying for how long or until which event.

```
Steep: peppermint leaves ~ 5 mins
```

```
Pre-heat ~ 15 mins
```

Lastly, you can attach a note at the end of a step with the `@` symbol.

```
Sauté: garlic @ Garlic burns fast!
```

## Example recipes

### Sofrito

Use this as the base of many traditional Spanish dishes.

Ingredients:

- 2 onions, finely chopped
- 1 tomato can (400 g)
- 4 garlic cloves, minced
- 4 tbsp extra virgin olive oil
- 50 ml brandy
- Salt to taste
- Sugar to taste

```
recipe Sofrito
sauté  : onion, salt, olive oil ~ until translucent
sauté  : garlic ~ 1 min @ Garlic burns fast!
simmer : tomato, brandy ~ 45 min
taste for salt/sugar
```
