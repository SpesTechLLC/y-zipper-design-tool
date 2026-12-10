import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile, readdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const directory = resolve(process.argv[2] ?? "examples/models");
const cli = process.env.SOLIDCRAFT_CLI || "solidcraft-cli";
const models = JSON.parse(await readFile(join(directory, "verification.json"), "utf8"));
const run = (args, input) => JSON.parse(execFileSync(cli, args, {
  input, encoding: "utf8", windowsHide: true, maxBuffer: 8 * 1024 * 1024,
}));
const near = (a, b, tolerance) => assert(Math.abs(a - b) <= tolerance, `${a} ≠ ${b} (tol ${tolerance})`);

function verifyStl(bytes) {
  const triangles = bytes.readUInt32LE(80);
  assert.equal(bytes.length, 84 + 50 * triangles, "Expected a binary STL");
  const edges = new Map();
  function vertex(offset) {
    return [0, 4, 8].map((n) => Math.round(bytes.readFloatLE(offset + n) * 1e4)).join(",");
  }
  for (let i = 0; i < triangles; i++) {
    const offset = 96 + 50 * i;
    const points = [vertex(offset), vertex(offset + 12), vertex(offset + 24)];
    assert.equal(new Set(points).size, 3, "Degenerate STL triangle");
    for (let corner = 0; corner < 3; corner++) {
      const a = points[corner];
      const b = points[(corner + 1) % 3];
      const key = a < b ? a + "|" + b : b + "|" + a;
      const state = edges.get(key) ?? { count: 0, orientation: 0 };
      state.count += 1;
      state.orientation += a < b ? 1 : -1;
      edges.set(key, state);
    }
  }
  assert([...edges.values()].every(({ count, orientation }) => count === 2 && orientation === 0),
    "STL has a boundary, a non-manifold edge, or inconsistent facet orientation");
  return { triangles, manifold_edges: edges.size, weld_mm: 0.0001 };
}

const report = { step: {}, mesh: {} };
for (const [name, { response }] of Object.entries(models)) {
  const reloaded = run(["eval", join(directory, name + ".step")]);
  const { bodies, total } = response.measurement;
  assert.equal(reloaded.body_count, bodies.length);
  assert(reloaded.bodies.every(({ closed }) => closed));
  near(reloaded.total.volume_mm3, total.volume_mm3, 0.001);
  const compare = (a, b) => {
    for (const [side, fn] of [["min", Math.min], ["max", Math.max]]) {
      for (let axis = 0; axis < 3; axis++) {
        near(fn(...a.map(({ bbox }) => bbox[side][axis])), fn(...b.map(({ bbox }) => bbox[side][axis])), 0.005);
      }
    }
  };
  compare(bodies, reloaded.bodies);
  report.step[name] = { bodies: bodies.length, volume_mm3: reloaded.total.volume_mm3, closed: true };
}

for (const name of (await readdir(directory)).filter((file) => /\.(stl|3mf)$/i.test(file))) {
  const [insert, measurement] = run(["run", "-", "--results", "--param-check", "strict"], JSON.stringify([
    { command: "file.insert_mesh", params: { path: join(directory, name), origin: false } },
    { command: "inspect.measure", params: {} },
  ]));
  assert(insert.created_bodies.length > 0);
  assert(measurement.bodies.every(({ bbox }) => bbox.min.every(Number.isFinite) && bbox.max.every(Number.isFinite)));
  if (/^(fit|clearance|bridge|split|slider|joint)(-|\.)/.test(name)) {
    for (const { bbox } of measurement.bodies) {
      assert(bbox.min.every((value) => value >= -0.001), `${name}: below build plate: ${JSON.stringify(bbox)}`);
      assert(bbox.max.every((value) => value <= 256.001), `${name}: exceeds build plate: ${JSON.stringify(bbox)}`);
    }
  }
  const stl = name.endsWith(".stl") ? verifyStl(await readFile(join(directory, name))) : null;
  report.mesh[name] = { imported_meshes: insert.created_bodies.length, ...(stl ?? {}) };
}
await writeFile(join(directory, "roundtrip.json"), JSON.stringify(report, null, 2) + "\n", { flag: "wx" });
console.log(`Round trips passed: ${Object.keys(report.step).length} STEP, ${Object.keys(report.mesh).length} STL/3MF files.`);
