/// The numbers of a dotted version (`9.4.3` gives 9, 4, 3), or `None` when it is not one. A suffix after `-` is left
/// out (`18.6.0-ee` gives 18, 6, 0). Versions compare by these numbers, so `9.4.3` is older than `10.0`.
pub fn version_numbers(version: &str) -> Option<Vec<u64>> {
    let numbers = version.split_once('-').map_or(version, |(numbers, _)| numbers);
    numbers.split('.').map(|part| part.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_numbers() {
        assert_eq!(version_numbers("9.4.3"), Some(vec![9, 4, 3]));
        assert_eq!(version_numbers("10.0"), Some(vec![10, 0]));
        assert_eq!(version_numbers("18.6.0-ee"), Some(vec![18, 6, 0]));
    }

    #[test]
    fn compares_by_number_not_by_text() {
        assert!(version_numbers("9.4.3") < version_numbers("10.0"));
        assert!(version_numbers("10.0") <= version_numbers("10.0.1"));
    }

    #[test]
    fn refuses_what_is_not_a_version() {
        for version in ["", "10.", "v10", "-ee"] {
            assert_eq!(version_numbers(version), None, "{version}");
        }
    }
}
