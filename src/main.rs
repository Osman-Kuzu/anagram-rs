use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::process;

fn normalize(token: &str) -> String {
    token
        .trim_matches(|character: char| {
            matches!(character, '.' | ',' | '\'' | '"' | '(' | ')' | '[' | ']')
        })
        .to_lowercase()
}

fn anagram_groups(input: &str) -> Vec<Vec<String>> {
    let mut seen = HashSet::new();
    let mut groups: BTreeMap<Vec<char>, Vec<String>> = BTreeMap::new();

    for token in input.split(|character: char| character.is_whitespace() || character == ',') {
        let word = normalize(token);
        if word.is_empty() || !seen.insert(word.clone()) {
            continue;
        }

        let mut letters: Vec<char> = word.chars().collect();
        letters.sort_unstable();
        groups.entry(letters).or_default().push(word);
    }

    let mut result: Vec<Vec<String>> = groups
        .into_values()
        .filter(|words| words.len() >= 2)
        .collect();

    for words in &mut result {
        words.sort_unstable();
    }
    result.sort_by(|left, right| left[0].cmp(&right[0]));
    result
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: anagram-rs <file>");
        process::exit(2);
    }

    let contents = fs::read_to_string(&args[1]).unwrap_or_else(|error| {
        eprintln!("anagram-rs: failed to read {}: {error}", args[1]);
        process::exit(1);
    });

    let groups = anagram_groups(&contents);
    if groups.is_empty() {
        println!("anagram-rs: none");
    } else {
        for words in groups {
            println!("{}", words.join(","));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::anagram_groups;

    #[test]
    fn groups_basic_anagrams() {
        assert_eq!(
            anagram_groups("listen silent enlist pencil"),
            vec![vec![
                "enlist".to_string(),
                "listen".to_string(),
                "silent".to_string()
            ]]
        );
    }

    #[test]
    fn normalizes_case_and_surrounding_punctuation() {
        assert_eq!(
            anagram_groups("(Listen), 'Silent.'"),
            vec![vec!["listen".to_string(), "silent".to_string()]]
        );
    }

    #[test]
    fn returns_no_groups_when_no_anagrams_exist() {
        assert!(anagram_groups("pencil banana").is_empty());
    }

    #[test]
    fn deduplicates_identical_normalized_words() {
        assert_eq!(
            anagram_groups("listen listen (LISTEN) silent silent"),
            vec![vec!["listen".to_string(), "silent".to_string()]]
        );
    }
}
