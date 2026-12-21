// Reads DevTools performance traces of recorded runs (README.md, "Recorded runs") and counts the
// frames that the compositor dropped or presented late:
//   node prototypes/library-3d/frames.mjs TRACE.json.gz...
// A frame counts from the PipelineReporter events of the trace: each event is one frame of the
// compositor with its state (presented, partly presented, dropped, or no update). The trace also
// gives the time between the presented frames.

import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

for (const file of process.argv.slice(2)) {
  let raw = readFileSync(file);
  if (file.endsWith('.gz')) raw = gunzipSync(raw);
  const json = JSON.parse(raw.toString('utf8'));
  const events = Array.isArray(json) ? json : json.traceEvents;
  // One compositor frame can have more than one reporter (a main frame and a forked one). A frame
  // counts as dropped if one of its reporters dropped it.
  // The run lies between the marks 'run-start' and 'run-end' (src/main.js); without them, the
  // whole trace counts.
  const mark = (name) => events.find((e) => e.name === name && e.cat?.includes('user_timing'))?.ts;
  const t0 = mark('run-start') ?? -Infinity, t1 = mark('run-end') ?? Infinity;
  const bySeq = new Map();
  for (const e of events) {
    if (e.name !== 'PipelineReporter' || e.ph !== 'b' || e.ts < t0 || e.ts > t1) continue;
    const r = e.args?.frame_reporter ?? e.args?.chrome_frame_reporter;
    if (!r) continue;
    const f = bySeq.get(r.frame_sequence) ?? { ts: e.ts, states: new Set() };
    f.states.add(r.state);
    f.ts = Math.min(f.ts, e.ts);
    bySeq.set(r.frame_sequence, f);
  }
  const states = {};
  const presented = [];
  for (const f of bySeq.values()) {
    const st = f.states.has('STATE_DROPPED') ? 'dropped' : f.states.has('STATE_PRESENTED_ALL') || f.states.has('STATE_PRESENTED_PARTIAL') ? 'presented' : 'no update';
    states[st] = (states[st] ?? 0) + 1;
    if (st === 'presented') presented.push(f.ts);
  }
  presented.sort((a, b) => a - b);
  const gaps = presented.slice(1).map((t, i) => (t - presented[i]) / 1000);
  const sorted = [...gaps].sort((a, b) => a - b);
  const median = sorted[Math.floor(sorted.length / 2)] ?? 0;
  const late = gaps.filter((g) => g > median * 1.5).length;
  console.log(JSON.stringify({
    file: file.split('/').pop(),
    frames: presented.length,
    states,
    medianMs: +median.toFixed(2),
    maxMs: +(sorted.at(-1) ?? 0).toFixed(2),
    late,
    lateAt: gaps.map((g, i) => [g, i]).filter(([g]) => g > median * 1.5).map(([g, i]) => [+((presented[i] - (Number.isFinite(t0) ? t0 : presented[0])) / 1e6).toFixed(2), +g.toFixed(1)]).slice(0, 10),
    run: Number.isFinite(t0) && Number.isFinite(t1),
  }));
}
