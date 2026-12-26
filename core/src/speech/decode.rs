use super::tokens::{
    is_timestamp, EOT, LANGUAGE_FIRST, LANGUAGE_LAST, NO_TIMESTAMPS, PROMPT_LEN, SOT,
    TIMESTAMP_BEGIN, TRANSCRIBE, VOCAB_SIZE,
};

const MAX_INITIAL_TIMESTAMP: u32 = 50;

#[derive(Debug, PartialEq, Eq)]
pub enum Advance {
    Feed,
    Finished,
}

pub struct WindowDecoder {
    tokens: Vec<u32>,
    position: usize,
    language: Option<usize>,
}

impl WindowDecoder {
    pub fn new(length: usize) -> Result<Self, String> {
        if length <= PROMPT_LEN + 1 {
            return Err(format!(
                "the decoder holds {length} tokens, which is too few"
            ));
        }
        let mut tokens = vec![0; length];
        tokens[0] = SOT;
        Ok(Self {
            tokens,
            position: 0,
            language: None,
        })
    }

    pub fn tokens(&self) -> &[u32] {
        &self.tokens
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn language(&self) -> Option<usize> {
        self.language
    }

    pub fn sampled(&self) -> &[u32] {
        self.tokens
            .get(PROMPT_LEN..self.position + 1)
            .unwrap_or_default()
    }

    pub fn advance(&mut self, logits: &mut [f32]) -> Result<Advance, String> {
        if logits.len() != VOCAB_SIZE {
            return Err(format!(
                "expected {VOCAB_SIZE} logits per token, got {}",
                logits.len()
            ));
        }
        if self.language.is_none() {
            self.detect_language(logits);
            return Ok(Advance::Feed);
        }
        let token = choose(logits, self.sampled());
        if token == EOT || self.position + 1 >= self.tokens.len() {
            return Ok(Advance::Finished);
        }
        self.position += 1;
        self.tokens[self.position] = token;
        Ok(Advance::Feed)
    }

    fn detect_language(&mut self, logits: &[f32]) {
        let index = argmax(&logits[LANGUAGE_FIRST as usize..=LANGUAGE_LAST as usize]);
        self.language = Some(index);
        self.tokens[1] = LANGUAGE_FIRST + index as u32;
        self.tokens[2] = TRANSCRIBE;
        self.position = PROMPT_LEN - 1;
    }
}

pub fn choose(logits: &mut [f32], sampled: &[u32]) -> u32 {
    mask_special(logits, sampled.is_empty());
    apply_timestamp_rules(logits, sampled);
    argmax(logits) as u32
}

fn mask_special(logits: &mut [f32], at_start: bool) {
    let special = (SOT as usize)..=(NO_TIMESTAMPS as usize);
    for value in &mut logits[special] {
        *value = f32::NEG_INFINITY;
    }
    if at_start {
        logits[EOT as usize] = f32::NEG_INFINITY;
    }
}

fn apply_timestamp_rules(logits: &mut [f32], sampled: &[u32]) {
    let last_is_timestamp = sampled.last().is_some_and(|&t| is_timestamp(t));
    let penultimate_is_timestamp = sampled.len() < 2 || is_timestamp(sampled[sampled.len() - 2]);
    if last_is_timestamp {
        if penultimate_is_timestamp {
            fill(logits, TIMESTAMP_BEGIN as usize..VOCAB_SIZE);
        } else {
            fill(logits, 0..EOT as usize);
        }
    }
    if let Some(&latest) = sampled.iter().rev().find(|&&t| is_timestamp(t)) {
        let floor = if last_is_timestamp && !penultimate_is_timestamp {
            latest
        } else {
            latest + 1
        };
        fill(logits, TIMESTAMP_BEGIN as usize..floor as usize);
    }
    if sampled.is_empty() {
        fill(logits, 0..TIMESTAMP_BEGIN as usize);
        let last_allowed = (TIMESTAMP_BEGIN + MAX_INITIAL_TIMESTAMP) as usize;
        fill(logits, last_allowed + 1..VOCAB_SIZE);
    }
    prefer_timestamp_mass(logits);
}

fn prefer_timestamp_mass(logits: &mut [f32]) {
    let timestamp_mass = log_sum_exp(&logits[TIMESTAMP_BEGIN as usize..]);
    let best_text = logits[..TIMESTAMP_BEGIN as usize]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    if timestamp_mass > best_text {
        fill(logits, 0..TIMESTAMP_BEGIN as usize);
    }
}

fn fill(logits: &mut [f32], range: std::ops::Range<usize>) {
    if let Some(values) = logits.get_mut(range) {
        values.fill(f32::NEG_INFINITY);
    }
}

fn log_sum_exp(values: &[f32]) -> f32 {
    let peak = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if peak == f32::NEG_INFINITY {
        return peak;
    }
    peak + values
        .iter()
        .map(|value| (value - peak).exp())
        .sum::<f32>()
        .ln()
}

fn argmax(values: &[f32]) -> usize {
    values
        .iter()
        .enumerate()
        .fold((0, f32::NEG_INFINITY), |best, (index, &value)| {
            if value > best.1 {
                (index, value)
            } else {
                best
            }
        })
        .0
}
