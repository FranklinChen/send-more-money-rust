# A guided tour

One small puzzle, solved in many ways, to show what each way of programming is good at.

**You need** basic Rust: loops, closures and iterators. Monads, coroutines, SMT solvers and proofs are explained as they come up.

**How to use it.** Each stop shows an idea on a tiny puzzle, then sends you to the real solver. The questions have hidden answers. Try to answer before you look: predicting and being wrong teaches more than reading.

| Stop | Idea | Solver |
| :--- | :--- | :--- |
| [1](#1-search-everything) | Search everything | [`naive`](../src/naive.rs) |
| [2](#2-change-the-data-structure) | Change the data structure | [`imperative`](../src/imperative.rs) |
| [3](#3-loops-as-values) | Loops as values: the list monad | [`monadic`](../src/monadic.rs) |
| [4](#4-give-the-pattern-a-syntax) | Give the pattern a syntax | [`monadic_syntax`](../src/monadic_syntax.rs) |
| [5](#5-pause-the-loop) | Pause the loop | [`generator`](../src/generator.rs) |
| [6](#6-share-the-work) | Share the work | [`parallel`](../src/parallel.rs) |
| [7](#7-describe-do-not-search) | Describe, do not search | [`z3_solver`](../src/z3_solver.rs) |
| [8](#8-search-less) | Search less | [`optimal`](../src/optimal.rs) |
| [9](#9-do-not-search-at-all) | Do not search at all | [`analytic`](../src/analytic.rs) |
| [10](#10-prove-it) | Prove it | [`proofs/`](../proofs) |

## Before you start: solve it by hand

```text
    S E N D
+   M O R E
-----------
  M O N E Y
```

Each letter is a different digit, and `S` and `M` are not zero. Take a few minutes with pencil and paper, even if you do not finish. Notice *what kind* of reasoning you do. You will not try a million combinations, and stops 1 to 7 will.

<details>
<summary>A hint to get going</summary>

Start at the left. `MONEY` has one more digit than `SEND` and `MORE`. Where can that extra digit come from, and how big can it be?

</details>

## The warm-up puzzle

Eight letters make for deep nesting that hides the ideas. The examples here use a puzzle with three:

```text
    M E
+   M E
-------
  B E E
```

The answer is `50 + 50 = 100`. In every example `ME` is `10 * m + e`, and `BEE` is `100 * b + 11 * e`.

All the Rust examples below are compiled and run by `cargo test`, so you can trust them and copy them.

## 1. Search everything

Try every combination and keep those that work.

```rust
let mut solutions = vec![];
for m in 1..=9 {
    for e in 0..=9 {
        if e == m {
            continue;
        }
        for b in 1..=9 {
            if b == m || b == e {
                continue;
            }
            let (me, bee) = (10 * m + e, 100 * b + 11 * e);
            if me + me == bee {
                solutions.push((m, e, b));
            }
        }
    }
}
assert_eq!(solutions, [(5, 0, 1)]);
```

Picture this as a **tree**. The first loop picks a branch for `M`, the next a branch for `E`, and each leaf is a full assignment. Nested loops walk the tree depth first.

**Question.** How many leaves does the tree have for `SEND + MORE = MONEY`?

<details>
<summary>Answer</summary>

1,451,520. Arranging 8 of 10 digits in order gives 10 × 9 × 8 × 7 × 6 × 5 × 4 × 3 = 1,814,400. Of those, `S = 0` rules out 9 × 8 × 7 × 6 × 5 × 4 × 3 = 181,440, and `M = 0` rules out as many again. The two cannot overlap, because two letters cannot both be 0.

</details>

**Read next:** [`naive`](../src/naive.rs). It is the control for the experiments that follow.

## 2. Change the data structure

The search keeps asking "is this digit taken?" The `naive` solver scans an array. A set of digits also fits in the bits of one integer, with bit `i` set when digit `i` is taken:

```rust
let taken: u16 = (1 << 5) | (1 << 0); // the set {0, 5}
assert_eq!(taken, 0b10_0001);

let contains = |digit: u16| taken & (1 << digit) != 0;
assert!(contains(5));
assert!(!contains(1));
```

The test is now one machine operation, however many digits are taken.

**Question.** Scanning takes O(n) steps and the bitmask O(1). How much faster do you expect the whole search to be?

<details>
<summary>Answer</summary>

It is not measurably faster. Here `n` is at most 7, and the compiler knows the length of each array, so a scan was already cheap. Big O describes growth as `n` gets large. It says nothing about small, fixed sizes. Measure before you optimize.

</details>

The bitmask has another advantage. The set is a small copyable value, so each loop level keeps its own. Going back up a level needs no "undo" step, and a missing undo is a classic backtracking bug.

**Read next:** [`imperative`](../src/imperative.rs), and `DigitSet` in [`utils`](../src/utils.rs).

## 3. Loops as values

A loop is something the program *does*. An iterator is a loop that you can *hold*: store it, pass it on, combine it with others. `flat_map` combines them, and it is what a nested loop becomes:

```rust
let solutions = (1..=9).flat_map(|m| {
    (0..=9).filter(move |&e| e != m).flat_map(move |e| {
        (1..=9)
            .filter(move |&b| b != m && b != e)
            .filter(move |&b| 2 * (10 * m + e) == 100 * b + 11 * e)
            .map(move |b| (m, e, b))
    })
});
assert_eq!(solutions.collect::<Vec<_>>(), [(5, 0, 1)]);
```

Each part of the loop version has a counterpart:

| Loops | Iterators |
| :--- | :--- |
| `for m in xs { .. }` around more loops | `xs.flat_map(\|m\| ..)` |
| `if bad { continue; }` | an iterator with no items, or `filter` |
| `solutions.push(x)` | an iterator with one item |

Why `flat_map` and not `map`? For each `m`, the inner search gives a *list* of answers. `map` would give a list of lists. `flat_map` joins them into one.

**This is the list monad.** A monad is a type of computation with two operations: one wraps a plain value, and one feeds each result into the next step.

| Idea | Haskell | Here |
| :--- | :--- | :--- |
| Wrap one value | `return` | `ret(x)` |
| Feed each result to the next step | `>>=` ("bind") | `flat_map` |
| No results | `mzero` | `mzero()` |
| Continue only if true | `guard` | `when(condition, \|\| ..)` |

For lists, "a computation" means *a choice with several possible outcomes*. Bind says "for each outcome so far, carry on". That is why searching suits it so well. Other monads give "carry on" other meanings: with `Option`, bind is `and_then`, and it means "carry on unless something was missing".

**Question.** What does the program do if you delete `.collect::<Vec<_>>()` and just drop `solutions`?

<details>
<summary>Answer</summary>

Nothing at all. Iterators are lazy: they describe a search, and only asking for items runs it.

</details>

**Read next:** [`iter_monad`](../src/iter_monad.rs), which is tiny and states the monad laws, then [`monadic`](../src/monadic.rs).

## 4. Give the pattern a syntax

Every `flat_map` indents the rest of the program one more level. Haskell avoids this with `do`-notation. A Rust macro can do the same:

```rust
use send_more_money::iter_monad::ret;
use send_more_money::mdo;

let solutions = mdo! {
    m =<< 1..=9;
    e =<< (0..=9).filter(move |&e| e != m);
    b =<< (1..=9).filter(move |&b| b != m && b != e);
    when 2 * (10 * m + e) == 100 * b + 11 * e;
    ret ret((m, e, b))
};
assert_eq!(solutions.collect::<Vec<_>>(), [(5, 0, 1)]);
```

Read `=<<` as "is one of". Compare the first three lines with the three `for` lines in stop 1. We have come full circle: it looks like loops again, but it is an expression with a value.

**Question.** Is there a runtime cost for this convenience?

<details>
<summary>Answer</summary>

No. A macro is expanded before the program is compiled, and this one expands to the `flat_map` calls from stop 3.

</details>

**Read next:** [`monadic_syntax`](../src/monadic_syntax.rs), then [`monad_macro`](../src/monad_macro.rs), which expands an example step by step.

## 5. Pause the loop

Iterators are lazy but turn your code inside out. Loops read well but run to the end once started. A **coroutine** has both: it is written as a loop, and it can stop halfway and hand over a value.

```rust
use genawaiter::rc::Gen;

let mut solutions = Gen::new(|co| async move {
    for m in 1..=9 {
        for e in (0..=9).filter(|&e| e != m) {
            for b in (1..=9).filter(|&b| b != m && b != e) {
                if 2 * (10 * m + e) == 100 * b + 11 * e {
                    co.yield_((m, e, b)).await; // Pause here.
                }
            }
        }
    }
})
.into_iter();

assert_eq!(solutions.next(), Some((5, 0, 1))); // M = 6 to 9 are not tried yet.
assert_eq!(solutions.next(), None); // Now they are.
```

Pausing means saving every local variable and the place to resume. For stop 3 you built that state yourself out of closures. Here the compiler builds it, using the same machinery it has for `async` functions. There is no network and no `async` runtime here: `await` just means "pause".

**Question.** When is this worth more than the plain loops?

<details>
<summary>Answer</summary>

When the caller may stop early, when there are too many results to hold in memory, or when handling results as they arrive matters. For one solution that is always collected, it is only a matter of style.

</details>

**Read next:** [`generator`](../src/generator.rs).

## 6. Share the work

The branches of the search tree never talk to each other, so different threads can take different branches:

```rust
use rayon::prelude::*;

let solutions: Vec<(u32, u32, u32)> = (1..=9u32)
    .into_par_iter() // The only change that matters.
    .flat_map_iter(|m| {
        (0..=9).filter(move |&e| e != m).flat_map(move |e| {
            (1..=9)
                .filter(move |&b| b != m && b != e)
                .filter(move |&b| 2 * (10 * m + e) == 100 * b + 11 * e)
                .map(move |b| (m, e, b))
        })
    })
    .collect();
assert_eq!(solutions, [(5, 0, 1)]);
```

There is no lock and no shared list. Each branch produces its own results, and `rayon` joins them in order. Code written as "combine these values" is easier to run in parallel than code written as "modify this list".

**Question.** With 16 cores, how much faster can this get? Is that the best improvement available?

<details>
<summary>Answer</summary>

At most 16 times, and in practice about 8 ([measurements](../PERFORMANCE.md)). More cores divide the work by a constant. Stop 8 removes the work.

</details>

**Read next:** [`parallel`](../src/parallel.rs), which explains how large to make each task.

## 7. Describe, do not search

So far we have said *how* to look. An SMT solver lets us say *what* we want. ("SMT" is short for *satisfiability modulo theories*: logic, plus knowledge of things such as integers.)

```rust
use z3::ast::{Ast, Int};
use z3::{SatResult, Solver};

let solver = Solver::new();
let [m, e, b] = ["M", "E", "B"].map(Int::new_const); // Unknowns, not values.
let int = Int::from_u64;

for letter in [&m, &e, &b] {
    solver.assert(letter.ge(int(0)));
    solver.assert(letter.le(int(9)));
}
solver.assert(m.ge(int(1)));
solver.assert(b.ge(int(1)));
solver.assert(Int::distinct(&[&m, &e, &b]));
solver.assert((int(2) * (int(10) * &m + &e)).eq(int(100) * &b + int(11) * &e));

assert_eq!(solver.check(), SatResult::Sat); // There is an answer...
solver.assert(m.eq(int(5)).not());
assert_eq!(solver.check(), SatResult::Unsat); // ...and none with another M.
```

There is no loop over digits. `m + e` does not add anything: it builds a *formula*. `check` then asks whether any values make all the formulas true.

`Unsat` is a remarkable answer. It does not mean "I did not find one". It means "I have proved there is none". The full solver relies on this to know that its list is complete.

There is a third answer, `Unknown`, when Z3 gives up. Treating that as "no more solutions" would be a serious bug, so here it is an error, and the type of `solve` says so.

**Question.** This is slower than plain loops for our puzzle. Why would anyone use it?

<details>
<summary>Answer</summary>

Add a rule, such as "`R` is even" or "`D` is greater than `Y`". Here that is one more `assert`, and the solver decides how to exploit it. In a hand-written search you must decide where to check each rule, and you decide again when the rules change. With hundreds of interacting rules, you will not do better by hand.

</details>

**Read next:** [`z3_solver`](../src/z3_solver.rs).

## 8. Search less

Stops 1 to 6 visit the same tree. They pick *every* letter and only then look at the sum. You did not work that way on paper: you used one column at a time. Here are the columns of the warm-up, where `c1` and `c2` are carries, each 0 or 1:

```text
  units:      E + E       = E + 10·c1
  tens:       M + M + c1  = E + 10·c2
  hundreds:   c2          = B
```

Now guess the *carries*, and compute the letters:

```rust
let mut solutions = vec![];
for c1 in 0..=1 {
    let e = 10 * c1; // Units: E = 10·c1.
    if e > 9 {
        continue; // Not a digit. Everything below this guess is skipped.
    }
    for c2 in 0..=1 {
        let doubled_m = e + 10 * c2 - c1; // Tens, solved for M + M.
        let (m, b) = (doubled_m / 2, c2);
        let distinct = m != e && b != e && m != b;
        if doubled_m % 2 == 0 && m != 0 && b != 0 && distinct {
            solutions.push((m, e, b));
        }
    }
}
assert_eq!(solutions, [(5, 0, 1)]);
```

Two ideas do the work:

1. **Prune.** Check each rule as soon as you know enough. One failure high in the tree removes everything below it.
2. **Compute instead of guessing.** If an equation fixes a letter, do not loop over it.

**Question.** For `SEND + MORE = MONEY`, brute force checks 1,451,520 full assignments. How many times does the column search reach its last check, the units column?

<details>
<summary>Answer</summary>

20. The [`optimal`](../src/optimal.rs) documentation shows the whole search in one small table.

</details>

This is the main lesson of the project. Data structures, notation, laziness and cores changed the running time by small factors, or not at all. Using what we know about the problem changed it by tens of thousands.

**Read next:** [`optimal`](../src/optimal.rs).

## 9. Do not search at all

Push the column reasoning to its end and there is nothing left to try. The warm-up falls in three lines:

1. Units: `E = 10·c1`, and `E` is a digit, so `E = 0` and `c1 = 0`.
2. Tens: `2·M = 10·c2`, and `M` is not 0, so `c2 = 1` and `M = 5`.
3. Hundreds: `B = c2 = 1`.

The full puzzle takes five steps. The program only needs to state the answer.

**Question.** Is that cheating?

<details>
<summary>Answer</summary>

It moves the work from the computer to you, and from every run to once. Compilers do this when they evaluate constants. It has costs, though. The program works for one puzzle only, and nothing in the code shows that the answer is right. That is what the next stop is for.

</details>

**Read next:** [`analytic`](../src/analytic.rs). Work through the derivation with a pencil.

## 10. Prove it

How do you know there is only *one* answer? The derivation says so, but people make mistakes. The solvers agree, but programs have bugs. A proof checker is a program that accepts an argument only if every step follows.

Here is the three-line derivation in [Verus](https://github.com/verus-lang/verus), from [proofs/warm_up.rs](../proofs/warm_up.rs):

```text
proof fn solution_is_unique(m: int, e: int, b: int)
    requires
        solves(m, e, b),
    ensures
        m == 5 && e == 0 && b == 1,
{
    assert(e == 0);  // Units
    assert(m == 5);  // Tens
    assert(b == 1);  // Hundreds
}
```

`requires` is what we assume, `ensures` is what we claim, and each `assert` is a step to be checked. This function never runs. It covers *all* integers, not a sample.

Compare three kinds of evidence:

| | What it covers | What it tells you |
| :--- | :--- | :--- |
| A test | The inputs you chose | It works for these |
| [Kani](../src/proofs.rs) | Every input, up to a size limit | It works, but not why |
| [Verus](../proofs/uniqueness.rs) | Every input | It works, and here is the argument |

**Question.** A proof has been accepted. What can still be wrong?

<details>
<summary>Answer</summary>

The claim itself. If `solves` stated the wrong rules, we would have a perfect proof about the wrong puzzle. If the rules contradicted each other, then *anything* would follow from them. That is why each file also proves that the solution obeys the rules. Read the definitions with more care than the proofs.

</details>

**Read next:** [proofs/warm_up.rs](../proofs/warm_up.rs), then [proofs/uniqueness.rs](../proofs/uniqueness.rs) next to the derivation in [`analytic`](../src/analytic.rs), then [src/proofs.rs](../src/proofs.rs).

## A thread that runs through it all: types

Every solver has the same type, and that type carries promises that would otherwise be comments:

- `Digit` has ten variants, so a digit of 12 cannot exist.
- `DistinctDigits` can only be made from a list without repeats, so no solver has to check.
- `Infallible` as the error type means "cannot fail", and the compiler believes it: `let Ok(x) = ...` needs no error case.

This is often called "make illegal states unrepresentable". Read [`types`](../src/types.rs) to see how.

## Exercises

From easiest to hardest. The answers were checked by running them.

1. **Break a rule.** Copy the loops from `naive` and allow leading zeros. How many solutions are there now? What do the new ones have in common?

   <details>
   <summary>Answer</summary>

   25. The 24 new ones all have `M = 0`. For example, `2817 + 0368 = 03185`. With `M = 0` there is no carry into the last column, which loses the fact that made the puzzle easy.

   </details>

2. **Spot the waste.** In `naive`, the innermost loop tries every `Y`. Once `D` and `E` are known, what must `Y` be? Remove that loop in your copy and time it.

   <details>
   <summary>Hint</summary>

   `Y` is the last digit of `D + E`. This is the first step from stop 1 towards stop 8.

   </details>

3. **Use the monad for something else.** Find all right triangles with whole-number sides up to 20, using `mdo!`.

   <details>
   <summary>Answer</summary>

   ```rust
   use send_more_money::iter_monad::ret;
   use send_more_money::mdo;

   let triples: Vec<(u32, u32, u32)> = mdo! {
       a =<< 1..=20u32;
       b =<< a..=20;
       c =<< b..=20;
       when a * a + b * b == c * c;
       ret ret((a, b, c))
   }
   .collect();
   assert_eq!(triples.len(), 6);
   assert_eq!(triples[0], (3, 4, 5));
   ```

   </details>

4. **Solve another puzzle.** Write a column search for `TWO + TWO = FOUR`. Unlike ours, it has more than one answer. How many?

   <details>
   <summary>Answer</summary>

   Seven: `TWO` can be 734, 765, 836, 846, 867, 928 or 938.

   </details>

5. **Question the proof.** In a copy of `proofs/uniqueness.rs`, delete one `assert` line and run Verus. Then delete more. Which steps does Verus need? Next, put them back and change one to something false.

   <details>
   <summary>Answer</summary>

   It needs none of them. For a puzzle this small, its solver finds the whole argument alone, and the theorem is accepted with an empty body. The steps are there for *us*. They are still checked, though: a false step is rejected, even if the theorem is true. In larger proofs the steps stop being optional, because the solver needs them to find its way.

   </details>

6. **Abstract over the monad.** Finish [`fp_library`](../src/fp_library.rs), the tenth solver. It is unimplemented on purpose, and has no answer here.

## Glossary

| Term | Meaning here |
| :--- | :--- |
| Alphametic | A sum in which letters stand for digits |
| Backtracking | Extending a partial answer step by step, and going back when it cannot work |
| Carry | The 1 passed to the next column when a column adds up to 10 or more |
| Constraint | A rule that an answer must obey |
| Control | The version you compare against, equal in all respects but one |
| Coroutine | A function that can pause and resume |
| Lazy | Computed only when asked for |
| Model | In SMT, values for the unknowns that satisfy every constraint |
| Monad | A type of computation with a way to wrap a value and a way to chain steps |
| Pruning | Abandoning part of a search because no answer can be in it |
| Search space | All the candidates a search might have to try |
| Vacuous | True only because the assumptions can never hold |
