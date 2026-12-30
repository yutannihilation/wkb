"""bench.py <rounds> <bench> <label>...: alternate criterion binaries; median [min-max] ns of the point estimates"""
import os,re,statistics as S,subprocess,sys,tempfile
here=os.path.dirname(os.path.abspath(__file__)); rounds,bench,labels=int(sys.argv[1]),sys.argv[2],sys.argv[3:]
env=dict(os.environ,CRITERION_HOME=tempfile.mkdtemp()); d={}
for i in range(rounds):
    for v in labels if i%2==0 else labels[::-1]:
        out=subprocess.run([f'{here}/bin/{bench}-{v}','--bench','--noplot','--discard-baseline','--warm-up-time','0.2','--measurement-time','0.3','--sample-size','30'],capture_output=True,text=True,env=env,cwd=here+'/../../..').stdout
        name=None
        for l in out.splitlines():
            m=re.match(r'(\S.*?)?\s*time:\s+\[\S+ \S+ (\S+) (\S+) ',l)
            if m and '%' not in l: d.setdefault((m[1] or name).strip(),{}).setdefault(v,[]).append(float(m[2])*{'ns':1,'µs':1e3,'ms':1e6}[m[3]])
            elif l and not l[0].isspace(): name=l
for c,m in d.items():
    assert all(len(m[v])==rounds for v in labels),(c,m)
    print(f'{c:30}'+''.join(f'{S.median(m[v]):>11.1f} [{min(m[v]):.1f}-{max(m[v]):.1f}]' for v in labels)+f'  {100*(S.median(m[labels[-1]])/S.median(m[labels[0]])-1):+.1f}%')
