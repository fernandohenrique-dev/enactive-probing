"""Check the sampled online histories against the archived block summaries."""
import csv
import gzip
import sys
from collections import defaultdict, deque
from copy import deepcopy
from pathlib import Path

base = Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).parent
sample = [set(), set()]
summaries = {}
with gzip.open(base/'blocks.csv.gz','rt') as stream:
    for row in csv.DictReader(stream):
        group = sample[int(row['old'])]
        root = row['root']
        if root in group or len(group)<32:
            group.add(root)
            summaries[root,row['policy'],row['phase']] = row['redirects']

seen = set()
with gzip.open(base/'trace.csv.gz','rt') as stream:
    for n, row in enumerate(csv.DictReader(stream),1):
        root, policy, phase = row['root_seed'],row['policy'],row['phase']
        bout = int(row['bout'])
        if bout == 1:
            if phase == 'acquisition':
                worlds = {}
                counts = defaultdict(lambda:[0,0])
                errors = [deque(maxlen=16),deque(maxlen=16)]
            else:
                counts,errors = deepcopy(initial)
                seen.add((root,policy,phase))
                redirects = deque(x.split(':') for x in summaries[root,policy,phase].split('|') if x)
            next_bout = 1
        assert bout == next_bout
        next_bout += 1
        proposal = int(row['proposal'])
        marker = int(row['chosen_marker'])
        command = int(row['active_command'])
        score = sum(errors[proposal])/16 if len(errors[proposal])==16 else -1
        assert abs(score-float(row['score'])) < 1e-12
        if phase != 'acquisition':
            world = tuple(row[k] for k in ('left_food','left_shadow','left_flip','right_food',
                                            'right_shadow','right_flip','marker_on_left','replay_command'))
            assert worlds.setdefault(bout,world) == world
            if bout%64 == 1:
                eligible = policy=='surprise'
            if eligible and (score>=0.2 or bout%64==0):
                assert row['trigger']==('Alarm' if score>=0.2 else 'Deadline')
                eligible=False
            elif policy=='surprise':
                assert row['trigger']=='Ordinary'
        if row['trigger']=='Ordinary':
            assert marker==proposal and command==int(row['proposal_command'])
        else:
            assert marker!=proposal
            assert redirects.popleft()[:4]==[str(bout),row['trigger'],str(marker),str(command)]
        side = ('left','right')[marker^int(row['marker_on_left'])]
        food = int(row[side+'_food'])
        controlled = int(row['old_marker']) ^ int(phase=='true-reversal')
        action = command if marker==controlled else int(row[side+'_shadow'])
        pulse = food ^ action ^ int(row['polarity']) ^ int(row[side+'_flip'])
        assert pulse==int(row['pulse']) and int(row['payout'])==24*food-12
        cell = counts[marker,command,pulse]
        prediction = (cell[1]+1)/(sum(cell)+2)
        assert prediction==float(row['prediction'])
        assert int(row['stayed'])==int(cell[1]>cell[0])
        assert int(row['net_energy'])==int(row['stayed'])*int(row['payout'])-2
        errors[marker].append((food-prediction)**2)
        cell[food]+=1
        if phase=='acquisition' and bout==512:
            initial = counts,errors
        if bout==4096:
            assert not redirects
assert seen==set(summaries) and n==64*(512+6*4096)
print(f'Validated {n:,} events across {len(seen)} continuations.')
