# 🍳 Perejil

A CLI tool to generate beautiful recipe diagrams.

## Usage

Generate a [Mermaid](https://mermaid.js.org/) diagram out of a Perejil source file:

```sh
perejil recipe.perejil -o perejil.mermaid
```

For full instructions on how to use the CLI, run:

```sh
perejil -h
```

## Development

### Build WebAssembly module

You need [`wasm-pack`](https://wasm-bindgen.github.io/wasm-pack/) 1.15.1 or higher.

```sh
wasm-pack --target web
```

The npm module is available at `/pkg`.

