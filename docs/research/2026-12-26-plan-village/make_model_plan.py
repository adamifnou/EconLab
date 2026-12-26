"""Writes model-plan.json: the flagship model.json plus a spending plan that random_need reads.

usage: python3 make_model_plan.py [model.json [model-plan.json]]

Added to the flagship: full-information `mean_price` (no `link`) every month at the start, the
households' `planned_spending` (alpha 9/10, price_unit 1, plan_unit 1) every month at the start,
and `random_need` reading the plan (plan_period month, plan_scale 65536 = 65536 * plan_unit, a
`fixed_plan` property, reserve 0).
"""
import copy, json, os, sys

here = os.path.dirname(os.path.abspath(__file__))
src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, 'model.json')
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(here, 'model-plan.json')
m = json.load(open(src))
m = copy.deepcopy(m)
m['name'] = 'flagship village with a spending plan'

def S(v): return {'String': v}
def I(v): return {'Integer': v}

hh = next(t for t in m['entity_types'] if t['name'] == 'household')
for name in ('mean_price', 'plan', 'fixed_plan', 'unpriced'):
    hh['properties'].append({'name': name, 'value_type': {'Integer': {'min': 0, 'max': None}},
                             'optional': False, 'default': I(0), 'unit': None, 'mutable': True})

m['modules'].append({'id': 'mean_price', 'version': 1, 'parameters': [
    ['agent', S('household')], ['seller', S('bakery')], ['price', S('price')],
    ['mean', S('mean_price')], ['every', S('month')], ['at', S('start')]]})
m['modules'].append({'id': 'planned_spending', 'version': 1, 'parameters': [
    ['agent', S('household')], ['money', S('money')], ['price', S('mean_price')],
    ['plan', S('plan')], ['unpriced', S('unpriced')], ['every', S('month')], ['at', S('start')],
    ['alpha_num', I(9)], ['alpha_den', I(10)], ['price_unit', I(1)], ['plan_unit', I(1)]]})
for mod in m['modules']:
    if mod['id'] == 'random_need':
        mod['parameters'] = [[k, (I(0) if k == 'reserve' else v)] for k, v in mod['parameters']]
        mod['parameters'] += [['plan', S('plan')], ['fixed_plan', S('fixed_plan')],
                              ['plan_period', S('month')], ['plan_scale', I(65536)]]
json.dump(m, open(out, 'w'), indent=2)
open(out, 'a').write('\n')
