# Worked examples of the method

## Example A: dual coordinates

Positive domain [1,1000], B=3. Linear boundaries: 1,334,667,1000. Geometric boundaries: 1,10,100,1000. Union: 1,10,100,334,667,1000.

Input: 900,2,40,120,700,5,80,330,500,999,10,100.

| Union interval | Members | Count | Offset |
|---|---|---:|---:|
| [1,10) | 2,5 | 2 | 0 |
| [10,100) | 40,80,10 | 3 | 2 |
| [100,334) | 120,330,100 | 3 | 5 |
| [334,667) | 500 | 1 | 8 |
| [667,1000] | 900,700,999 | 3 | 9 |

Linear marginal: 8,1,3. Geometric marginal: 2,3,7. Union counts: 2,3,3,1,3. Neither marginal balances this particular sample as well as the union in maximum occupancy, although the union has more cells.

Scatter output: 2,5,40,80,10,120,330,100,500,900,700,999.
After leaf sorts: 2,5,10,40,80,100,120,330,500,700,900,999.
No comparative merge.

## Example B: recursive imbalance

One million keys, eight workers, illustrative counts 50k,80k,70k,480k,170k,60k,50k,40k. Target 125k at k=1; tolerance 10% gives 137.5k. Refine both 480k and 170k.

Suppose 480k splits into 110k,250k,80k,40k. The 250k child splits into 80k,90k,80k. Suppose 170k splits into 85k,85k. Final ordered leaf populations are 50,80,70,110,80,90,80,80,40,85,85,60,50,40 thousand. Sum is one million. Maximum leaf is 110k instead of 480k.

The maximum-task bound improves, but actual elapsed time depends on scheduling and extra scans. These counts are illustrative, not observed.

## Example C: duplicate keys

A block of 100,000 identical keys must not recurse indefinitely. Bounds are equal in total order, so return immediately. A block with 99,999 identical keys and one outlier may yield an overloaded constant child; that child also terminates without sorting.

## Example D: worker offsets

Two workers, three bins. Worker 0 counts [2,1,3], worker 1 counts [1,4,1]. Global counts [3,5,4], offsets [0,3,8]. Worker 0 starts [0,3,8]; worker 1 starts [2,4,11]. Reserved ranges are disjoint and cover all twelve positions.

## Example E: signed values

For [-100,-10,-1,0,1,10,100], negative magnitude bins must be traversed in descending magnitude. Positive bins use ascending magnitude. Signed floating zeros require separate total-order treatment. NaNs must not be passed through logarithms.

## Example F: ideal log-uniform distribution

For a=1,b=1000,B=3, geometric probabilities are exactly 1/3 each. Linear probabilities are log(334)/log(1000), log(667/334)/log(1000), log(1000/667)/log(1000), approximately .841,.100,.059. This explains why absolute-width partitioning can be highly imbalanced on relative-scale data. It does not prove that the union is always preferable to the geometric grid.
