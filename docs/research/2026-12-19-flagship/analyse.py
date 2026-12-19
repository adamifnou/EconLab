"""Summarise flagship probe CSVs: period means per seed, cross-seed CIs, paired differences vs base."""
import csv, gzip, math, sys, statistics as st, os
from collections import defaultdict

T975 = {n-1: t for n, t in zip(range(2, 32), [12.706,4.303,3.182,2.776,2.571,2.447,2.365,2.306,2.262,2.228,2.201,2.179,2.160,2.145,2.131,2.120,2.110,2.101,2.093,2.086,2.080,2.074,2.069,2.064,2.060,2.056,2.052,2.048,2.045,2.042])}
def ci(xs):
    xs = [x for x in xs if x == x]
    n = len(xs)
    if n < 2: return (float('nan'),)*3
    m = st.mean(xs); s = st.stdev(xs)
    t = T975.get(n-1, 1.96 + 2.4/(n-1))
    h = t*s/math.sqrt(n)
    return m, m-h, m+h

def load(path):
    op = gzip.open if path.endswith('.gz') else open
    with op(path, 'rt') as f:
        return list(csv.DictReader(f))

PERIODS = [(0,1),(1,5),(5,10),(10,20),(20,30),(10,30)]

def period_stats(rows, a, b):
    w = [x for x in rows if a*360 < int(x['tick']) <= b*360]
    if not w: return None
    S = lambda k: sum(float(x[k]) for x in w)
    M = lambda k: st.mean(float(x[k]) for x in w)
    nw = S('need_noworker'); wk = S('need') - nw
    return {
        'hunger': 100*S('unmet')/S('need'),
        'hunger_worker_hh': 100*(S('unmet')-S('unmet_noworker'))/wk if wk else float('nan'),
        'hunger_noworker_hh': 100*S('unmet_noworker')/nw if nw else float('nan'),
        'unemployment': 100*S('labour_unemployed')/S('labour_supplied'),
        'wage_p50': M('wage_p50'), 'price_p50': M('price_p50'),
        'price_cv': st.mean(float(x['price_sd'])/float(x['price_mean']) for x in w if float(x['price_mean'])>0),
        'gini': M('hh_money_gini'), 'top10': 100*M('hh_money_top10'), 'bottom50': 100*M('hh_money_bottom50'),
        'bakeries': M('bakeries'), 'capital_active': M('capital')-M('capital_state'),
        'capital_stranded_pct': 100*S('capital_state')/S('capital'),
        'money_state_pct': 100*S('money_state')/(S('issued')-S('destroyed')),
        'money_bakery_pct': 100*S('money_bakery')/(S('issued')-S('destroyed')),
        'alarm': 100*M('alarm_share'), 'persons': M('persons'), 'noworker_hh_pct': 100*S('hh_noworker')/S('households'),
        'foundings_py': S('foundings')/(b-a), 'closures_py': S('closures')/(b-a),
        'bread_per_person_day': S('bread_eaten')/S('persons')/30,  # rows are 30-day windows; persons is a stock
        'money_stock': M('issued')-M('destroyed'),
        'velocity': S('sales_revenue')/(M('issued')-M('destroyed'))/((b-a)*360),
    }

def by_seed(rows):
    d = defaultdict(list)
    for x in rows: d[int(x['seed'])].append(x)
    full = max(len(v) for v in d.values())
    return {k: v for k, v in d.items() if len(v) == full}  # drop an unfinished seed

if __name__ == '__main__':
    files = sys.argv[1:]
    data = {}
    for f in files:
        rows = load(f)
        data[rows[0]['label']] = by_seed(rows)
    keys = list(period_stats(next(iter(data['base'].values())), 0, 1).keys())
    stats = {lab: {p: {s: period_stats(r, *p) for s, r in seeds.items()} for p in PERIODS} for lab, seeds in data.items()}
    for p in PERIODS:
        print(f"\n=== years {p[0]}-{p[1]} : mean [95% CI] over seeds ===")
        for k in keys:
            line = f"{k:22s}"
            for lab in data:
                m, lo, hi = ci([v[k] for v in stats[lab][p].values()])
                line += f" | {lab}: {m:.3g} [{lo:.3g},{hi:.3g}]"
            print(line)
    print("\n=== paired differences vs base, years 10-30 ===")
    for lab in data:
        if lab == 'base': continue
        for k in ['hunger','hunger_worker_hh','hunger_noworker_hh','unemployment','wage_p50','price_p50','gini','top10','bakeries','capital_active','capital_stranded_pct','money_state_pct','alarm','velocity']:
            diffs = [stats[lab][(10,30)][s][k] - stats['base'][(10,30)][s][k] for s in stats['base'][(10,30)] if s in stats[lab][(10,30)]]
            m, lo, hi = ci(diffs)
            print(f"{lab:10s} {k:22s} {m:+.3g} [{lo:+.3g},{hi:+.3g}] n={len(diffs)}")
    # Conservation.
    bad = 0
    for lab, seeds in data.items():
        for s, rows in seeds.items():
            for x in rows:
                if int(x['money_check']) or int(x['bread_resid']) or int(x['capital_resid']): bad += 1
    print("\nrows violating money, bread or capital conservation:", bad, "of", sum(len(r) for s in data.values() for r in s.values()))
