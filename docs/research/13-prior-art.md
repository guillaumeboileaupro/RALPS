# Prior art: radix, sample and distribution sorting

Review date: 2026-12-13. This is a targeted review, not a systematic one. It does not establish novelty. Statements about a paper come from the paper itself unless the source list says otherwise.

## Main findings

1. Most building blocks of RALPS are already published: recursive equal-width splitting with local bounds, exact histograms with refined boundaries, adaptive scheduling of unequal buckets, merging of small neighboring buckets, and a hybrid leaf sort.
2. We did not find a sorting method that counts the exact union of a linear and a geometric grid and selects a partition from it. This is the part of RALPS that remains to be tested as a contribution.
3. A logarithmic grid alone is not new in effect. The leading bits of a floating-point key already define one (Lemma 11 in METHOD.md), and a radix pass reads it without a logarithm or a boundary search.
4. The closest parallel competitors choose boundaries from the data distribution. Two fixed coordinate systems have no equivalent balance guarantee.

## Closest methods

| Method | Partition boundaries | Recursion or balance | Difference from RALPS |
|---|---|---|---|
| Distributive partitioning [1] | Equal widths from minimum to median, and from median to maximum | Recurses into buckets with several keys | No geometric grid |
| Spreadsort [2] | Equal widths between the local minimum and maximum | Recursive, then a comparison sort chosen by a test | Equivalent to the linear-only ablation with a cost test |
| Boost `float_sort` [3] | Leading bits of the floating-point encoding | Hybrid radix and comparison sort | Fixed grid, no counting of a second coordinate |
| Histogram sort [4], as described in [5] | Probes, usually spread evenly over the key range, refined by exact counts | Iterates until each splitter is within a threshold | Refines ranks before moving keys, linear initial grid only |
| Histogram sort with sampling [5] | Sampled probes refined by histograms | Balance target epsilon | Boundaries follow the distribution |
| Samplesort [6], super scalar samplesort [7] | Equidistant keys of a sorted sample | Recursive | Boundaries follow the distribution |
| IPS4o [8] | Sampled splitters, with equality buckets for frequent keys | Dynamic load balancing and an adaptive number of buckets | In place, handles duplicates explicitly |
| PARADIS [9] | Radix digits | Gives more processors to larger buckets | In place, fixed digit grid |
| Regions Sort [10] | Radix digits | O(n log r) work and O((n/K + log K) log r) span | In place, with proven bounds |
| DovetailSort [11] | Radix digits, plus heavy keys found by sampling | Heavy keys skip the recursion | Targets duplicate keys |
| Hybrid GPU radix sort [12] | Radix digits | Merges small neighboring buckets and uses a local sort | Coalescing exists already on a fixed digit grid |
| Onesweep [13] | Radix digits, least significant first | Independent of the key distribution | No balance problem to solve |
| LearnedSort and AIPS2o [14, 15] | Learned approximation of the cumulative distribution | AIPS2o uses the IPS4o framework and falls back to its decision tree | Approximates any distribution shape, not two fixed ones |

HdrHistogram [16] uses exponentially growing buckets with linear sub-buckets. Combining logarithmic and linear resolution is therefore known for histograms, although not as the union used by RALPS.

## Memory traffic comparison

Traffic is in key reads and writes per key. The RALPS row is the analytical bound of Lemma 8. The other rows come from the analyses in the cited papers. The machines and cache assumptions differ, so this is not a performance ranking.

| Method | Each level or pass | Once | Source |
|---|---:|---:|---|
| RALPS | 4 | up to 4, plus leaf sorts | METHOD.md, Lemma 8 |
| Sequential IPS4o | 4 | 2 for the base case | [8], Table 6: 32n and 16n bytes for 8-byte keys |
| Super scalar samplesort | 3, plus bucket indices and write allocation | 2 for the base case, plus allocation and copy | [8], Table 6 |
| GPU radix with reduce-then-scan | 3 | 0 | [13] |
| Onesweep | 2 | 1 | [13]: (2p+1)n for p digit passes |

Consequences:

- RALPS does not reduce the traffic of a split level. It matches sequential IPS4o and exceeds super scalar samplesort before secondary costs.
- Onesweep with 8-bit digits needs about 9n accesses for 32-bit keys and 17n for 64-bit keys. Even without leaf sorts, final copies and rejected nodes, the split levels of RALPS need 4nD. They stay below those totals only for D <= 2 and D <= 4.
- Computing child bounds during the scatter or histogram pass could remove one read per level after the root. This is a hypothesis for P05 and P06, not part of the method.

## What RALPS still has to show

| Claim to test | Required comparison |
|---|---|
| The union grid balances better than one grid | Linear-only with local bounds (Spreadsort design), geometric-only, and a floating-point prefix grid with the same number of cells |
| Fixed coordinates compete with sampled boundaries | Samplesort splitters with the same number of buckets |
| Exact counting repays its traffic | IPS4o and a radix sort, with the number of levels reported |
| The method handles duplicates | Heavy duplicates inside a wide range, compared with IPS4o and DovetailSort |
| The method handles other shapes | Narrow clusters far from the minimum, where neither grid has fine resolution |

The last two cases are expected weaknesses. Frequent keys share a cell with their neighbors until local bounds isolate them. A cluster that is narrow compared with its distance from the minimum can fall into one cell of both grids.

## Scope and limits of the search

Searches used a web search engine, OpenAlex and Crossref. The queries covered parallel samplesort, in-place and GPU radix sort, histogram sort, learned sort, distributive partitioning, logarithmic or geometric buckets, floating-point exponent buckets, and combined linear and logarithmic partitions. Patents were not searched systematically. A published method may use different terms, so the second finding means "not found", not "new". Repeat the search before any publication.

The papers report their own performance results on different machines. Those results are not reproduced here and must not be compared with future RALPS measurements. The authors of [8] also warn that claims to have the best sorting algorithm cannot all be true.

## Sources

Access level: **full** means that the relevant sections of the full text were read. **Abstract** means that only the abstract was read. **Secondary** means that the statement comes from another listed source. **Record** means that only the bibliographic record was checked.

1. W. Dobosiewicz. Sorting by distributive partitioning. Information Processing Letters 7(1), 1978. [doi:10.1016/0020-0190(78)90028-5](https://doi.org/10.1016/0020-0190%2878%2990028-5). Secondary: [NIST dictionary entry](https://xlinux.nist.gov/dads/HTML/distributivePartitioningSort.html).
2. S. J. Ross. The Spreadsort high-performance general-case sorting algorithm. PDPTA, 2002. [PDF](https://live.boost.org/doc/libs/1_74_0/libs/sort/doc/papers/original_spreadsort06_2002.pdf). Full.
3. Boost.Sort 1.74, `float_sort`. [Documentation](https://www.boost.org/doc/libs/1_74_0/libs/sort/doc/html/sort/single_thread/spreadsort/sort_hpp/float_sort.html). Full.
4. L. V. Kale, S. Krishnan. A comparison based parallel sorting algorithm. ICPP, 1993. Secondary: [5].
5. V. Harsh, L. Kale, E. Solomonik. Histogram sort with sampling. SPAA, 2019. [doi:10.1145/3323165.3323184](https://doi.org/10.1145/3323165.3323184), [arXiv:1803.01237](https://arxiv.org/abs/1803.01237). Full.
6. W. D. Frazer, A. C. McKellar. Samplesort: a sampling approach to minimal storage tree sorting. Journal of the ACM 17(3), 1970. [doi:10.1145/321592.321600](https://doi.org/10.1145/321592.321600). Record. Description from [8].
7. P. Sanders, S. Winkel. Super scalar sample sort. ESA, 2004. [doi:10.1007/978-3-540-30140-0_69](https://doi.org/10.1007/978-3-540-30140-0_69). Secondary: [8].
8. M. Axtmann, S. Witt, D. Ferizovic, P. Sanders. Engineering in-place (shared-memory) sorting algorithms. ACM Transactions on Parallel Computing 9(1), 2022. [doi:10.1145/3505286](https://doi.org/10.1145/3505286), [arXiv:2009.13569](https://arxiv.org/abs/2009.13569). Full.
9. M. Cho, D. Brand, R. Bordawekar, U. Finkler, V. Kulandaisamy, R. Puri. PARADIS: an efficient parallel algorithm for in-place radix sort. PVLDB 8(12), 2015. [doi:10.14778/2824032.2824050](https://doi.org/10.14778/2824032.2824050). Abstract and introduction.
10. O. Obeya, E. Kahssay, E. Fan, J. Shun. Theoretically-efficient and practical parallel in-place radix sorting. SPAA, 2019. [doi:10.1145/3323165.3323198](https://doi.org/10.1145/3323165.3323198). Abstract.
11. X. Dong, L. Dhulipala, Y. Gu, Y. Sun. Parallel integer sort: theory and practice. PPoPP, 2024. [doi:10.1145/3627535.3638483](https://doi.org/10.1145/3627535.3638483), [arXiv:2401.00710](https://arxiv.org/abs/2401.00710). Abstract and introduction.
12. E. Stehle, H.-A. Jacobsen. A memory bandwidth-efficient hybrid radix sort on GPUs. SIGMOD, 2017. [doi:10.1145/3035918.3064043](https://doi.org/10.1145/3035918.3064043), [arXiv:1611.01137](https://arxiv.org/abs/1611.01137). Full.
13. A. Adinets, D. Merrill. Onesweep: a faster least significant digit radix sort for GPUs. 2022. [arXiv:2206.01784](https://arxiv.org/abs/2206.01784). Full.
14. A. Kristo, K. Vaidya, U. Cetintemel, S. Misra, T. Kraska. The case for a learned sorting algorithm. SIGMOD, 2020. [doi:10.1145/3318464.3389752](https://doi.org/10.1145/3318464.3389752). Secondary: [15].
15. I. Carvalho, R. Lawrence. LearnedSort as a learning-augmented SampleSort: analysis and parallelization. SSDBM, 2023. [doi:10.1145/3603719.3603731](https://doi.org/10.1145/3603719.3603731), [arXiv:2307.08637](https://arxiv.org/abs/2307.08637). Full.
16. HdrHistogram. [README](https://github.com/HdrHistogram/HdrHistogram). Full.
