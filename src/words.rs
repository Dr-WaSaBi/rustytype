use rand::seq::SliceRandom;
use rand::thread_rng;
use rand::Rng;

pub const WORD_LIST: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "it",
    "for", "not", "on", "with", "he", "as", "you", "do", "at", "this",
    "but", "his", "by", "from", "they", "we", "say", "her", "she", "or",
    "an", "will", "my", "one", "all", "would", "there", "their", "what",
    "so", "up", "out", "if", "about", "who", "get", "which", "go", "me",
    "when", "make", "can", "like", "time", "no", "just", "him", "know",
    "take", "people", "into", "year", "your", "good", "some", "could",
    "them", "see", "other", "than", "then", "now", "look", "only", "come",
    "its", "over", "think", "also", "back", "after", "use", "two", "how",
    "our", "work", "first", "well", "way", "even", "new", "want", "any",
    "these", "give", "day", "most", "us", "great", "between", "need",
    "large", "often", "hand", "high", "place", "hold", "turn", "while",
    "help", "follow", "came", "show", "form", "small", "set", "put",
    "end", "home", "read", "right", "much", "where", "done", "try",
    "move", "same", "tell", "does", "being", "both", "each", "those",
    "feel", "seem", "ask", "point", "city", "play", "small", "number",
    "off", "always", "next", "open", "seem", "together", "white", "children",
    "begin", "walk", "example", "ease", "paper", "group", "always", "music",
    "those", "both", "mark", "book", "letter", "until", "mile", "river",
    "car", "feet", "care", "second", "enough", "plain", "girl", "usual",
    "young", "ready", "above", "ever", "red", "list", "though", "feel",
    "talk", "bird", "soon", "body", "dog", "family", "direct", "pose",
    "leave", "song", "measure", "door", "product", "black", "short",
    "numeral", "class", "wind", "question", "happen", "complete", "ship",
    "area", "half", "rock", "order", "fire", "south", "problem", "piece",
    "told", "knew", "pass", "since", "top", "whole", "king", "space",
    "heard", "best", "hour", "better", "true", "during", "hundred",
    "five", "remember", "step", "early", "hold", "west", "ground",
    "interest", "reach", "fast", "verb", "sing", "listen", "six", "table",
    "travel", "less", "morning", "ten", "simple", "several", "vowel",
    "toward", "war", "lay", "against", "pattern", "slow", "center",
    "love", "person", "money", "serve", "appear", "road", "map", "rain",
    "rule", "govern", "pull", "cold", "notice", "voice", "unit", "power",
    "town", "fine", "drive", "lead", "cry", "dark", "machine", "note",
    "wait", "plan", "figure", "star", "box", "noun", "field", "rest",
    "able", "pound", "done", "beauty", "drive", "stood", "contain",
    "front", "teach", "week", "final", "gave", "green", "quick", "develop",
    "ocean", "warm", "free", "minute", "strong", "special", "mind",
    "behind", "clear", "tail", "produce", "fact", "street", "inch",
    "multiply", "nothing", "course", "stay", "wheel", "full", "force",
    "blue", "object", "decide", "surface", "deep", "moon", "island",
    "foot", "system", "busy", "test", "record", "boat", "common", "gold",
    "possible", "plane", "stead", "wonder", "laugh", "thousand", "ago",
];

pub fn generate_practice_words(keys: &[char], count: usize) -> Vec<String> {
    let mut rng = thread_rng();
    (0..count)
        .map(|_| {
            let len = rng.gen_range(3..=7usize);
            (0..len).map(|_| keys[rng.gen_range(0..keys.len())]).collect()
        })
        .collect()
}

pub fn generate_words(count: usize) -> Vec<String> {
    let mut rng = thread_rng();
    let mut words: Vec<String> = WORD_LIST
        .choose_multiple(&mut rng, count)
        .map(|w| w.to_string())
        .collect();
    if words.len() < count {
        while words.len() < count {
            let extra: Vec<String> = WORD_LIST
                .choose_multiple(&mut rng, count - words.len())
                .map(|w| w.to_string())
                .collect();
            words.extend(extra);
        }
    }
    words
}
