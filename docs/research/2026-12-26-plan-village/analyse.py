"""Year-30 summary of results/base.csv and results/plan.csv (mean, sd, min, max over seeds).

usage: python3 analyse.py [results/base.csv results/plan.csv]
"""
import csv, math, os, statistics, sys

here = os.path.dirname(os.path.abspath(__file__))
files = sys.argv[1:] or [os.path.join(here, 'results', n) for n in ('base.csv', 'plan.csv')]
rows = {}
for f in files:
    for r in csv.DictReader(open(f)):
        rows.setdefault(r['label'], []).append(r)

def last(rs):
    end = max(int(r['tick']) for r in rs)
    return [r for r in rs if int(r['tick']) == end]

measures = [
    ('top-10% share of household money', lambda r: float(r['hh_money_top10'])),
    ('household money Gini', lambda r: float(r['hh_money_gini'])),
    ('hunger: unmet / need', lambda r: float(r['unmet']) / float(r['need'])),
    ('hungry household-days / household-days', lambda r: float(r['hungry_hh_days']) / (float(r['households']) * 360)),
    ('output: bread made per day', lambda r: float(r['bread_made']) / 360),
    ('unemployment: unsold hours / supplied', lambda r: float(r['labour_unemployed']) / float(r['labour_supplied'])),
    ('bakeries', lambda r: float(r['bakeries'])),
    ('median wage', lambda r: float(r['wage_p50'])),
    ('median price', lambda r: float(r['price_p50'])),
    ('households', lambda r: float(r['households'])),
]
labels = list(rows)
print('year 30 (the last 360 days), mean (sd) [min, max] over seeds')
for name, f in measures:
    cells = []
    for label in labels:
        v = [f(r) for r in last(rows[label])]
        cells.append(f'{label}: {statistics.mean(v):.4g} ({statistics.stdev(v):.2g}) [{min(v):.4g}, {max(v):.4g}] n={len(v)}')
    print(f'{name:42s} ' + ' | '.join(cells))
for label in labels:
    worst = max(abs(float(r['money_check'])) + abs(float(r['bread_resid'])) + abs(float(r['capital_resid'])) for r in rows[label])
    print(f'{label}: largest accounting residual over every window and seed: {worst}')
