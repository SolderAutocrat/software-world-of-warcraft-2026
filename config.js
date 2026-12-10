// software-world-of-warcraft-2026 — state dump (qrvv-53b7fd)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[qrvv-53b7fd]", list.join(", ")));
// bvah-1ac6
