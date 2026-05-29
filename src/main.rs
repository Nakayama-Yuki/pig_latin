// 英語の文字列をピッグラテンに変換する
use std::io;

fn main() {
    println!("英単語を入力してください:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("行の読み込みに失敗しました");
    let word = input.trim();
    let pig_latin_word = pig_latin(word);
    println!("ピッグラテン: {}", pig_latin_word);
}

fn pig_latin(word: &str) -> String {
    let first_char = word.chars().next().unwrap_or_default();
    // 最初の文字が母音の場合
    if is_vowel(first_char) {
        format!("{}-hay", word)
    // 最初の文字が子音の場合
    } else {
        // バイト単位ではなく文字単位でスライスする（UTF-8対応）
        let rest_of_word: String = word.chars().skip(1).collect();
        format!("{}-{}ay", rest_of_word, first_char)
    }
}

// 文字が母音かどうかを判定する関数
fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U')
}

#[cfg(test)]
mod tests {
    use super::pig_latin;

    #[test]
    fn converts_word_starting_with_consonant() {
        assert_eq!(pig_latin("hello"), "ello-hay");
    }

    #[test]
    fn converts_word_starting_with_vowel() {
        assert_eq!(pig_latin("apple"), "apple-hay");
    }

    #[test]
    fn handles_multibyte_characters_starting_with_consonant() {
        // UTF-8対応: バイト単位ではなく文字単位でスライスするので、
        // マルチバイト文字でもパニックが起きない
        let result = pig_latin("きつね");
        assert!(!result.is_empty());
    }

    #[test]
    fn handles_uppercase_vowel() {
        assert_eq!(pig_latin("Apple"), "Apple-hay");
    }
}