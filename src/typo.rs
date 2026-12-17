// SPDX-License-Identifier: MIT OR Apache-2.0
//! The nearest known name to a mistyped one, shared by the modules that report an unknown name.

/// The closest of `known` to `unknown` by edit distance, if close enough to be a likely typo.
pub(crate) fn suggestion<'a>(
    unknown: &str,
    known: impl Iterator<Item = &'a str>,
) -> Option<String> {
    let limit = (unknown.chars().count() / 3).max(2);
    known
        .map(|k| (edit_distance(unknown, k), k))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, k)| k.to_owned())
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_distance_counts_each_insert_delete_and_substitution_once() {
        assert_eq!(edit_distance("abc", "abcdef"), 3, "three insertions");
        assert_eq!(edit_distance("abcdef", "abc"), 3, "three deletions");
        assert_eq!(edit_distance("abc", "abd"), 1, "one substitution");
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("", "abc"), 3);
        assert_eq!(edit_distance("abc", ""), 3);
        assert_eq!(edit_distance("same", "same"), 0);
    }

    #[test]
    fn the_limit_is_a_third_of_the_name_and_at_least_two() {
        // Nine characters: the limit is 3, so a name 3 edits away is suggested and one 4 edits away is not.
        let near = Some("abcdefxyz".to_owned());
        assert_eq!(suggestion("abcdefghi", ["abcdefxyz"].into_iter()), near);
        assert_eq!(suggestion("abcdefghi", ["abcdewxyz"].into_iter()), None);
        // Short names: the limit is 2.
        assert_eq!(
            suggestion("port", ["prt"].into_iter()),
            Some("prt".to_owned())
        );
        assert_eq!(suggestion("port", ["pxxx"].into_iter()), None);
    }

    #[test]
    fn the_closest_known_name_wins() {
        let known = ["collar", "color"];
        assert_eq!(
            suggestion("colur", known.into_iter()),
            Some("color".to_owned())
        );
    }
}
