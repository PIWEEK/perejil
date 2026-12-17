clean:
	cargo clean
	rm -rf pkg
	rm -rf web/dist

build-wasm:
	wasm-pack build --target web --out-dir pkg

build-astro:
	npm --prefix web run build

build: build-wasm build-astro

