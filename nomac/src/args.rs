//! Small helpers to read flags from an argument list.

/// Remove `name` from `args`. True when it was there.
pub fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == name) {
        args.remove(i);
        true
    } else {
        false
    }
}

/// Remove `name VALUE` from `args` and return VALUE. None when `name` is missing or last.
pub fn take_val(args: &mut Vec<String>, name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    if i + 1 < args.len() {
        let v = args.remove(i + 1);
        args.remove(i);
        Some(v)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_flags_and_values() {
        let mut a: Vec<String> = ["x", "--n", "5", "--f"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(take_flag(&mut a, "--f"));
        assert!(!take_flag(&mut a, "--f"));
        assert_eq!(take_val(&mut a, "--n").as_deref(), Some("5"));
        assert_eq!(a, vec!["x".to_string()]);
        let mut b = vec!["--n".to_string()];
        assert_eq!(take_val(&mut b, "--n"), None);
    }
}
