import { readFileSync } from "node:fs";
import { initSync, Painting } from "./pkg/piet_wasm.js";

initSync({ module: readFileSync(new URL("./pkg/piet_wasm_bg.wasm", import.meta.url)) });

const painting = new Painting(2026, 1, 1.25, 4);
const blocks = painting.blocks();
const lines = painting.lines();
const failures = [];

if (blocks.length % 5 !== 0) {
    failures.push(`cells are not rows of five: ${blocks.length} numbers`);
}
if (blocks.length / 5 !== lines.length / 4 + 1) {
    failures.push(`${blocks.length / 5} cells for ${lines.length / 4} cuts`);
}

let area = 0;
for (let i = 0; i < blocks.length; i += 5) {
    area += (blocks[i + 2] - blocks[i]) * (blocks[i + 3] - blocks[i + 1]);
}
if (Math.abs(area - 1.25) > 1e-9) {
    failures.push(`cells cover ${area}, not 1.25`);
}

let refused = false;
try {
    new Painting(2026, 1, 1.25, -1);
} catch (error) {
    refused = error instanceof Error;
}
if (!refused) {
    failures.push("a negative budget was not refused with an Error");
}

if (failures.length > 0) {
    console.error(failures.join("\n"));
    process.exit(1);
}
console.log(`smoke OK: ${lines.length / 4} cuts, ${blocks.length / 5} cells`);
