import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { copyFile, mkdtemp, mkdir, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";

const [archiveArg, sampleArg, sampleType] = process.argv.slice(2);
assert(archiveArg, "Usage: node scripts/verify-mcp.mjs ZIP [sample-output] [--fittings]");
const archive = await realpath(archiveArg);
const scratchRoot = await realpath(process.env.YZIPPER_TEST_TMP || tmpdir());
const scratch = await mkdtemp(join(scratchRoot, "yzipper-mcp-"));
if (sampleArg) await mkdir(sampleArg, { recursive: true });
const samples = sampleArg ? await realpath(sampleArg) : null;

const child = spawn(process.env.SOLIDCRAFT_CLI || "solidcraft-cli", [
  "--plugins-dir", join(scratch, "plugins"),
  "mcp", "--headless", "--structured", "--param-check", "strict",
  "--require-allow-path", "--allow-path", scratch, "--allow-path", resolve(archive, ".."),
  ...(samples ? ["--allow-path", samples] : []),
], {
  stdio: ["pipe", "pipe", "inherit"],
  env: { ...process.env, SOLIDCRAFT_SETTINGS_DIR: join(scratch, "settings") },
  windowsHide: true,
});

let requestId = 0;
const replies = new Map();
createInterface({ input: child.stdout }).on("line", (line) => {
  const message = JSON.parse(line);
  replies.get(message.id)?.(message);
});
const exited = new Promise((resolveExit) => child.once("close", resolveExit));
child.on("error", (error) => console.error(error.message));

async function rpc(method, params) {
  const id = ++requestId;
  const deadline = AbortSignal.timeout(120_000);
  const response = new Promise((resolveReply, reject) => {
    replies.set(id, resolveReply);
    deadline.addEventListener("abort", () => reject(new Error(`Timed out: ${method}`)), { once: true });
  });
  try {
    child.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
    const value = await response;
    assert(!value.error, JSON.stringify(value.error));
    return value.result;
  } finally {
    replies.delete(id);
  }
}

async function tool(name, args = {}, fail = null) {
  const result = await rpc("tools/call", { name, arguments: args });
  if (fail) {
    assert.equal(result.isError, true, JSON.stringify(result));
    assert.match(JSON.stringify(result), fail);
    return result;
  }
  assert(!result.isError, `${name}: ${JSON.stringify(result)}`);
  const reply = result.structuredContent?.result ?? JSON.parse(result.content[0].text);
  return name === "call_command" ? reply : reply.result ?? reply;
}

const command = (id, params = {}, fail) => tool("call_command", { id, params }, fail);
const zipper = (entry, params = {}, fail) => tool(`y-zipper.${entry}`, params, fail);
const modelId = "YZ-001";
const native = join(scratch, "persistence.sc");

async function install() {
  await rpc("initialize", {
    protocolVersion: "2025-06-18", capabilities: {},
    clientInfo: { name: "yzipper-integration", version: "0.2.0" },
  });
  child.stdin.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n");
  const { approval, archive: digest } = await command("plugin.install", { path: archive, dry_run: true });
  assert(approval && digest, "missing package hashes");
  await command("plugin.install", { path: archive, approval, archive: digest });
  const { tools } = await rpc("tools/list");
  const entries = tools.filter(({ name }) => name.startsWith("y-zipper."));
  assert.equal(entries.length, 12);
  assert.equal(entries.find(({ name }) => name === "y-zipper.generate").inputSchema.properties.length_mm.unit, "mm");
  assert.equal(entries.find(({ name }) => name === "y-zipper.validate").plugin.effect, "read");
  return approval;
}

async function lifecycle(approval) {
  assert.equal((await zipper("describe")).version, "0.2.0");
  assert.equal((await zipper("validate", { length_mm: 300, width_mm: 30 })).plan.tooth_count, 37);
  assert.equal((await command("inspect.measure")).body_count, 0);
  await command("solid.box", { name: "Unrelated feature", body_name: "Unrelated", corner: [-30, 0, 0], length: 8, width: 4, height: 2 });
  const generated = await zipper("generate", { length_mm: 100 });
  assert.equal(generated.model.id, modelId);
  assert.equal(generated.interference.count, 0);
  assert.equal(generated.measurement.body_count, 3);
  assert.equal(generated.measurement.bodies[0].bbox.max[0], 100);

  const token = (await zipper("inspect", { model_id: modelId })).design_token;
  const guarded = (expected_design, params, fail) => command("y-zipper.regenerate",
    { approval, expected_design, params: { model_id: modelId, ...params } }, fail);
  await guarded(token, { width_mm: 30 });
  assert.equal((await zipper("inspect", { model_id: modelId })).model.design.width_mm, 30);
  await guarded(token, { width_mm: 29 }, /stale|revision/i);
  await command("edit.undo");
  assert.equal((await zipper("inspect", { model_id: modelId })).model.design.width_mm, 22);
  await command("edit.redo");
  assert.equal((await zipper("inspect", { model_id: modelId })).model.design.width_mm, 30);

  await zipper("regenerate", { model_id: modelId, width_mm: 8, tooth_depth_mm: 9 }, /width_mm|geometry/i);
  assert.equal((await zipper("inspect", { model_id: modelId })).model.design.width_mm, 30);
  await command("file.save", { path: native });
  await command("doc.open", { path: native });
  assert.equal((await zipper("list-models")).models[0].id, modelId);

  const target = "YZ-001 V1 P1 A";
  const original = (await command("inspect.measure", { bodies: [target] })).total.volume_mm3;
  await command("solid.box", { name: "Native join", operation: "join", targets: [target],
    corner: [40, -1, 7], length: 2, width: 2, height: 4 });
  const edited = (await command("inspect.measure", { bodies: [target] })).total.volume_mm3;
  assert(edited > original);
  await zipper("regenerate", { model_id: modelId, length_mm: 110 }, /edited outside|depend/i);
  assert.equal((await command("inspect.measure", { bodies: [target] })).total.volume_mm3, edited);
  await command("edit.undo");
  assert.equal((await zipper("remove", { model_id: modelId })).removed, modelId);
  const remaining = await command("inspect.measure");
  assert.equal(remaining.body_count, 1);
  assert.equal(remaining.bodies[0].name, "Unrelated");
  assert.equal(remaining.total.volume_mm3, 64);
  console.log("MCP passed: discovery, generation, validation, revision guard, undo/redo, save/reopen, downstream join, rollback, removal.");
}

const checks = [
  ["straight-100", "generate", { length_mm: 100 }, 3],
  ["straight-300", "generate", { length_mm: 300, width_mm: 30 }, 3],
  ["arc-150-r90", "generate", { path: "arc", arc_radius_mm: 150, bend_angle_deg: 90 }, 3],
  ["arc-right", "generate", { path: "arc", arc_radius_mm: 70, bend_angle_deg: -45 }, 3],
  ["fit-coupon", "generate-test-piece", { kind: "fit" }, 3],
  ["clearance-coupons", "generate-test-piece", { kind: "clearance" }, 12],
  ["bridge-coupons", "generate-test-piece", { kind: "bridge" }, 9],
  ["split-420", "generate", { mode: "flat", length_mm: 420, split: true }, 6],
];

async function exportSamples() {
  const summary = {};
  for (const [name, entry, input, count] of checks) {
    await command("file.new");
    const start = performance.now();
    const response = await zipper(entry, input);
    const elapsed_ms = Math.round(performance.now() - start);
    assert.equal(response.measurement.body_count, count);
    assert(response.measurement.bodies.every(({ closed }) => closed));
    assert(!response.interference || response.interference.count === 0);
    summary[name] = { input, entry, elapsed_ms, response };
    await command("file.save", { path: join(samples, name + ".sc") });
    await command("file.export", { path: join(samples, name + ".step") });
    // Each flat group is an independent print layout.
    const groups = new Map();
    for (const strip of response.model.strips) {
      const key = `${strip.variant}-${strip.plate}`;
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push(strip.body);
    }
    for (const [group, bodies] of groups) {
      const suffix = groups.size === 1 ? "" : "-" + group;
      const selected = response.measurement.bodies.filter(({ name: bodyName }) => bodies.includes(bodyName));
      const minY = Math.min(...selected.map(({ bbox }) => bbox.min[1]));
      const shiftToPlate = response.model.design.mode === "flat" && Math.abs(minY - 4) > 1e-6;
      if (shiftToPlate) {
        await command("solid.move", { bodies, translate: [0, 4 - minY, 0], name: "Centre this build plate" });
      }
      await command("file.export", { path: join(samples, name + suffix + ".stl"), bodies });
      if (shiftToPlate) await command("edit.undo");
      if (name === "fit-coupon") {
        await command("file.export", { path: join(samples, name + ".3mf"), bodies });
      }
    }
    console.log(`${name}: ${count} bodies, ${elapsed_ms} ms`);
  }
  await writeFile(join(samples, "verification.json"), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
}

async function additionalRollback() {
  await command("file.new");
  const crescent = await zipper("generate", { path: "arc", arc_radius_mm: 60, bend_angle_deg: -45, pitch_mm: 12 });
  const id = crescent.model.id;
  const curve = await zipper("regenerate", { model_id: id, bend_angle_deg: -50 });
  assert.equal(curve.model.id, id);
  assert.equal(curve.interference.count, 0);
  assert.equal(curve.measurement.body_count, 3);
  await command("file.new");
  const assembled = await zipper("generate", { length_mm: 32 });
  const strip = assembled.model.strips[0];
  await command("solid.extrude", {
    sketch: strip.feature_ids[0], distance: "1 mm", start_offset: "15 mm",
    operation: "new", body_name: "Downstream linked solid", name: "Linked extrusion",
  });
  const before = await command("inspect.measure");
  assert.equal(before.body_count, 4);
  await zipper("regenerate", { model_id: assembled.model.id, width_mm: 30 }, /depend/i);
  const after = await command("inspect.measure");
  assert.equal(after.body_count, 4);
  assert.equal(after.total.volume_mm3, before.total.volume_mm3);
  assert(after.bodies.some(({name}) => name === "Downstream linked solid"));
  assert.equal((await zipper("inspect", { model_id: assembled.model.id })).model.design.width_mm, 22);
  console.log("Additional MCP passed: arc regeneration and rollback after attempted deletion of a dependent feature.");
}

async function verifyFittings() {
  const legacy = join(scratch, "legacy.sc");
  await copyFile(new URL("../examples/models/straight-100.sc", import.meta.url), legacy);
  await command("doc.open", { path: legacy });
  const registry = await zipper("list-models");
  assert.equal(registry.models[0].plugin_version, "0.1.0");
  assert.equal(registry.models[0].id, modelId);
  assert.deepEqual(registry.fittings, []);
  assert.equal((await command("storage.get", { plugin: "y-zipper" })).format, 1);

  const validation = await zipper("validate-fitting", { kind: "slider", model_id: modelId });
  assert.equal(validation.plan.section.width_mm, 22);
  assert.equal((await command("inspect.measure")).body_count, 3);
  await zipper("generate-joint", { model_id: modelId, width_mm: 25 }, /leave section dimensions blank/i);
  const slider = await zipper("generate-slider", { model_id: modelId });
  const joint = await zipper("generate-joint", { model_id: modelId });
  assert.equal(slider.measurement.bodies[0].closed, true);
  assert.equal(joint.measurement.bodies[0].closed, true);
  assert.equal(slider.fitting.id, "YZ-F001");
  assert.equal(joint.fitting.id, "YZ-F002");
  assert.equal((await zipper("inspect", { model_id: slider.fitting.id })).fitting.source_model_id, modelId);
  assert.equal((await command("inspect.measure")).body_count, 5);

  const persisted = join(scratch, "fittings.sc");
  await command("file.save", { path: persisted });
  await command("doc.open", { path: persisted });
  assert.equal((await zipper("list-models")).fittings.length, 2);
  assert.equal((await command("storage.get", { plugin: "y-zipper" })).format, 2);
  await zipper("remove", { model_id: joint.fitting.id });
  assert.equal((await command("inspect.measure")).body_count, 4);
  await command("edit.undo");
  assert.equal((await command("inspect.measure")).body_count, 5);

  await verifySliderPassage(slider.fitting);
  await command("file.new");
  const newJoint = await zipper("generate-joint");
  await verifyJointInRods(newJoint.fitting);
  console.log("Fitting MCP passed: v0.1.0 compatibility, full-length slider clearance, joint in two rods, save/reopen and Undo.");
}

async function verifySliderPassage(fitting) {
  const gauges = [];
  const length = fitting.plan.settings.guide_length_mm;
  for (const [i, profiles] of fitting.plan.strip_envelopes_xy_mm.entries()) {
    const body = `Passage gauge ${i + 1}`;
    gauges.push(body);
    const sections = [];
    for (const [end, points] of profiles.entries()) {
      const [x, y] = fitting.print_origin_mm;
      const plane = { origin: [x, y, end * length], x_dir: [1, 0, 0], y_dir: [0, 1, 0] };
      const sketch = (await command("sketch.create", { name: `${body} end ${end}`, plane })).sketch;
      await command("sketch.line", { points, closed: true, infer: false });
      await command("sketch.finish");
      sections.push({ sketch });
    }
    await command("solid.loft", { sections, operation: "new", name: body, body_name: body });
  }
  const measured = await command("inspect.measure", { bodies: gauges });
  assert.equal(measured.body_count, 3);
  assert(measured.bodies.every(({ closed }) => closed));
  await assertClear(gauges, [fitting.body], 3);
}

async function verifyJointInRods(fitting) {
  const [cx, cy] = fitting.print_origin_mm;
  await command("solid.move", {
    bodies: [fitting.body], matrix: [[0, 0, 1, 0], [1, 0, 0, -cx], [0, 1, 0, -cy]],
    name: "Orient joint along the zipper axis",
  });
  const [left, right] = fitting.plan.seat_interval_mm;
  const rods = [];
  for (const x of [left - 32, right]) {
    const response = await zipper("generate", { length_mm: 32, origin_x_mm: x });
    rods.push(...response.model.strips.map(({ body }) => body));
  }
  await assertClear(rods, [fitting.body], 6);
}

async function assertClear(bodies, against, expected) {
  const check = await command("inspect.interference", { bodies, against });
  assert.equal(check.checked, expected, JSON.stringify(check));
  assert.equal(check.count, 0, JSON.stringify(check));
  assert.equal(check.pairs_not_checked ?? 0, 0);
  assert.equal(check.unchecked?.length ?? 0, 0);
}

async function exportFittingSamples() {
  const summary = {};
  for (const name of ["slider", "joint", "slider-kit-a1", "joint-kit-a1"]) {
    await command("file.new");
    const start = performance.now();
    const slider = name.startsWith("slider");
    const kit = name.endsWith("-a1");
    let source = {};
    const entries = [];
    if (kit) {
      const stripInput = slider ? { mode: "flat", length_mm: 120 } : { mode: "flat", length_mm: 32 };
      const first = await zipper("generate", stripInput);
      entries.push({ entry: "generate", input: stripInput });
      source = { model_id: first.model.id };
      if (!slider) {
        const second = await zipper("generate", stripInput);
        await command("solid.move", {
          bodies: second.model.strips.map(({ body }) => body),
          translate: [0, 84, 0], name: "Layout second set of strips",
        });
        entries.push({ entry: "generate", input: stripInput, layout_translation_mm: [0, 84, 0] });
      }
    }
    const entry = slider ? "generate-slider" : "generate-joint";
    const result = await zipper(entry, source);
    entries.push({ entry, input: source });
    const measurement = await command("inspect.measure");
    const expected = kit ? (slider ? 4 : 7) : 1;
    assert.equal(measurement.body_count, expected);
    for (const { closed, bbox } of measurement.bodies) {
      assert(closed);
      assert(bbox.min.every((value) => value >= -1e-6));
      assert(bbox.max.every((value) => value <= 256 + 1e-6));
    }
    summary[name] = { inputs: entries, elapsed_ms: Math.round(performance.now() - start),
      response: { ...result, measurement } };
    await command("file.save", { path: join(samples, name + ".sc") });
    await command("file.export", { path: join(samples, name + ".step") });
    await command("file.export", { path: join(samples, name + ".3mf"), objects: "body" });
    if (!kit) await command("file.export", { path: join(samples, name + ".stl") });
    console.log(`${name}: ${expected} closed solids in A1 build volume`);
  }
  await writeFile(join(samples, "verification.json"), JSON.stringify(summary, null, 2) + "\n", { flag: "wx" });
}

try {
  const approval = await install();
  await lifecycle(approval);
  await additionalRollback();
  await verifyFittings();
  if (samples) {
    if (sampleType === "--fittings") await exportFittingSamples();
    else await exportSamples();
  }
} finally {
  child.stdin.end();
  const watchdog = setTimeout(() => child.kill(), 3000);
  await exited;
  clearTimeout(watchdog);
  await rm(scratch, { recursive: true, force: true });
}
