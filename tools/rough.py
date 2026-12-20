# how often a solver finds the answer from a bad start
import sys, math
import compare as c
def fine(p, rules):
    # the angle of solvespace has no direction, so for this count no direction is asked
    m = 0.0
    for r in rules:
        if r[0] == 'angle': e = (abs(c.ang(p, *r[1:5]))-abs(r[5]))*math.dist(p[r[3]], p[r[4]])
        else: e = c.worst(p, [r])
        m = max(m, abs(e))
    return m < 1e-6
for make, n in ((c.truss, 40), (c.chain, 30), (c.frames, 8)):
    for noise in (3.0, 8.0):
        for name, f in (('ours', c.ours), ('solvespace', c.solvespace), ('planegcs', c.planegcs)):
            good = 0; lie = 0
            for seed in range(20):
                t, rules = make(n); rules = [r for r in rules if r[0] != 'angle0']
                ok, ms, q, i = f(c.start(t, rules, noise, seed), rules, 1)
                good += ok and fine(q, rules); lie += ok and not fine(q, rules)
            print('%-7s %3d start off by %g mm  %-11s solved %2d of 20, said ok but wrong %d' % (make.__name__, n, noise, name, good, lie))
