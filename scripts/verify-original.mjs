import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [artifact, source] = process.argv.slice(2);
assert(artifact && source, "Usage: node scripts/verify-original.mjs PACKAGE.zip AUTHOR.3mf");
const scratch = mkdtempSync(join(tmpdir(), "yzipper-original-"));
const packagePath = resolve(artifact);
const sourcePath = resolve(source);
const plugins = join(scratch, "plugins");

function run(name, commands, args = [], expectedStatus = 0) {
  const script = join(scratch, `${name}.json`);
  const report = join(scratch, `${name}-results.json`);
  writeFileSync(script, JSON.stringify({ commands }));
  const result = spawnSync("solidcraft-cli", [
    "--plugins-dir", plugins, "run", script, "--quiet", "--results", "--json-out", report, ...args,
  ], { encoding: "utf8", timeout: 90_000 });
  assert.ifError(result.error);
  assert.equal(result.status, expectedStatus, result.stderr);
  return JSON.parse(readFileSync(report, "utf8"));
}

try {
  run("install", [{ command: "plugin.install", params: { path: packagePath } }]);
  for (const [name, options, number, length] of [
    ["original", {}, 3, 224.18],
    ["short", { length_mm: 95 }, 3, 94.82],
    ["long", { length_mm: 247.7 }, 3, 247.7],
    ["slider", { plate: "slider" }, 10],
  ]) {
    const output = join(scratch, `${name}.sc`);
    const [result] = run(name, [{
      command: "file.import",
      params: { path: sourcePath, format: "y-zipper-original.generate", options },
    }], ["--save", output]);
    assert.equal(result.errors, 0);
    assert.equal(result.bodies, number);
    const details = result.loss_report.details;
    assert.equal(details.parts.length, number);
    if (length) {
      assert.equal(details.pitch_mm, 3.92);
      assert(Math.abs(details.length_mm - length) < 0.001);
    } else {
      assert.deepEqual(details.parts.map(part => part.group), [
        ...Array(5).fill("Separator"), ...Array(5).fill("Converger"),
      ]);
    }
    const reopened = spawnSync("solidcraft-cli", ["run", "--in", output, "--quiet"], {
      encoding: "utf8", timeout: 30_000,
    });
    assert.ifError(reopened.error);
    assert.equal(reopened.status, 0, reopened.stderr);
    console.log(`Verified ${name} and reopened its SolidCraft design.`);
  }
  const invalidSource = join(scratch, "invalid.3mf");
  writeFileSync(invalidSource, "not a ZIP archive");
  const failure = run("reject", [{
    command: "file.import", params: { path: invalidSource, format: "y-zipper-original.generate", options: {} },
  }], [], 1);
  assert.match(JSON.stringify(failure.error), /Open source 3MF/);
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
