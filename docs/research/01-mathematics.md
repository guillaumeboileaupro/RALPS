# Mathematical foundations

For positive a<b and B bins, linear boundaries are a+(b-a)i/B and geometric boundaries are exp(log(a)+(log(b)-log(a))i/B). Both share endpoints; their deduplicated union has at most 2B-1 intervals. For log-uniform data F(x)=log(x/a)/log(b/a), geometric bins have equal probability. For uniform data linear bins have equal probability. Neither property generalizes to arbitrary distributions.

Placement on the union grid requires exact union counts. They can be counted directly or recovered from exact cumulative marginals over the same keys and stored boundaries; see Lemma 2c in METHOD.md. Once bounds are known, count union intervals in one scan and derive both marginals by summation. Bounds reduction is a separate operation. For signed data partition negative, zero and positive regions, reversing negative magnitude order. Nonfinite floating values use total-order fallback.

Let n_i be interval occupancy, C=n/(kp), p workers and k overdecomposition. CV=std(n_i)/mean(n_i). Maximum occupancy and predicted leaf cost are complementary metrics. Rank placement by pairwise comparisons is quadratic; ordered intervals avoid this cost. Proof: disjoint exhaustive intervals imply exact membership; prefix sums imply disjoint placement; sorted leaves imply sorted concatenation. Bounded recursion proves termination.
