import json, sys, copy
src = json.load(open(__import__('os').path.join(__import__('os').path.dirname(__file__), '../../../examples/varied-village.json')))
m = copy.deepcopy(src)
m['name'] = 'flagship village'
m['version'] = 1
m['absent'] = ['ExternalSector']

def I(v): return {'Integer': v}
def B(lo, hi): return {'Between': {'low': lo, 'high': hi}}
def prop(name, lo, hi, default, mutable=True):
    return {'name': name, 'value_type': {'Integer': {'min': lo, 'max': hi}}, 'optional': False,
            'default': default, 'unit': None, 'mutable': mutable}

types = {t['name']: t for t in m['entity_types']}
hh = types['household']
def setprop(t, name, **kw):
    for p in t['properties']:
        if p['name'] == name: p.update(kw); return
    raise KeyError(name)
# Newcomers (households founded by young adults) get heterogeneous, not degenerate, starting values.
setprop(hh, 'wage', default=B(60, 90))
setprop(hh, 'reserve_own', default=B(0, 3))
hh['properties'] += [
    prop('shortfall_expected', 0, None, I(0)),   # hundredths of a loaf per day
    prop('shortfall_carry', 0, None, I(0)),
    prop('alarm_speed', 0, 100, B(5, 30)),
]
setprop(types['bakery'], 'price', default=B(120, 180))

# Modules: varied village + adaptive expectations of one's own shortfall.
m['modules'].append({'id': 'adaptive_expectations', 'version': 1, 'parameters': [
    ['agent', {'String': 'household'}], ['observed', {'String': 'unmet'}],
    ['expected', {'String': 'shortfall_expected'}], ['carry', {'String': 'shortfall_carry'}],
    ['speed', {'String': 'alarm_speed'}]]})

# Initial groups.
init = {g['entity_type']: g for g in m['initial'] if g['entity_type'] in ('household', 'bakery', 'person')}
g = init['household']
vals = dict((k, v) for k, v in g['values'])
vals['wage'] = B(60, 90)
vals['reserve_own'] = B(0, 3)
vals['alarm_speed'] = B(5, 30)
vals['shortfall_expected'] = I(0)
vals['shortfall_carry'] = I(0)
g['values'] = [[k, v] for k, v in vals.items()]
b = init['bakery']
bv = dict((k, v) for k, v in b['values'])
bv['price'] = B(120, 180)
b['values'] = [[k, v] for k, v in bv.items()]
p = init['person']
pv = dict((k, v) for k, v in p['values'])
pv['born'] = B(-23400, -7200)   # adults aged 20 to 65 at the start, uniformly
p['values'] = [[k, v] for k, v in pv.items()]
# An approximately stationary age pyramid for these life-table rates: per 1000 working-age adults,
# about 510 children and 330 people over 65 (person-years 19.8 : 38.8 : 12.8).
m['initial'].append({'entity_type': 'person', 'count': 510, 'values': [
    ['born', B(-7199, 0)],
    ['home', {'Spread': {'entity_type': 'household', 'first': 0, 'over': 1000}}]], 'stocks': []})
m['initial'].append({'entity_type': 'person', 'count': 330, 'values': [
    ['born', B(-30600, -23401)],
    ['home', {'Spread': {'entity_type': 'household', 'first': 500, 'over': 500}}]], 'stocks': []})
# Productivity 0.75 loaves an hour (4 hours make 3 loaves), so the stationary population can be fed
# at full employment: 0.543 x 8 h x 0.75 = 3.26 loaves a person against an average need of 2.54.
for mod in m['modules']:
    if mod['id'] == 'recipe':
        mod['parameters'] = [[k, (I(4) if k == 'labour_per_batch' else I(3) if k == 'good_per_batch' else v)] for k, v in mod['parameters']]
# Fertility near replacement: 0.96 survive to 20, ~40.4 expected years in 20-65, so 1/38.8 = 2.58%.
for grp in m['initial']:
    if grp['entity_type'] == 'ages':
        d = dict(grp['values'])
        if d['from'] == I(20):
            d['births'] = I(2600)
        grp['values'] = [[k, v] for k, v in d.items()]

def rule(id_, name, desc, phase, prio, etype, when, then, active=True):
    return {'id': id_, 'name': name, 'description': desc, 'active': active, 'phase': phase,
            'priority': prio, 'policy': 'priority', 'entity_type': etype,
            'when': dict(zip(('property', 'compare', 'value'), when)),
            'then': dict(zip(('property', 'action', 'value'), then))}
m['rules'] = [
    rule('alarm', 'Alarm hoarding', 'A household that expects to go short by a loaf a day or more keeps a reserve of 6.',
         'information', 1, 'household', ('shortfall_expected', '>=', 100), ('reserve_own', 'at_least', 6)),
    rule('calm', 'Calm down', 'A household that expects to go short by less than a quarter loaf a day keeps a reserve of at most 3.',
         'information', 0, 'household', ('shortfall_expected', '<', 25), ('reserve_own', 'at_most', 3)),
]
mode = sys.argv[1]
if mode != 'base':
    kind, val = mode.split('=')
    if kind == 'minwage':
        m['name'] = f'flagship village, minimum wage {val}'
        m['rules'].append(rule('minimum-wage', 'Minimum wage', f'No household asks less than {val} an hour.',
            'policy', 0, 'household', ('wage', '<', int(val)), ('wage', 'set', int(val))))
    elif kind == 'nohoard':
        m['name'] = 'flagship village, no alarm hoarding'
        for r in m['rules']: r['active'] = False
json.dump(m, open(sys.argv[2], 'w'), indent=2)
