# Piet-à-Terre

A tiny apartment where Piet Mondrian handed his brush to a random number generator.

![Composition No. 63895: a Mondrian-style grid of red, yellow, blue, and cream rectangles](.github/screenshot.png)

Click the canvas and a totally new painting goes up on the wall.
No brushes were harmed in the process.

A Mondrian Process (Roy and Teh, 2008) does all the work.
It picks a random spot, slices the canvas in two, and hands each half back to itself to slice again.
Longer sides are likelier to get cut, which keeps the boxes from turning into something you can pick your teeth with.
When the budget runs out, the knife goes down and the paint comes out: thick black lines, lots of cream, and a splash of red, yellow, or blue.

The slicing happens in Rust, squeezed into WebAssembly so your browser can do the painting.
Every composition gets a number, and there are more of them than anyone has time to look at.
I've looked at a lot of them anyway hahaha.

## Run It

You need Rust, [`just`](https://github.com/casey/just), [`wasm-pack`](https://github.com/rustwasm/wasm-pack), and [`miniserve`](https://github.com/svenstaro/miniserve).

```sh
just serve
```

Then open http://127.0.0.1:8080 and start clicking.

## License

BSD 2-Clause; see [LICENSE](LICENSE).
