//@ [!lean] skip
#![feature(register_tool)]
#![register_tool(verify)]
//! Regression test for https://github.com/AeneasVerif/aeneas/issues/1459.
//!
//! Before the loop passes, a loop binds every variable in scope as an output, a tuple that the
//! loop does not use included. When a `let (p, q) = x` directly follows the loop and `x` is one of
//! these outputs, `merge_let_app_then_decompose_tuple` merges the destructure into the output
//! pattern of the loop, which then has a nested pattern. The passes which simplify and filter the
//! outputs of loops accept a variable or an ignored pattern for each output
//! (`simplify_loop_output_conts`, `filter_loop_useless_inputs_outputs_update_loop_body`): the
//! translation stops with an internal error.

/// A field of a tuple parameter, read after a loop which does not use the tuple.
pub fn field_after_loop(b: (u32, u32), n: u32) -> u32 {
    let mut k = 0;
    while k < n {
        k += 1;
    }
    b.0
}

/// The example of the issue: the loop updates the tuple. It runs five times, not four: four
/// swaps give the input back, and a guard could not tell whether the loop ran.
pub fn read_field(mut acc: (u32, u32)) -> u32 {
    let mut i = 0;
    while i < 5 {
        acc = (acc.1, acc.0);
        i += 1;
    }
    acc.0
}

/// The same with a `for` loop, run an odd number of times.
pub fn read_field_for(mut acc: (u32, u32)) -> u32 {
    for _ in 0..3 {
        acc = (acc.1, acc.0);
    }
    acc.0
}

/// A nested tuple: two destructures in a row are merged.
pub fn nested_field(b: ((u32, u32), u32), n: u32) -> u32 {
    let mut k = 0;
    while k < n {
        k += 1;
    }
    (b.0).1
}

/// The tuple is read through a reference after two loops. `simplify_loop_output_conts` does not
/// reach the second loop: the nested pattern stops the filtering of the outputs instead.
pub fn destructure_after_loops(n: u32, a: &mut (u32, u32)) -> u32 {
    let mut i: u32 = 0;
    while i < n {
        i += 1;
    }
    let mut j: u32 = 0;
    while j < n {
        j += 1;
    }
    let (p, q) = *a;
    p + q
}

#[verify::test]
pub fn test_field_after_loop() {
    assert!(field_after_loop((3, 4), 2) == 3);
    assert!(field_after_loop((3, 4), 0) == 3);
}

#[verify::test]
pub fn test_read_field() {
    assert!(read_field((1, 2)) == 2);
}

#[verify::test]
pub fn test_read_field_for() {
    assert!(read_field_for((1, 2)) == 2);
}

#[verify::test]
pub fn test_nested_field() {
    assert!(nested_field(((1, 2), 3), 5) == 2);
}

#[verify::test]
pub fn test_destructure_after_loops() {
    let mut a = (3, 4);
    let r = destructure_after_loops(2, &mut a);
    assert!(r == 7 && a.0 == 3 && a.1 == 4);
}
