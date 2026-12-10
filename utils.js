// software-world-of-warcraft-2026 — state dump (qrvv-53b7fd)
import fs from "node:fs";

const TOPICS = ["core", "utils", "misc"];

export function present(file) {
  const data = JSON.parse(fs.readFileSync(file, "utf8"));
  return Object.fromEntries(TOPICS.map((t) => [t, Boolean(data[t])]));
}

console.table(present(process.argv[2] ?? "flags.json"));
// yr3m-89e9
