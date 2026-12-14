# Deliverable 7 – Stick Divisions (CSES 1161)

## 1. Problem Description

The task is to divide one stick into smaller sticks with the given lengths while keeping the total cutting cost as small as possible.

The input contains the total length of the original stick, followed by the number of smaller sticks and their lengths. Every time we cut a stick, the cost is equal to the length of the stick before the cut.

For example, if the original stick has length `8` and the required pieces have lengths `2`, `3` and `3`, we can first combine the pieces of length 2 and 3. This gives a stick of length 5 and costs 5. We then combine it with the remaining piece of length 3, which costs 8.

The total cost is:

```text
5 + 8 = 13
```

The main challenge is deciding which sticks to combine first. Combining the two shortest sticks each time gives the minimum total cost.

## 2. Algorithms

I implemented two different algorithms to solve this problem. Both use the same approach of combining the two shortest sticks, but they use different data structures to find them.

### Algorithm 1 – Min Heap

This is my main solution.

I use Rust's `BinaryHeap` together with `Reverse` to create a Min Heap. A normal `BinaryHeap` returns the largest value first, but `Reverse` changes the ordering so that the smallest length is returned first.

First, the `min_cost_heap()` function inserts all stick lengths into the heap. Then it repeatedly removes the two smallest lengths using `pop()`.

I add these two lengths together and add the combined length to `total_cost`. The combined stick is then inserted back into the heap using `push()`.

The process continues until only one stick remains. At that point, all required cuts have been made and `total_cost` contains the minimum total cost.

### Algorithm 2 – BTreeMap

The second algorithm uses a `BTreeMap` instead of a heap.

A `BTreeMap` stores its keys in sorted order. I use the stick length as the key and store how many sticks have that length as the value. This also handles cases where several sticks have the same length.

The `take_smallest()` function gets the smallest length from the map. If there is only one stick with that length, it removes the entry. Otherwise, it decreases the frequency by one.

The `min_cost_btreemap()` function takes the two smallest lengths, combines them, adds the result to `total_cost` and inserts the combined length back into the map.

It repeats the same process until one stick remains. I implemented this approach so I could compare the Min Heap with another data structure that keeps its values sorted.

## 3. Correctness

Both algorithms follow the same greedy approach. At every step, they select the two shortest available sticks and combine them. This is the choice that minimises the total cost of combining the pieces.

In the Min Heap implementation, `Reverse` makes sure that the two smallest lengths are removed first. In the BTreeMap implementation, the keys are already sorted, so `take_smallest()` can select the smallest available length.

After combining two sticks, both algorithms add the combined length to the total cost and make the new stick available for the next step. They continue until only one stick remains.

I also added unit tests for the example, one stick, equal lengths, different lengths and several other inputs. The benchmark checks the result of both algorithms against the expected output from each CSES test file before measuring their execution times.

## 4. Time and Space Complexity

Let `n` be the number of smaller sticks.

- Min Heap: O(n log n) time. Each merge removes two elements and inserts one combined length. These operations take O(log n) time.
- BTreeMap: O(n log n) time. Inserting, removing and finding the smallest lengths take O(log n) time.
- Space complexity: O(n) for both algorithms because they store the stick lengths and the combined lengths.

Both algorithms use the same greedy approach and have the same time and space complexity, but their performance can differ depending on the input and the data structure operations.

## 5. Benchmark Results

I tested both algorithms using all six CSES test inputs downloaded through the provided template.

Each algorithm was measured seven times for every test case, after one warm-up run. I used the median execution time to reduce the effect of unusually high or low measurements.

The benchmark results were:

**Test case 1**
- Number of sticks: 10
- Minimum total cost: 34
- Min Heap: 0.001 ms
- BTreeMap: 0.001 ms

**Test case 2**
- Number of sticks: 4
- Minimum total cost: 19
- Min Heap: 0.000 ms
- BTreeMap: 0.001 ms

**Test case 3**
- Number of sticks: 200,000
- Minimum total cost: 17,689,280,000
- Min Heap: 23.878 ms
- BTreeMap: 3.951 ms

**Test case 4**
- Number of sticks: 44,720
- Minimum total cost: 15,203,897,688
- Min Heap: 4.286 ms
- BTreeMap: 12.250 ms

**Test case 5**
- Number of sticks: 190,186
- Minimum total cost: 17,289,317,645
- Min Heap: 34.971 ms
- BTreeMap: 38.200 ms

**Test case 6**
- Number of sticks: 199,999
- Minimum total cost: 17,224,083,559
- Min Heap: 37.316 ms
- BTreeMap: 47.025 ms

The results were different depending on the test case. The BTreeMap was much faster in test case 3, while the Min Heap was faster in test cases 4, 5 and 6. The first two test cases were very small, so their execution times were too short to show a useful difference at three decimal places. A displayed time of `0.000 ms` does not mean that the algorithm took no time. It means the measured time was below the displayed precision.

These results are from my machine, so they may be different on other computers. The benchmark shows that neither data structure was faster for every input in my tests.

## 6. Conclusion

In this deliverable, I implemented two approaches for finding the minimum cost of dividing a stick into smaller pieces.

The Min Heap is my main solution because it gives direct access to the two shortest stick lengths. The BTreeMap approach solves the same problem by keeping the lengths sorted and storing their frequencies.

Both algorithms produce the expected results. The benchmark results were mixed: the BTreeMap was faster on one large test case, while the Min Heap was faster on the other three large test cases.

Through this implementation, I gained more experience with priority queues, heaps, sorted maps and the greedy approach of combining the two shortest lengths first.
