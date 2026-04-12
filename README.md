# Raysetta Rust

A raytracer written in Rust. Part of the [Raysetta project](https://github.com/danini-the-panini/raysetta). Based on [Ray Tracing in One Weekend](https://raytracing.github.io/).

## Compile

```bash
cargo build --release
```

## Run

```bash
target/release/raysetta scene.json --width 800 --height 600 --samples 50 --depth 100 > output.ppm
```
