# Notes

Here is a brief summary of the design choices made during the implementation of the Dungeon Map Scribe:

* **Parsing:** Implemented the idiomatic functional approach using nested iterators (`lines().enumerate().map()`) and `collect::<Result<Vec<_>, _>>()?`. This cleanly propagates `ParseError`s while building the grid.
* **Validation:** To meet the requirement of returning all errors, the `validate` method strictly avoids the `?` operator. It checks all conditions sequentially and accumulates errors into a vector.
* **Reachability Analysis:** Chose an iterative Depth-First Search (DFS) using a standard `Vec` as a stack and a `HashSet` for visited positions. This avoids the overhead of importing and using `VecDeque`, while effectively mapping the connected components. Safe boundary checks are explicitly handled to prevent `usize` subtraction panics.
* **Testing:** Implemented 7 custom integration tests to cover edge cases such as 1D wide maps, exact report string matching, disconnected regions, and Windows `\r\n` line endings.