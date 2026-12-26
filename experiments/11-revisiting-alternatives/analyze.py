"""Reproduce the Stage 11 tables with Python and NumPy."""
import csv
import gzip
import sys
from pathlib import Path

import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
N = 32768
POLICIES = ('baseline', 'surprise', 'random')
PHASES = ('true-reversal', 'sham')
TIMES = (0, 64, 128, 256, 512, 1024, 2048, 4096)


def load():
    scores = np.empty((N, 3, 2, 8, 3, 5), dtype=np.int16)
    visits = np.empty((N, 3, 2, 9), dtype=np.int16)
    strata = np.empty(N, dtype=int)
    offsets = np.zeros((3, 2, 64), dtype=int)
    returns = np.zeros((3, 2), dtype=int)
    with gzip.open(BASE / 'blocks.csv.gz', 'rt') as stream:
        reader = csv.reader(stream)
        header = next(reader)
        assert len(header) == 135
        for i in range(N):
            commands = None
            random_times = None
            for p, policy in enumerate(POLICIES):
                for b, branch in enumerate(PHASES):
                    row = next(reader)
                    assert len(row) == len(header)
                    assert int(row[0]) == 60000 + i and row[3:5] == [policy, branch]
                    cell = 2 * int(row[1]) + int(row[2])
                    if p == b == 0:
                        strata[i] = cell
                    assert cell == strata[i]
                    visits[i,p,b] = row[5:14]
                    scores[i,p,b] = np.asarray(row[14:-1], dtype=np.int16).reshape(8,3,5)
                    events = [x.split(':') for x in row[-1].split('|') if x]
                    assert len(events) == (64 if p else 0)
                    if not events:
                        continue
                    times = [int(x[0]) for x in events]
                    assert all((t-1)//64 == j for j,t in enumerate(times))
                    assert times[0] == int(row[13])
                    if p == 2:
                        if b == 0:
                            random_times = times
                        assert times == random_times
                    sequence = [x[3] for x in events]
                    if commands is None:
                        commands = sequence
                    assert sequence == commands
                    reasons = [x[1] for x in events]
                    assert [reasons.count(k) for k in ('Alarm','Deadline','Random')] == list(map(int,row[10:13]))
                    for event, t in zip(events, times):
                        _, reason, marker, command, count = event
                        assert command in ('0','1') and marker in ('0','1')
                        assert reason != 'Deadline' or t % 64 == 0
                        k = ('Alarm','Deadline','Random').index(reason)
                        offsets[k,b,(t-1)%64] += 1
                        returns[k,b] += int(count)
        assert next(reader, None) is None
    assert np.array_equal(np.bincount(strata), [8192]*4)
    assert np.all(scores[:,:,:,0] == scores[:,0:1,0:1,0])
    assert np.all(visits[:,0,:,5:] == 0)
    assert np.all(visits[:,1,:,5:7].sum(axis=-1) == 64)
    assert np.all(visits[:,2,:,7] == 64)
    assert np.all(visits[:,1:,:,3] == 504)
    assert np.all(visits[:,0,:,3] == 512)
    assert np.all(scores[...,4] == 12*(scores[...,2]+scores[...,3]+scores[...,1]-32)-64)
    return scores, visits, strata, offsets, returns


def bootstrap(metrics, strata):
    # Resample whole rows once for all endpoints. Use bootstrap multiplicities
    # in batches to keep the memory requirement independent of draw count.
    rng = np.random.Generator(np.random.PCG64(112012))
    matrix = np.column_stack(list(metrics.values()))
    draws = np.zeros((2,10000,matrix.shape[1]))
    means = np.zeros((2,matrix.shape[1]))
    for cell in range(4):
        data = matrix[strata == cell]
        means[cell//2] += data.mean(axis=0)/2
        for start in range(0,10000,100):
            sample = rng.integers(len(data), size=(100,len(data)), dtype=np.int32)
            weights = np.array([np.bincount(row,minlength=len(data)) for row in sample], dtype=float)
            draws[cell//2,start:start+100] += weights @ data / (2*len(data))
    results = []
    for estimate, samples in zip((means.mean(axis=0),*means,means[0]-means[1]),
                                 (draws.mean(axis=0),*draws,draws[0]-draws[1])):
        bounds = np.percentile(samples,(2.5,97.5),axis=0,method='linear')
        results.append(dict(zip(metrics,zip(estimate,*bounds))))
    return results


def analyze(scores, visits):
    before = scores[:,:,:,0,:,0]
    final = scores[:,:,:,-1,:,0]
    visited = visits[...,0] > 0
    switches = (before < 16) & visited[...,None] & (final > 16)
    trapped = (before[:,:,0,0] < 16) & (final[:,:,0,0] < 16)
    effect = np.subtract(switches[:,:,0], switches[:,:,1], dtype=float)*100
    metrics = {'Initial old %': 100 - before[:,0,0,0]*3.125}
    for i, policy in enumerate(POLICIES):
        metrics[policy+' D'] = effect[:,i,0]
        metrics[policy+' new %'] = final[:,i,0,0]*3.125
        metrics[policy+' sham old %'] = 100-final[:,i,1,0]*3.125
        metrics[policy+' restoration loss'] = (final[:,i,0,0]-visits[:,i,0,4])*3.125
        for j, observer in enumerate(('replay','blind'),1):
            label = policy+' '+observer
            metrics[label+' D'] = effect[:,i,j]
            metrics[label+' share effect'] = (final[:,i,0,j]-final[:,i,1,j])*3.125
            metrics[label+' active advantage'] = effect[:,i,0]-effect[:,i,j]
    for i,j in ((1,0),(1,2),(2,0)):
        label = POLICIES[i]+' minus '+POLICIES[j]
        metrics[label+' D'] = effect[:,i,0]-effect[:,j,0]
        metrics[label+' switch gain'] = np.subtract(switches[:,i,0,0], switches[:,j,0,0], dtype=float)*100
        metrics[label+' persistence reduction'] = np.subtract(trapped[:,j], trapped[:,i], dtype=float)*100
    return metrics, switches, trapped


def table(headers, rows):
    print('| '+' | '.join(headers)+' |')
    print('| '+' | '.join(['---']*len(headers))+' |')
    for row in rows:
        print('| '+' | '.join(map(str,row))+' |')
    print()


def report():
    scores, visits, strata, offsets, returns = load()
    metrics, switches, trapped = analyze(scores,visits)
    results = bootstrap(metrics,strata)
    print("""# Stage 11 · Revisiting alternatives after reversal

[Approved design](DESIGN.md) · [Block archive](blocks.csv.gz) · [Audit sample](trace.csv.gz) · [Analysis](analyze.py)

All 32,768 roots contribute to each branch. D is the true-reversal minus sham rate of retained switches. Each switch requires a strict initial old preference, exposure to new and a strict final new preference in an assay with exploration disabled. Rates use all roots, including initial ties, non-visitors and non-switchers.

## Matched comparisons

Estimates are in percentage points with pointwise 95% intervals. The first contrast is primary. The direction difference is A→B minus B→A.
""")
    def estimates(labels):
        def format_ci(triple):
            return f'{triple[0]:.2f} [{triple[1]:.2f}, {triple[2]:.2f}]'
        table(['Measure','Pooled','A→B','B→A','Direction difference'],
              ([name]+[format_ci(x[name]) for x in results] for name in labels))

    estimates(list(metrics)[-9:])
    print('## Approved checks\n')
    pooled, ab, ba, difference = results

    def above(key, limit=0, group=pooled):
        return group[key][1] > limit

    def equivalent(key, group):
        return group[key][1] >= -5 and group[key][2] <= 5

    def positive_direction(key):
        return above(key,0,ab) and above(key,0,ba) and equivalent(key,difference)

    checks = []
    for policy in POLICIES[1:]:
        label = policy+' minus baseline'
        passed = (above('Initial old %',50) and above(policy+' new %',50)
                  and above(policy+' sham old %',50) and above(policy+' D')
                  and all(above(label+suffix,5) for suffix in (' D',' switch gain',' persistence reduction')))
        checks.append((policy+' discovery versus baseline', passed))
        checks.append((label+' D positive in both directions and equivalent',positive_direction(label+' D')))
        for observer in ('replay','blind'):
            key = policy+' '+observer
            checks.append((key+' attribution across directions',
                           all(above(key+' active advantage',5,g) and equivalent(key+' D',g)
                               and equivalent(key+' share effect',g) for g in results[:3])
                           and positive_direction(key+' active advantage')))
    timing = 'surprise minus random'
    checks.append(('Timing superiority after primary success',
                   checks[0][1] and above(timing+' D',5) and above(timing+' switch gain')
                   and offsets[0].sum()>0))
    checks.append(('Timing D difference within ±5 pp',equivalent(timing+' D',pooled)))
    checks.append(('Both interventions help and timing D is equivalent',
                   checks[0][1] and checks[4][1] and equivalent(timing+' D',pooled)))
    table(['Joint criterion','Verdict'],((k,'Met' if ok else 'Unmet') for k,ok in checks))
    print('## Trigger accounting\n')
    rows = []
    for k,kind in enumerate(('Surprise alarm','Deadline fallback','Random')):
        for b,phase in enumerate(PHASES):
            hist = offsets[k,b]
            n = hist.sum()
            rows.append([kind,phase,f'{n:,}',f'{n/N:.3f}',f'{100*n/(64*N):.2f}',
                         f'{np.average(np.arange(1,65),weights=hist):.2f}' if n else '—',
                         f'{returns[k,b]/n:.2f}' if n else '—'])
    table(['Cause','Branch','Probes','Mean per root','% of redirects','Mean offset','Ordinary returns per redirect'],rows)
    print('An alarm at offset 64 takes priority over the fallback. Ordinary returns count probes at the redirected marker until the next redirect or the horizon. The two schedules each replace 64 of 4,096 probes.\n')
    with (BASE/'trigger-times.csv').open('w',newline='') as f:
        writer=csv.writer(f,lineterminator='\n')
        writer.writerow(['offset','alarm_reversal','alarm_sham','deadline_reversal','deadline_sham','random_reversal','random_sham'])
        for j in range(64):
            writer.writerow([j+1,*offsets[:,:,j].ravel()])
    print('[All trigger offsets](trigger-times.csv)\n')
    print('## Within-learner outcomes\n')
    rows=[]
    for i,policy in enumerate(POLICIES):
        for b,branch in enumerate(PHASES):
            active,replay,blind = switches[:,i,b].T
            visited = visits[:,i,b,0]>0
            groups = [~visited,visited & ~active,active & ~(replay|blind),active & replay & ~blind,
                      active & blind & ~replay, active & replay & blind]
            assert sum(x.sum() for x in groups)==N
            rows.append([policy,branch,*[f'{x.sum():,}' for x in groups],f'{100*active.mean():.2f}'])
    table(['Policy','Branch','No visit','Visit without switch','Active only','With replay only','With blind only','With both','Switch %'],rows)
    initial=scores[:,0,0,0,0,0]
    print(f'{(initial>=16).sum():,} roots lacked a strict initial old preference. Missing visits are censored at bout 4,096. Medians below are conditional on the event occurring.\n')
    rows=[]
    for i,policy in enumerate(POLICIES):
        for b,branch in enumerate(PHASES):
            v = visits[:,i,b]
            medians = [np.median(x[x>0]) if x.any() else '—' for x in (v[:,0],v[:,1],v[:,8])]
            rows.append([policy,branch,*medians,f'{100*np.mean(v[:,2]/v[:,3]):.2f}',
                         f'{100*trapped[:,i].mean():.2f}' if not b else '—',
                         int((trapped[:,i] & (v[:,0]==0)).sum()) if not b else '—'])
    table(['Policy','Branch','First new','First ordinary new','First redirect','Last 512 ordinary new %','Persistence %','Persistent with no visit'],rows)
    print('## Frozen preference and passive checks\n')
    print('Share effect is the final new-choice percentage in reversal minus sham. Active advantage compares active D against its donor-matched observer D. Restoration loss holds the new-site counts at their original values in the final active reversal assay and subtracts this preference from the observed one. The realized old-site history is retained.\n')
    estimates(list(metrics)[:-9])
    print('## Frozen active new-site choice (%)\n')
    table(['Policy','Branch',*map(str,TIMES)],([policy,branch,*[f'{x:.2f}' for x in scores[:,i,b,:,0,0].mean(axis=0)*3.125]] for i,policy in enumerate(POLICIES) for b,branch in enumerate(PHASES)))
    print('## Secondary decisions at tick 6\n')
    rows=[]
    for i,policy in enumerate(POLICIES):
        for b,branch in enumerate(PHASES):
            for a,arm in enumerate(('active','replay','blind')):
                _,food,stay,leave,energy=scores[:,i,b,-1,a].T
                assert np.all((food>0)&(food<32))
                stay_rate=(stay/food).mean()*100
                leave_rate=(leave/(32-food)).mean()*100
                rows.append([policy,branch,arm,f'{(stay_rate+leave_rate)/2:.2f}',f'{stay_rate:.2f}',f'{leave_rate:.2f}',f'{energy.mean()/32:.2f}'])
    table(['Donor','Branch','Arm','Balanced %','Stay with food %','Leave trap %','Energy per bout'],rows)
    print('Intervals use 10,000 whole-root resamples stratified by old marker and polarity, PCG64 seed 112012 and linear percentiles. Each cell contributes 8,192 roots. [Verification and interpretation](NOTES.md)')


if __name__ == '__main__':
    report()
