"""Yearly (and early monthly) time paths across seeds, with 95% CIs, and ASCII sparkline charts."""
import sys, statistics as st
sys.path.insert(0, __import__('os').path.dirname(__file__))
from analyse import load, by_seed, ci

def series(seeds, key_fn, buckets):
    out = []
    for (a, b) in buckets:
        vals = []
        for s, rows in seeds.items():
            w = [x for x in rows if a < int(x['tick']) <= b]
            if w: vals.append(key_fn(w))
        out.append(ci(vals))
    return out

hunger = lambda w: 100*sum(int(x['unmet']) for x in w)/sum(int(x['need']) for x in w)
unemp = lambda w: 100*sum(int(x['labour_unemployed']) for x in w)/sum(int(x['labour_supplied']) for x in w)
wage = lambda w: st.mean(float(x['wage_p50']) for x in w)
price = lambda w: st.mean(float(x['price_p50']) for x in w)
gini = lambda w: st.mean(float(x['hh_money_gini']) for x in w)
stranded = lambda w: 100*sum(int(x['capital_state']) for x in w)/sum(int(x['capital']) for x in w)
alarm = lambda w: 100*st.mean(float(x['alarm_share']) for x in w)
bakeries = lambda w: st.mean(float(x['bakeries']) for x in w)
mstate = lambda w: 100*st.mean(int(x['money_state'])/(int(x['issued'])-int(x['destroyed'])) for x in w)
elders = lambda w: st.mean(int(x['elders'])/int(x['persons'])*100 for x in w)
persons = lambda w: st.mean(float(x['persons']) for x in w)
noworker = lambda w: 100*sum(int(x['unmet_noworker']) for x in w)/max(1,sum(int(x['need_noworker']) for x in w))

def spark(vals, lo=None, hi=None):
    bars = ' .:-=+*#%@'
    lo = min(vals) if lo is None else lo; hi = max(vals) if hi is None else hi
    return ''.join(bars[min(9, int((v-lo)/(hi-lo+1e-9)*9.999))] for v in vals)

if __name__ == '__main__':
    mode = sys.argv[1]
    files = sys.argv[2:]
    for f in files:
        seeds = by_seed(load(f))
        lab = next(iter(seeds.values()))[0]['label']
        if mode == 'monthly':
            buckets = [(30*i, 30*(i+1)) for i in range(36)]
        else:
            buckets = [(360*i, 360*(i+1)) for i in range(30)]
        print(f"## {lab} ({mode})")
        for name, fn in [('hunger%', hunger), ('unemp%', unemp), ('wage_p50', wage), ('price_p50', price), ('gini', gini),
                         ('stranded%', stranded), ('alarm%', alarm), ('bakeries', bakeries), ('state_money%', mstate),
                         ('elders%', elders), ('persons', persons), ('hunger_noworker%', noworker)]:
            s = series(seeds, fn, buckets)
            means = [m for m, _, _ in s]
            print(f"{name:17s} {spark(means)}  " + ' '.join(f"{m:.3g}" for m in means))
            print(f"{'  ci half-width':17s} " + ' '.join(f"{(h-l)/2:.2g}" for _, l, h in s))
