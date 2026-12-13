"""Additional analytical examples from the design discussion."""
import json
from models import boundaries, log_masses, scaling
def report():
    loads=[[12,13,12,13,12,13,12,13],[3,5,8,56,17,5,4,2]]
    return {
        "rank_example": sorted([8,2,7,1,5,3]),
        "merge_example": sorted([8,3,7,1,9,2,6,4,5,0,12,10]),
        "load_examples": [
            {"percent": v, "ideal_linear_work_speedup": 100/max(v)}
            for v in loads
        ],
        "union_examples": [
            {"bins": b, "edges": sorted(set(boundaries(1,100,b)+boundaries(1,100,b,True)))}
            for b in range(4,17,2)
        ],
        "overhead_sweep": [
            {"p": p, "alpha": a, "overhead": h/100, "speedup": scaling(p,a,h/100)}
            for p in (2,4,8,16,32,64)
            for a in (.5,.7,.85,.95,1)
            for h in range(21)
        ],
    }
if __name__=="__main__":
    print(json.dumps(report(),indent=2))
