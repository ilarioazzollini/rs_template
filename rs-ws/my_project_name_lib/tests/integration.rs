//! Example integration test for `my_project_name_lib`.

use my_project_name_lib::add;

#[test]
fn adds_from_outside_the_crate() {
    assert_eq!(add(40, 2), 42);
}
