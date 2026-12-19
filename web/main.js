import init, { Painting } from "./pkg/piet_wasm.js";

const CANVAS = { width: 1, height: 1.25 };
const BUDGET = 4;
const COMPOSITIONS = 99999;
const LINE_WIDTH = 0.012;
const PALETTE = {
    paper: "#f2efe6",
    red: "#d52b1e",
    yellow: "#f5cc28",
    blue: "#1c4f9c",
    ink: "#141414",
};
const SVG = "http://www.w3.org/2000/svg";

function colorFor(tag) {
    switch (tag % 8) {
        case 0:
            return PALETTE.red;
        case 1:
            return PALETTE.yellow;
        case 2:
            return PALETTE.blue;
        default:
            return PALETTE.paper;
    }
}

function element(name, attributes) {
    const node = document.createElementNS(SVG, name);
    for (const [key, value] of Object.entries(attributes)) {
        node.setAttribute(key, value);
    }
    return node;
}

function cells(blocks) {
    const out = [];
    for (let i = 0; i < blocks.length; i += 5) {
        const [x0, y0, x1, y1, tag] = blocks.subarray(i, i + 5);
        out.push(
            element("rect", {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
                fill: colorFor(tag),
            }),
        );
    }
    return out;
}

function cuts(lines) {
    const out = [];
    for (let i = 0; i < lines.length; i += 4) {
        const [x0, y0, x1, y1] = lines.subarray(i, i + 4);
        out.push(
            element("line", {
                x1: x0,
                y1: y0,
                x2: x1,
                y2: y1,
                stroke: PALETTE.ink,
                "stroke-width": LINE_WIDTH,
                "stroke-linecap": "square",
            }),
        );
    }
    return out;
}

function frame() {
    return element("rect", {
        x: 0,
        y: 0,
        width: CANVAS.width,
        height: CANVAS.height,
        fill: "none",
        stroke: PALETTE.ink,
        "stroke-width": 2 * LINE_WIDTH,
    });
}

function draw(svg, painting) {
    svg.replaceChildren(
        ...cells(painting.blocks()),
        ...cuts(painting.lines()),
        frame(),
    );
}

function freshComposition() {
    const [random] = crypto.getRandomValues(new Uint32Array(1));
    return 1 + (random % COMPOSITIONS);
}

function label(composition, hint) {
    const title = document.createElement("b");
    title.textContent = `Composition No. ${composition}.`;
    return [title, ` ${hint}`];
}

await init();

const svg = document.getElementById("painting");
const caption = document.getElementById("caption");
let painting = null;

function paint(composition) {
    painting?.free();
    painting = new Painting(composition, CANVAS.width, CANVAS.height, BUDGET);
    draw(svg, painting);
    caption.replaceChildren(...label(composition, "Click for another."));
}

svg.addEventListener("click", () => paint(freshComposition()));
paint(2026);
