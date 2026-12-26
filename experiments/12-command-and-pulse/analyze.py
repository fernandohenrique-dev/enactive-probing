"""Stage 12 verification and paired analysis. Run with Python 3 and NumPy."""
import csv
import gzip
from pathlib import Path
import sys
import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).parent
N = 32768
TIMES = [0,64,128,256,512,1024,2048,4096]
ARMS = ['Active','Shuffled','Replay','Blind','Labelled copy']
PHASES = ['acquisition','true-reversal','sham']
READS = [0,2,4,6,7]


def load():
    # Row order within root is shared acquisition, reversal, sham.
    data = np.loadtxt(BASE/'scores.csv.gz',delimiter=',',skiprows=1,dtype=np.int32)
    assert data.shape==(N*30,135)
    data=data.reshape(N,15,2,135)
    old=data[:,0,0,1]
    polarity=data[:,0,0,2]
    cells=2*old+polarity
    assert np.array_equal(np.bincount(cells),[8192]*4)
    assert np.all(data[...,0]==np.arange(100000,132768)[:,None,None])
    assert np.all(data[...,1:3]==data[:,0:1,0:1,1:3])
    assert np.all(data[...,3]==np.array([0]+[1]*7+[2]*7)[None,:,None])
    assert np.all(data[...,4]==np.array(TIMES+TIMES[1:])[None,:,None])
    assert np.all(data[:,:,0,5]==old[:,None]) and np.all(data[:,:,1,5]==1-old[:,None])
    tables=data[...,7:72].reshape(N,15,2,5,13)
    counts=tables[...,:8].reshape(N,15,2,5,2,2,2)
    free=tables[...,8:]
    scores=data[...,72:].reshape(N,15,2,9,7)
    assert np.array_equal(tables[...,0,:],tables[...,4,:])
    assert np.array_equal(scores[...,:2,:],scores[...,7:,:])
    assert np.array_equal(free[:,:,0],free[:,:,1])
    assert np.all((scores[...,:4]>=0)&(scores[...,:4]<=16))
    assert np.all((scores[...,4:]>=0)&(scores[...,4:]<=32))
    for k in range(15):
        visits=counts[:,k].sum(axis=(-1,-2))
        assert np.array_equal(visits[:,:,0],visits[:,:,1])
        assert np.all(visits.sum(axis=(1,3))==512+data[0,k,0,4])
        assert np.all(data[:,k,:,6]<=2*visits[:,:,0].min(axis=-1))
        assert np.all(scores[:,k,int(1<=k<=7),6,:4].sum(axis=-1)==32)
        # At a controlled site the same pulse maps to opposite outcomes
        # across commands. Inversion complements correctness in aggregate.
        controlled = scores[:,k,int(1<=k<=7),:,:4].sum(axis=-1)
        assert np.all(accuracy_pair_sum(controlled) == 64)
        for arm in range(1,5):
            assert np.array_equal(counts[:,k,:,0].sum(axis=2),counts[:,k,:,arm].sum(axis=2))
    return data,cells,counts,free,scores


def accuracy_pair_sum(correct):
    return correct[:,[0,2,4,7]] + correct[:,[1,3,5,8]]


def verify_sample(data,cells,counts,scores):
    sample=set(np.concatenate([np.flatnonzero(cells//2==d)[:32] for d in (0,1)]))
    observed=set()
    with gzip.open(BASE/'online.csv.gz','rt') as stream:
        for n,row in enumerate(csv.DictReader(stream),1):
            i=int(row['root_seed'])-100000
            phase=PHASES.index(row['phase'])
            bout=int(row['bout'])
            if bout==1:
                if phase==0:
                    world={}
                    history=np.zeros((2,3,2,2,2),dtype=int)
                else:
                    history=initial.copy()
                redirects=[]
            if phase:
                index=(bout-1)//64
                if row['trigger']=='Random':
                    assert index==len(redirects)
                    redirects.append(bout)
                signature=tuple(row[k] for k in ('marker_on_left','replay_command','left_food','left_shadow',
                    'left_flip','right_food','right_shadow','right_flip','trigger'))
                assert world.setdefault(bout,signature)==signature
            m=int(row['chosen_marker'])
            c=int(row['active_command'])
            p=int(row['pulse'])
            food=int(row['payout'])>0
            harm,good=history[m,0,c,p]
            assert float(row['prediction'])==(good+1)/(good+harm+2)
            assert int(row['stayed'])==int(good>harm)
            for a,label in enumerate((c,int(row['replay_command']),0)):
                history[m,a,label,p,int(food)]+=1
            if not phase and bout==512:
                initial=history.copy()
                k=0
            elif phase and bout in TIMES:
                k=TIMES.index(bout)+7*(phase-1)
                assert len(redirects)==bout//64
            else:
                continue
            assert i in sample and (i,k) not in observed
            observed.add((i,k))
            for site in (0,1):
                actual=counts[i,k,site]
                assert np.array_equal(history[site^(cells[i]//2)],actual[[0,2,3]])
    assert n==64*8704 and len(observed)==64*15
    seen=set()
    decisions=np.zeros((64,15,2,9,4),dtype=int)
    sample_index={root:j for j,root in enumerate(sorted(sample))}
    with gzip.open(BASE/'matched.csv.gz','rt') as stream:
        reader=csv.reader(stream)
        next(reader)
        for n,row in enumerate(reader,1):
            i=int(row[0])-100000
            old,pol=map(int,row[1:3])
            phase=PHASES.index(row[3])
            t,m,scene,pos,food,c,pulse,flip,shadow=map(int,row[4:13])
            k=TIMES.index(t)+(7 if phase==2 else 0)
            site=old^m
            assert (i,k) in observed and cells[i]==2*old+pol
            key=i,k,site,scene,c
            assert key not in seen
            seen.add(key)
            side=site^((scene>>2)&1)
            assert pos==(4,11,20,29)[scene%4]+8*side
            assert food==(scene>>(3+side))&1
            action=c if site==int(phase==1) else shadow
            assert pulse==food^action^flip^pol
            tables=counts[i,k,site]
            for j,a in enumerate((0,0,1,1,2,2,3,4,4)):
                label=0 if j==6 else c^int(j in (1,3,5,8))
                harm,good=tables[a,label,pulse]
                assert int(row[13+j])==int(good>harm)
                decisions[sample_index[i],k,site,j,c+2*(1-food)] += int((good>harm)==bool(food))
    assert n==64*15*128
    assert np.array_equal(decisions,scores[sorted(sample),:,:,:,:4])


def bootstrap(metrics,cells):
    matrix=np.column_stack(list(metrics.values()))
    rng=np.random.Generator(np.random.PCG64(122013))
    draws=np.zeros((2,10000,len(metrics)))
    means=[]
    for cell in range(4):
        group=matrix[cells==cell]
        means.append(group.mean(axis=0))
        for start in range(0,10000,100):
            indices=rng.integers(8192,size=(100,8192),dtype=np.int32)
            weights=np.array([np.bincount(x,minlength=8192) for x in indices],dtype=float)
            draws[cell//2,start:start+100]+=weights@group/16384
    ab,ba=np.array(means).reshape(2,2,-1).mean(axis=1)
    results=[]
    for estimate,dist in zip(((ab+ba)/2,ab,ba,ab-ba),(draws.mean(axis=0),*draws,draws[0]-draws[1])):
        results.append(dict(zip(metrics,zip(estimate,*np.percentile(dist,[2.5,97.5],axis=0,method='linear')))))
    return results,means


def accuracy(rows):
    return rows[...,:4].sum(axis=-1)*(100/64)


def endpoints(scores,counts):
    rows=scores[:,7,1]
    acc=accuracy(rows)
    active,inverted,shuffled,shuffled_inv,replay,_,blind,_,_=acc.T
    commands=(rows[:,0,:2]+rows[:,0,2:4])*3.125
    common=counts[:,7,1,0].sum(axis=(-1,-2)).argmax(axis=1)
    metrics={
        'Historical pairing':active-shuffled,
        'Correct lookup':active-inverted,
        'Shuffled lookup gap':shuffled-shuffled_inv,
        'Interaction':active-inverted-shuffled+shuffled_inv,
        'Active aligned':active,'Active inverted':inverted,
        'Shuffled aligned':shuffled,'Shuffled inverted':shuffled_inv,
        'Command 0':commands[:,0],'Command 1':commands[:,1],
        'More sampled':commands[np.arange(N),common],
        'Less sampled':commands[np.arange(N),1-common],
        'Same pulse, decisions differ':rows[:,0,4]*3.125,
        'Same pulse, both correct':rows[:,0,5]*3.125,
        'Fixed command, both correct':rows[:,0,6]*3.125,
        'Replay aligned':replay,'Blind':blind,'Active minus replay':active-replay,
        'Active minus blind':active-blind,
    }
    for name,k,m in [('Reversal old',7,0),('Sham old',14,0),('Sham new',14,1)]:
        a=accuracy(scores[:,k,m])
        metrics[name+' history']=a[:,0]-a[:,2]
        metrics[name+' lookup']=a[:,0]-a[:,1]
    return metrics


def table(columns, rows):
    print('| '+' | '.join(columns)+' |')
    print('| '+' | '.join(['---']*len(columns))+' |')
    for row in rows:
        print('| '+' | '.join(f'{v:.2f}' if isinstance(v,float) else str(v) for v in row)+' |')
    print()


def report():
    data,cells,counts,free,scores=load()
    verify_sample(data,cells,counts,scores)
    metrics=endpoints(scores,counts)
    groups,means=bootstrap(metrics,cells)
    pooled,ab,ba,diff=groups
    print("""# Stage 12 · Command history and pulse interpretation

[Approved protocol](DESIGN.md) · [Interpretation and verification](NOTES.md) · [Analysis](analyze.py) · [Root summaries](scores.csv.gz) · [Online audit](online.csv.gz) · [Matched audit](matched.csv.gz)

All 32,768 roots contributed to every pooled comparison. The primary endpoint uses the new marker after 4,096 true-reversal bouts, with equal weight per command. Intervals are pointwise 95% paired percentile intervals. Accuracy and pair rates are percentages. Differences and interactions are percentage points.

## Historical and decision-time effects

Historical pairing compares active and shuffled aligned reads. Correct lookup compares active aligned and inverted reads. The interaction subtracts the shuffled lookup gap from the active lookup gap.

At the controlled site, aligned and inverted accuracy sum to 100% by construction. The interaction equals twice the historical contrast before rounding. Interpret the inversion checks as dependent diagnostics.
""")
    def ci(x):
        return f'{x[0]:.2f} [{x[1]:.2f}, {x[2]:.2f}]'
    table(['Endpoint','Pooled','A→B','B→A','A→B minus B→A'],
          ([key]+[ci(g[key]) for g in groups] for key in metrics))
    def above(key,limit,group=pooled):
        _,lo,hi=group[key]
        return 'Met' if lo>limit else ('Missed' if hi<=limit else 'Inconclusive')
    def band(key,center=0,group=pooled):
        _,lo,hi=group[key]
        if lo>=center-5 and hi<=center+5:
            return 'Equivalent'
        return 'Outside' if hi<center-5 or lo>center+5 else 'Inconclusive'
    print('## Decision rules\n')
    checks=[(key+' above '+str(limit),above(key,limit)) for key,limit in (
        ('Historical pairing',5),('Command 0',50),('Command 1',50),
        ('Correct lookup',5),('Interaction',5),('Same pulse, both correct',50),
        ('Fixed command, both correct',50),('Sham old history',5),
        ('Active minus replay',5),('Active minus blind',5))]
    checks.extend([(label+' primary above zero',above('Historical pairing',0,group)) for label,group in [('A→B',ab),('B→A',ba)]])
    checks.append(('Directional difference within ±5',band('Historical pairing',0,diff)))
    checks.extend((key+' within ±5 of zero',band(key)) for key in (
        'Reversal old history','Reversal old lookup','Sham new history','Sham new lookup'))
    checks.extend((key+' within ±5 of 50%',band(key,50)) for key in ('Replay aligned','Blind','Shuffled aligned'))
    table(['Interval check','Outcome'],checks)
    print('## Polarity strata\n')
    table(['Endpoint','A→B polarity 0','A→B polarity 1','B→A polarity 0','B→A polarity 1'],
          ([key,*[m[j] for m in means]] for j,key in enumerate(metrics) if j<12))
    print('## Final matched decisions\n')
    print('The two columns of command accuracy use the aligned read. Every command has 16 food and 16 trap cases. Energy includes the probe cost.\n')
    rows=[]
    for name,k in [('Reversal',7),('Sham',14)]:
        for m,site in enumerate(('old','new')):
            for arm,j in enumerate(READS):
                a=scores[:,k,m,j]
                stay=a[:,:2].sum(axis=1)
                leave=a[:,2:4].sum(axis=1)
                cmd=(a[:,:2]+a[:,2:4]).mean(axis=0)*3.125
                inv='—' if j==6 else accuracy(scores[:,k,m,j+1]).mean()
                rows.append([name,site,ARMS[arm],accuracy(a).mean(),inv,*cmd,stay.mean()*3.125,
                             leave.mean()*3.125,12*(stay+leave-32).mean()/64-2])
    table(['Branch','Site','History','Aligned','Inverted','Command 0','Command 1','Stay food','Leave trap','Energy'],rows)
    print('## Command coverage and shuffling\n')
    print('Visit counts are mean cumulative online observations at this physical marker. Missing counts include all roots, including those without visits. Changed labels are weighted by observations. Unchanged roots include empty permutations.\n')
    rows=[]
    for branch,k in [('Acquisition',0),('Reversal',7),('Sham',14)]:
        for m,site in enumerate(('old','new')):
            pairs=counts[:,k,m,0].sum(axis=-1)
            freq=pairs.sum(axis=-1)
            absent=(freq==0).sum(axis=-1)
            changed=data[:,k,m,6]
            rows.append([branch,site,*freq.mean(axis=0),int((absent==1).sum()),int((absent==2).sum()),
                         int((pairs==0).any(axis=(1,2)).sum()),int((changed==0).sum()),100*changed.sum()/freq.sum()])
    table(['Branch','Site','Command 0','Command 1','One missing','Both missing','Any missing command–pulse cell','Unchanged','Changed %'],rows)
    print('## Free-choice bridge\n')
    print('Switch rates require old preference before, a donor visit to new and new preference after. All denominators include every root.\n')
    rows=[]
    for name,k in [('Reversal',7),('Sham',14)]:
        visited=(counts[:,k,1,0].sum(axis=(1,2,3))>counts[:,0,1,0].sum(axis=(1,2,3)))
        for arm,label in enumerate(ARMS):
            new,food,stay,leave,energy=free[:,k,0,arm].T
            assert np.all((food>0)&(food<32))
            switched=(free[:,0,0,arm,0]<16)&visited&(new>16)
            rows.append([name,label,100*visited.mean(),100*switched.mean(),new.mean()*3.125,
                         50*(stay/food+leave/(32-food)).mean(),energy.mean()/32])
    table(['Branch','History','Exposed %','Switch %','New choice %','Balanced %','Energy'],rows)
    print('## Matched accuracy over time at the new marker in reversal\n')
    table(['Bouts','Active','Active inverted','Shuffled','Shuffled inverted','Replay','Blind','Copy'],
          ([t,*accuracy(scores[:,k,1]).mean(axis=0)[[0,1,2,3,4,6,7]]] for k,t in enumerate(TIMES)))
    print('The shared acquisition snapshot uses the original channel. All subsequent rows use the reversal channel. Each root was resampled as a unit within marker and polarity, using 10,000 draws, PCG64 seed 122013 and linear percentile interpolation.')


if __name__=='__main__':
    report()
