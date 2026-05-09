//! Static word list, sentence corpus, and the three generation functions that
//! produce the word sequence for each test mode.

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

pub const SENTENCE_LIST: &[&str] = &[
    "The quick brown fox jumps over the lazy dog.",
    "She sells seashells by the seashore.",
    "To be, or not to be, that is the question.",
    "All that glitters is not gold.",
    "A journey of a thousand miles begins with a single step.",
    "The early bird catches the worm.",
    "Actions speak louder than words.",
    "Better late than never.",
    "Every cloud has a silver lining.",
    "Practice makes perfect.",
    "Knowledge is power.",
    "Time flies when you're having fun.",
    "The pen is mightier than the sword.",
    "An apple a day keeps the doctor away.",
    "Look before you leap.",
    "Two wrongs don't make a right.",
    "When in Rome, do as the Romans do.",
    "The grass is always greener on the other side.",
    "Don't judge a book by its cover.",
    "Birds of a feather flock together.",
    "You can't make an omelette without breaking eggs.",
    "Rome wasn't built in a day.",
    "A picture is worth a thousand words.",
    "Where there's smoke, there's fire.",
    "The squeaky wheel gets the grease.",
    "Fortune favors the bold.",
    "Honesty is the best policy.",
    "Necessity is the mother of invention.",
    "The best things in life are free.",
    "You reap what you sow.",
    "There's no place like home.",
    "Laughter is the best medicine.",
    "A fool and his money are soon parted.",
    "It takes two to tango.",
    "The more things change, the more they stay the same.",
    "Don't count your chickens before they hatch.",
    "A stitch in time saves nine.",
    "The road to hell is paved with good intentions.",
    "You can lead a horse to water but you can't make it drink.",
    "If it ain't broke, don't fix it.",
    "The cat sat on the mat and watched the birds outside.",
    "She walked quickly down the narrow cobblestone street.",
    "He opened the old wooden door and stepped inside.",
    "The children played happily in the sunlit park.",
    "Dark clouds gathered on the horizon as the storm approached.",
    "The scientist carefully recorded her observations in the notebook.",
    "A gentle breeze rustled the leaves of the tall oak trees.",
    "The chef prepared a delicious meal with fresh ingredients.",
    "Music filled the air as the concert began.",
    "The sun rose slowly over the distant mountains.",
    "He read the letter twice before setting it down.",
    "The old library smelled of dust and ancient paper.",
    "She laughed at the memory of that awkward afternoon.",
    "The train arrived exactly on schedule at the station.",
    "A dog barked somewhere in the quiet neighborhood.",
    "The programmer stared at the screen and sighed deeply.",
    "Rain tapped softly against the window all night long.",
    "The student studied hard for the upcoming examination.",
    "They sat together and watched the stars appear one by one.",
    "The market was crowded with people buying fresh produce.",
    "She finished her coffee and headed out the door.",
    "The river flowed calmly through the valley below.",
    "He smiled and nodded when she told him the good news.",
    "The old clock on the wall ticked steadily in the silence.",
    "She planted flowers in the garden every spring morning.",
    "The meeting lasted longer than anyone had expected.",
    "He typed quickly, trying to finish before the deadline.",
    "The cat curled up by the fireplace and fell asleep.",
    "They disagreed on many things but always remained friends.",
    "The fog rolled in from the sea just after midnight.",
    "She found the missing key under the kitchen table.",
    "The documentary revealed surprising facts about ocean life.",
    "He whistled a tune as he walked to work.",
    "The bakery on the corner always smelled of fresh bread.",
    "She opened her notebook and began writing her thoughts.",
    "The road curved sharply around the edge of the cliff.",
    "He couldn't believe how fast the years had passed.",
    "The team worked late into the night to finish the project.",
    "A single candle lit the entire room with a warm glow.",
    "She remembered the exact moment she had made the decision.",
    "The old bridge had stood for more than two hundred years.",
    "He put on his coat and stepped out into the cold air.",
    "The children stayed up late to watch the meteor shower.",
    "She picked up the newspaper and scanned the headlines.",
    "The forest trail wound through ancient trees and tall ferns.",
    "He paused for a moment before giving his final answer.",
    "The satellite transmitted data back to Earth every hour.",
    "She couldn't find the right words to explain how she felt.",
    "The audience applauded loudly at the end of the performance.",
    "He checked his watch and realized he was running late.",
    "The harbor was calm and still in the early morning light.",
    "She sorted through the stack of letters on her desk.",
    "The mechanic found the problem and fixed it within an hour.",
    "He grabbed his bag and ran to catch the departing bus.",
    "The competition was fierce, but she remained confident.",
    "A single mistake can sometimes change everything.",
    "He leaned back in his chair and closed his tired eyes.",
    "The experiment failed three times before finally succeeding.",
    "She glanced at the clock and decided to call it a night.",
    "The wind howled through the trees all through the storm.",
    "He opened the window to let in the cool morning air.",
    "The conversation drifted from one topic to another.",
    "She finished reading the last page and closed the book.",
];

/// Picks `count` sentences from SENTENCE_LIST (shuffling to avoid repeats),
/// splits each by whitespace, and returns the words as a flat Vec with
/// punctuation kept attached to its word.
pub fn generate_sentences(count: usize) -> Vec<String> {
    let mut rng = thread_rng();
    let mut result: Vec<String> = Vec::new();
    let mut pool: Vec<&str> = Vec::new();

    while result.len() < count {
        if pool.is_empty() {
            let mut all: Vec<&str> = SENTENCE_LIST.to_vec();
            all.shuffle(&mut rng);
            pool = all;
        }
        let take = (count - result.len()).min(pool.len());
        for s in pool.drain(..take) {
            result.push(s.to_string());
        }
    }

    result[..count]
        .iter()
        .flat_map(|s| s.split_whitespace().map(|w| w.to_string()))
        .collect()
}

/// Generates `count` random words of 3–7 characters each, drawing every
/// character uniformly from `keys`; used for finger/key practice mode.
pub fn generate_practice_words(keys: &[char], count: usize) -> Vec<String> {
    let mut rng = thread_rng();
    (0..count)
        .map(|_| {
            let len = rng.gen_range(3..=7usize);
            (0..len).map(|_| keys[rng.gen_range(0..keys.len())]).collect()
        })
        .collect()
}

/// Picks `count` words at random from WORD_LIST without replacement, cycling
/// the pool if `count` exceeds the list length; returns a Vec of owned Strings.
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
