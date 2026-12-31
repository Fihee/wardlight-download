#!/usr/bin/env python3
"""The groups of items the game lets a player own only one of. Run it for each patch.
League's own item file has them (Black Cleaver counts as a Last Whisper item, for example), Data Dragon doesn't say which item is in which group.
usage: limits.py <items.cdtb.bin.json> <Data Dragon item.json> [where to write], from raw.communitydragon.org/latest/game/ and ddragon.leagueoflegends.com"""
import json, os, sys
b, dd = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
groups = {}
for v in b.values():
    if not isinstance(v, dict) or 'itemID' not in v: continue
    x = dd['data'].get(str(v['itemID']))
    if not x or not (v['itemID'] < 10000 or 120000 <= v['itemID'] < 130000) or not (x['maps'].get('11') or x['maps'].get('12')): continue
    for g in v.get('mItemGroups', []):
        if b.get(g, {}).get('mMaxGroupOwnable') == 1: groups.setdefault(b[g].get('mItemGroupID', g), set()).add(v['itemID'])
out = sorted({tuple(sorted(s)) for s in groups.values() if len(s) > 1})
# A file that League laid out in another way must not replace a good list.
if len(out) < 15 or not any({3071, 3036} <= set(s) for s in out): sys.exit('the groups were not found, nothing written')
at = sys.argv[3] if len(sys.argv) > 3 else os.path.join(os.path.dirname(__file__), '../core/src/limits.json')
open(at, 'w').write('{"patch": "%s", "one_of": [\n%s\n]}\n' % (dd['version'], ',\n'.join('  ' + json.dumps(list(s)) for s in out)))
print(dd['version'], len(out), 'groups')
