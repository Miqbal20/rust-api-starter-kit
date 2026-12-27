/// Page number starting at 1.
pub fn page(value: Option<u32>) -> u32 {
    value.unwrap_or(1).max(1)
}

/// Page size: default 20, maximum 100.
pub fn per_page(value: Option<u32>) -> u32 {
    value.unwrap_or(20).clamp(1, 100)
}

pub fn offset(page: u32, per_page: u32) -> i64 {
    i64::from(page - 1) * i64::from(per_page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_defaults_and_limits() {
        assert_eq!((page(None), page(Some(0))), (1, 1));
        assert_eq!((per_page(None), per_page(Some(1000))), (20, 100));
        assert_eq!(offset(3, 20), 40);
    }
}
