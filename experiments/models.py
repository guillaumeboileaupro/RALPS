"""Reproduce analytical scenarios from the RALPS design discussion; not benchmarks."""
import math
import json

def scaling(p, alpha, overhead=0.0):
    return 1 / (p ** (-alpha) + overhead)

def boundaries(a, b, bins, geometric=False):
    return [a * (b/a)**(i/bins) if geometric else a+(b-a)*i/bins for i in range(bins+1)]

def log_masses(edges):
    return [math.log(y/x)/math.log(edges[-1]/edges[0]) for x,y in zip(edges,edges[1:])]

def gpu_model(n, cpu=80, gpu=1000, pcie=25, passes=6, resident=False):
    d=n*8/1e9
    return (1000*2*d*passes/cpu, 1000*(2*d*passes/gpu+(0 if resident else 2*d/pcie)))

def overloaded(counts, cores, tolerance=.1):
    return [i for i,c in enumerate(counts) if c>sum(counts)/cores*(1+tolerance)]

def report():
    return {
        "kind":"analytical_not_measured",
        "scaling": [
            {"cores": p, "ideal": p, "sqrt": math.sqrt(p), "amdahl": 1/(.1+.9/p),
             **{str(a): scaling(p,a) for a in (.7,.85,.95)}}
            for p in (1,2,4,8,16,32,64)
        ],
        "log_uniform": [
            {"cores": p, "linear": log_masses(boundaries(1,1000,p)),
             "geometric": log_masses(boundaries(1,1000,p,True))}
            for p in (4,8,16)
        ],
        "overloaded":overloaded([50000,80000,70000,480000,170000,60000,50000,40000],8),
        "gpu_ms":gpu_model(100_000_000),
        "gpu_resident_ms":gpu_model(100_000_000,resident=True),
    }

if __name__=="__main__":
    print(json.dumps(report(),indent=2))
