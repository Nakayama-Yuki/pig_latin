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
        let rest_of_word = &word[1..];
        format!("{}-{}ay", rest_of_word, first_char)
    }
}

// 文字が母音かどうかを判定する関数
fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U')
}