"""Generate standalone SVG charts from the analytical models, no dependencies."""
from pathlib import Path
from models import scaling, boundaries, log_masses, gpu_model
OUT=Path(__file__).parent/'plots'
OUT.mkdir(exist_ok=True)
def plot(name, series, labels):
    w,h=900,420
    peak=max(max(v) for _,v in series)
    x=lambda i:60+i*780/max(1,len(labels)-1)
    y=lambda v:350-290*v/peak
    s = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">'
        '<rect width="100%" height="100%" fill="white"/>'
        f'<text x="60" y="25">{name} (analytical)</text>'
        '<path d="M60 60 V350 H840" stroke="black" fill="none"/>'
    ]
    for i,l in enumerate(labels):
        s.append(f'<text x="{x(i)}" y="375" text-anchor="middle" font-size="12">{l}</text>')
    for j,(label,values) in enumerate(series):
        color=['#2563eb','#0d9488','#9333ea','#dc2626','#64748b','#d97706'][j%6]
        points=' '.join(f'{x(i)},{y(v)}' for i,v in enumerate(values))
        s.append(
            f'<polyline points="{points}" stroke="{color}" stroke-width="2" fill="none"/>'
            f'<text x="{65+j*135}" y="405" fill="{color}" font-size="12">{label}</text>'
        )
    (OUT/(name+'.svg')).write_text(''.join(s)+'</svg>')
p=[1,2,4,8,16,32,64]
plot(
    'cpu-scaling',
    [(str(a), [scaling(i,a) for i in p]) for a in [.5,.7,.85,.95,1]]
    + [('Amdahl', [1/(.1+.9/i) for i in p])],
    p,
)
for n in (4,8,16):
    plot(
        'log-uniform-'+str(n),
        [(mode, log_masses(boundaries(1,1000,n,mode=='log'))) for mode in ('linear','log')],
        list(range(n)),
    )
b=[300,1000,3000]
plot(
    'gpu-bandwidth',
    [
        ('CPU', [gpu_model(100_000_000,gpu=i)[0] for i in b]),
        ('GPU transfer', [gpu_model(100_000_000,gpu=i)[1] for i in b]),
        ('GPU resident', [gpu_model(100_000_000,gpu=i,resident=True)[1] for i in b]),
    ],
    b,
)
