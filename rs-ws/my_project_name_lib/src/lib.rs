//! Example library crate for the project template.

/// Adds two numbers together.
///
/// # Parameters
/// - `left`: A `u64` number.
/// - `right`: A `u64` number.
///
/// # Returns
/// A `u64` number that is the sum of `left` and `right`.
///
/// # Examples
///
/// ```rust
/// let result: u64 = my_project_name_lib::add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
