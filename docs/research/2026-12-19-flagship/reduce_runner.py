"""Reduce econlab-experiment JSON output to two small CSVs: monthly cross-seed summaries and per-seed values at the last tick."""
import json, sys, csv
src, out_summary, out_last = sys.argv[1:4]
d = json.load(open(src))
days = d['metadata']['days']
with open(out_summary, 'w', newline='') as f:
    w = csv.writer(f)
    w.writerow(['scenario', 'metric', 'tick', 'n', 'mean', 'ci95_low', 'ci95_high', 'paired_mean', 'paired_ci95_low', 'paired_ci95_high'])
    for s in d['summaries']:
        if s['tick'] % 30 and s['tick'] != 1: continue
        ci = s['ci95'] or [None, None]
        p = s['paired'] or {}
        pci = p.get('ci95') or [None, None]
        w.writerow([s['scenario'], s['metric'], s['tick'], s['n'], s['mean'], ci[0], ci[1], p.get('mean'), pci[0], pci[1]])
with open(out_last, 'w', newline='') as f:
    w = csv.writer(f)
    w.writerow(['scenario', 'seed', 'tick', 'metric', 'value'])
    for r in d['rows']:
        if r['tick'] == days:
            w.writerow([r['scenario'], r['seed'], r['tick'], r['metric'], r['value']])
print('metadata', json.dumps({k: d['metadata'][k] for k in ('engine', 'manifest_hash', 'prng', 'environment', 'days')}))
