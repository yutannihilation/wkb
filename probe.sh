#!/bin/bash
# probe.sh <rounds> <label>...: alternate the probe binaries, print median [min-max] ns/coord
here=$(cd "$(dirname "$0")" && pwd); r=$1; shift; t=$(mktemp -d)
for i in $(seq $r); do for v in "$@"; do "$here/bin/probe-$v" | sed "s/^/$v\t/" >> $t/all; done; done
python3 - $t/all "$@" <<'P'
import sys,collections,statistics as S
d=collections.OrderedDict()
for l in open(sys.argv[1]):
    v,c,x=l.rstrip().split('\t'); d.setdefault(c,{}).setdefault(v,[]).append(float(x))
print(f"{'case':24}"+''.join(f"{v:>24}" for v in sys.argv[2:]))
for c,m in d.items(): print(f"{c:24}"+''.join(f"{S.median(m[v]):>10.3f} [{min(m[v]):.2f}-{max(m[v]):.2f}]" .rjust(24) for v in sys.argv[2:]))
P
