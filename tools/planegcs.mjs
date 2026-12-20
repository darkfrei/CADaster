import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
const req = createRequire(process.cwd() + '/x.js');
const lib = await import(pathToFileURL(req.resolve('@salusoft89/planegcs')).href);
const mod = await lib.init_planegcs_module();
const d = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const fixed = new Set(d.rules.filter(r => r[0] === 'fix').map(r => r[1]));
const ts = []; let status, out;
for (let k = 0; k < d.rep; k++) {
  const w = new lib.GcsWrapper(new mod.GcsSystem());
  const a = d.p.map((q, i) => ({ id: 'p' + i, type: 'point', x: q[0], y: q[1], fixed: fixed.has(i) }));
  let c = 0;
  for (const r of d.rules) {
    const id = 'r' + c++; const P = i => 'p' + i;
    if (r[0] === 'level') a.push({ id, type: 'horizontal_pp', p1_id: P(r[1]), p2_id: P(r[2]) });
    if (r[0] === 'plumb') a.push({ id, type: 'vertical_pp', p1_id: P(r[1]), p2_id: P(r[2]) });
    if (r[0] === 'dist') a.push({ id, type: 'p2p_distance', p1_id: P(r[1]), p2_id: P(r[2]), distance: r[3] });
    if (r[0] === 'angle') a.push({ id, type: 'l2l_angle_pppp', l1p1_id: P(r[1]), l1p2_id: P(r[2]), l2p1_id: P(r[3]), l2p2_id: P(r[4]), angle: r[5] });
    if (r[0] === 'square') a.push({ id, type: 'perpendicular_pppp', l1p1_id: P(r[1]), l1p2_id: P(r[2]), l2p1_id: P(r[3]), l2p2_id: P(r[4]) });
  }
  w.push_primitives_and_params(a);
  const t = performance.now(); status = w.solve(); ts.push(performance.now() - t);
  w.apply_solution();
  out = w.sketch_index.get_primitives().filter(x => x.type === 'point').map(x => [x.x, x.y]);
  if (ts[ts.length - 1] > 5000) break;
}
ts.sort((x, y) => x - y);
console.log(JSON.stringify({ ok: status === 0, ms: ts[ts.length >> 1], p: out, status: String(status) }));
