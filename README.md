<!--
SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz

SPDX-License-Identifier: CC-BY-4.0
-->

# pss — a Portable Stimulus Standard (PSS 3.1) toolchain in Rust

A PSS 3.1 front end and test generator, in development.

## PSS 3.1 support

The table shows how far each feature gets through the stages:

* **Parse**: the parser builds the syntax tree.
* **Check**: the HIR resolves names and checks types.
* **Generate**: the feature is elaborated, solved and used when generating
  tests.

Symbols: ✅ supported, 🟡 partly supported (see notes), ❌ not supported
yet, – not applicable. Numbers in parentheses are PSS 3.1 clauses; the rows
follow the order of the specification.

| Feature | Parse | Check | Generate | Notes |
|---|:-:|:-:|:-:|---|
| **Lexical conventions** (4) | | | | |
| Comments (4.1) | ❌ | – | – | |
| Identifiers, escaped identifiers (4.2, 4.3) | ❌ | – | – | |
| Keywords (4.4) | ❌ | – | – | |
| Numbers (4.6) | ❌ | – | – | |
| String literals, triple-quoted strings (4.7) | ❌ | – | – | |
| Aggregate literals (4.8) | ❌ | ❌ | ❌ | |
| **Data types** (7) | | | | |
| Integer types `bit`, `int` (7.2) | ❌ | ❌ | ❌ | |
| Value domains `in [...]` (7.2, 7.5) | ❌ | ❌ | ❌ | |
| Floating-point types (7.3) | ❌ | ❌ | ❌ | |
| `bool` (7.4) | ❌ | ❌ | ❌ | |
| Enumeration types (7.5) | ❌ | ❌ | ❌ | |
| Strings (7.6) | ❌ | ❌ | ❌ | |
| `chandle` (7.7) | ❌ | ❌ | ❌ | |
| Structs (7.8) | ❌ | ❌ | ❌ | |
| Arrays (7.9.2) | ❌ | ❌ | ❌ | |
| Lists (7.9.3) | ❌ | ❌ | ❌ | |
| Maps (7.9.4) | ❌ | ❌ | ❌ | |
| Sets (7.9.5) | ❌ | ❌ | ❌ | |
| Reference types `ref` (7.10) | ❌ | ❌ | ❌ | |
| `typedef` (7.11) | ❌ | ❌ | ❌ | |
| Casts (7.12) | ❌ | ❌ | ❌ | |
| Annotations (7.13) | ❌ | ❌ | ❌ | |
| **Operators and expressions** (8) | | | | |
| Constant expressions (8.2) | ❌ | ❌ | ❌ | |
| Assignment operators (8.3) | ❌ | ❌ | ❌ | |
| Arithmetic, relational, logical, bitwise, shift and conditional operators (8.5) | ❌ | ❌ | ❌ | |
| Set membership `in` (8.5.9) | ❌ | ❌ | ❌ | |
| Bit and part selects, indexing, sub-strings (8.6) | ❌ | ❌ | ❌ | |
| Evaluation rules for numeric expressions (8.7) | – | ❌ | ❌ | |
| **Modeling element types** (9) | | | | |
| Components, component instances (9.1) | ❌ | ❌ | ❌ | |
| Component references `comp`, mutable and pure components (9.1.5–9.1.7) | ❌ | ❌ | ❌ | |
| Actions, abstract actions (9.2) | ❌ | ❌ | ❌ | |
| Buffer, stream and state objects (9.3) | ❌ | ❌ | ❌ | |
| Resource objects, `lock`, `share` (9.4) | ❌ | ❌ | ❌ | |
| **Template types** (10) | ❌ | ❌ | ❌ | |
| **Action activities** (11) | | | | |
| Activity declarations (11.1) | ❌ | ❌ | ❌ | |
| Action traversal: `do`, handles, `with`, initializer lists (11.3.1) | ❌ | ❌ | ❌ | |
| Action handle arrays (11.3.2) | ❌ | ❌ | ❌ | |
| `sequence` (11.3.3) | ❌ | ❌ | ❌ | |
| `parallel` (11.3.4) | ❌ | ❌ | ❌ | |
| `schedule` (11.3.5) | ❌ | ❌ | ❌ | |
| Join specifications (11.3.6) | ❌ | ❌ | ❌ | |
| `atomic` (11.3.7) | ❌ | ❌ | ❌ | |
| `repeat` (11.4.1) | ❌ | ❌ | ❌ | |
| `repeat ... while` (11.4.2) | ❌ | ❌ | ❌ | |
| `foreach` (11.4.3) | ❌ | ❌ | ❌ | |
| `select` (11.4.4) | ❌ | ❌ | ❌ | |
| `if`/`else` (11.4.5) | ❌ | ❌ | ❌ | |
| `match` (11.4.6) | ❌ | ❌ | ❌ | |
| `replicate` (11.5.1) | ❌ | ❌ | ❌ | |
| Symbols (11.7) | ❌ | ❌ | ❌ | |
| Named sub-activities (11.8) | ❌ | ❌ | ❌ | |
| Activity `bind` (11.9) | ❌ | ❌ | ❌ | |
| Hierarchical flow and resource object binding (11.10, 11.11) | ❌ | ❌ | ❌ | |
| **Pools** (12) | | | | |
| Pool declarations (12.1) | ❌ | ❌ | ❌ | |
| Static `bind` directives (12.3) | ❌ | ❌ | ❌ | |
| `instance_id` of resources (12.4) | – | ❌ | ❌ | |
| `initial` of states (12.5) | – | ❌ | ❌ | |
| **Randomization** (13) | | | | |
| Member constraints, expression constraints (13.1.1, 13.1.5) | ❌ | ❌ | ❌ | |
| Dynamic constraints (13.1.1) | ❌ | ❌ | ❌ | |
| Generic constraints (13.1.2) | ❌ | ❌ | ❌ | |
| Constraint inheritance (13.1.3) | ❌ | ❌ | ❌ | |
| In-line `with` constraints (13.1.4) | ❌ | ❌ | ❌ | |
| Implication `->` (13.1.6) | ❌ | ❌ | ❌ | |
| `if`/`else` constraints (13.1.7) | ❌ | ❌ | ❌ | |
| `foreach` constraints (13.1.8) | ❌ | ❌ | ❌ | |
| `forall` constraints (13.1.9) | ❌ | ❌ | ❌ | |
| `unique` (13.1.10) | ❌ | ❌ | ❌ | |
| `default` value constraints (13.1.11) | ❌ | ❌ | ❌ | |
| `soft` constraints (13.1.12) | ❌ | ❌ | ❌ | |
| `dist` (13.1.13) | ❌ | ❌ | ❌ | |
| Scheduling constraints (13.2) | ❌ | ❌ | ❌ | |
| Sequencing constraints on states, `prev` (13.3) | ❌ | ❌ | ❌ | |
| `rand` attributes (13.4.1) | ❌ | ❌ | ❌ | |
| Randomization of lists (13.4.2) | – | ❌ | ❌ | |
| `randomize` statements (13.4.6) | ❌ | ❌ | ❌ | |
| **Action inferencing** (14) | – | – | ❌ | |
| **Data coverage** (15) | | | | |
| Covergroup declarations and instances (15.1, 15.2) | ❌ | ❌ | ❌ | |
| Coverpoints and bins (15.3) | ❌ | ❌ | ❌ | |
| Crosses (15.4) | ❌ | ❌ | ❌ | |
| Coverage options (15.5) | ❌ | ❌ | ❌ | |
| Sampling, per-type and per-instance collection (15.6, 15.7) | – | ❌ | ❌ | |
| **Behavioral coverage** (16) | | | | |
| `cover` statements (16.1, 16.3) | ❌ | ❌ | ❌ | |
| Monitors (16.1–16.6) | ❌ | ❌ | ❌ | |
| **Inheritance, extension and overrides** (17) | | | | |
| Type inheritance (17.1) | ❌ | ❌ | ❌ | |
| `extend` (17.2, 17.3) | ❌ | ❌ | ❌ | |
| Access protection (17.4) | ❌ | ❌ | – | |
| `override` (17.5) | ❌ | ❌ | ❌ | |
| **Source organization** (18) | | | | |
| Packages, nested packages, `import` (18.1) | ❌ | ❌ | ❌ | |
| Package aliases (18.1.4) | ❌ | ❌ | ❌ | |
| Declaration order, name resolution (18.2, 18.3) | – | ❌ | – | |
| **Conditional code processing** (19) | | | | |
| `compile if` (19.2) | ❌ | ❌ | ❌ | |
| `compile has` (19.3) | ❌ | ❌ | ❌ | |
| `compile assert` (19.4) | ❌ | ❌ | ❌ | |
| **Test realization** (20) | | | | |
| Solve-time exec blocks `init_down`, `init_up`, `pre_solve`, `post_solve`, `pre_body` (20.1, 13.4.12) | ❌ | ❌ | ❌ | |
| Target exec blocks `body`, `run_start`, `run_end`, `header`, `declaration` (20.1) | ❌ | ❌ | ❌ | |
| Function declarations, parameters, `pure` (20.2) | ❌ | ❌ | ❌ | |
| Native PSS functions (20.3) | ❌ | ❌ | ❌ | |
| Imported functions and classes (20.4.1, 20.4.3) | ❌ | ❌ | ❌ | |
| Exported functions and actions (20.4.2, 20.10) | ❌ | ❌ | ❌ | |
| Target-template exec blocks `{{...}}`, `{% ... %}` (20.5, 4.7.1) | ❌ | ❌ | ❌ | |
| `exec file` (20.5.2) | ❌ | ❌ | ❌ | |
| Target-template functions (20.6) | ❌ | ❌ | ❌ | |
| Procedural statements (20.7) | ❌ | ❌ | ❌ | |
| Blocking calls and concurrent execution (20.8) | – | ❌ | ❌ | |
| **PSS core library** (21) | | | | |
| String formatting, `print`, `message` (21.1) | – | ❌ | ❌ | |
| File operations, error reporting (21.2, 21.3) | – | ❌ | ❌ | |
| Executors (21.7) | – | ❌ | ❌ | |
| Address spaces, allocation, data layout and access (21.10–21.13) | – | ❌ | ❌ | |
| Registers (21.14) | – | ❌ | ❌ | |
| Other core library packages (21.4–21.6, 21.8, 21.9) | – | ❌ | ❌ | |
