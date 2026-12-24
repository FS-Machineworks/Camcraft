## #8430 - Count `Array` built-in callback steps under the top-level Boa budget

**Decided:** Add `crates/post/src/post/js_callbacks.rs` (`CALLBACK_GUARDS_JS`), loaded immediately after `BUILTIN_GUARDS_JS` in `js.rs`. It replaces callback-taking `Array` built-ins (`forEach`, `map`, `filter`, `some`, `every`, `find`, `findIndex`, `findLast`, `findLastIndex`, `flatMap`, `reduce`, `reduceRight`, `sort`, `toSorted`, and `Array.from` with a mapper) with ES-spec-faithful pure-JS implementations (stable merge sort for `sort`/`toSorted`, preserving the 16,384 item cap).

**Why:** Reading `boa_engine-0.21.1/src/vm/mod.rs` and `src/builtins/function/mod.rs` confirmed that `Script::evaluate_async_with_budget` counts every VM instruction executed on the top-level VM loop, and skips nested calls re-entered from native Rust built-ins (including `Function.prototype.call`/`apply` as well as native `Array` iterators). Running `Array` callback iteration in JS and invoking callbacks directly via a private `Symbol` slot (`invoke3`, never `fn.call`) keeps every instruction inside the callback (including the issue's `[0].forEach(function () { for (var j = 0; j < 1000; j++) f(); })` example, which invokes the callback only once) on the budgeted VM loop deterministically with zero new dependencies.

**Dropped:**
- Counting only how many times a callback is invoked: does not stop the `#8430` example where a single callback executes 900M loop iterations internally.
- Calling `fn.call(thisArg, ...)` inside the JS wrappers: `boa_engine-0.21.1`'s `Function.prototype.call` calls `func.call(...)` in Rust and bypasses `evaluate_async_with_budget`.
- Enabling Boa's `fuzz` feature: pulls in the new crate `arbitrary` (explicitly dropped in `#8341`).
- Wall-clock timeouts: rejected in `#8341` due to flakiness on busy machines.

**Remaining / Cost to change later:** Native Rust built-ins outside the `Array` family that re-enter `func.call(...)` (`Function.prototype.call`/`apply` called directly by user scripts, `String.prototype.replace`/`replaceAll` replacer functions, `JSON.parse` revivers, `JSON.stringify` replacers, getters/Proxy traps invoked from native code) remain outside `evaluate_async_with_budget` in Boa 0.21.1. If a future Boa version exposes a step budget across nested VM runs, `js_callbacks.rs` can be removed cleanly.
