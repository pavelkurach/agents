# parallel-reduce-seed-not-identity
langs: any

When: `reduce`, `fold` or `aggregate` with a seed or combiner on a parallel or partitioned collection: a parallel Java `Stream`, Spark `fold`/`aggregate`, Rayon `reduce`, a map-reduce combiner.
Ask: Is the seed the identity of the operation (0 for `+`, empty for concatenation)? These APIs start every partition or split from the seed (Spark `fold` and `aggregate` also seed the final merge), so a seed such as `10` or a non-empty list is counted several times, and how many depends on the partitioning. Is the operation associative, so splitting does not change the result — not `-` or an average of averages? A parallel floating-point sum depends on the order of additions, so exact comparison of its result is unstable.
Not when: a sequential fold (Python `functools.reduce`, JS `Array.reduce`, Kotlin `fold`), which applies the seed once.
Report as: `<reduce>` uses seed `<seed>` / operation `<op>`, which is not an identity / not associative: the result changes with `<partition count / parallelism>`, `<n>` seeds counted on `<cluster / CPU count>`; fix: seed with the identity and add the initial value once after the reduce, or use an associative combine (sum and count, then divide).
