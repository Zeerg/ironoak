use std::collections::HashMap;

use crate::{CompileError, Limits, Regex, check_limit, check_table};

pub(crate) struct Tables {
    pub transitions: Vec<u32>,
    pub accepts: Vec<u32>,
}

#[derive(Default)]
struct State {
    epsilon: Vec<usize>,
    edges: Vec<([u64; 4], usize)>,
    accept: Option<u32>,
}

struct Nfa<'a> {
    states: Vec<State>,
    limits: &'a Limits,
}

impl Nfa<'_> {
    fn state(&mut self) -> Result<usize, CompileError> {
        check_limit(
            self.states.len() + 1,
            self.limits.max_nfa_states,
            "NFA states",
        )?;
        let index = self.states.len();
        self.states.push(State::default());
        Ok(index)
    }

    fn pattern(
        &mut self,
        pattern: &Regex,
        token: &str,
        depth: usize,
    ) -> Result<(usize, usize), CompileError> {
        check_limit(depth, self.limits.max_regex_depth, "pattern depth")?;
        let start = self.state()?;
        let end = self.state()?;
        let invalid = |reason: &str| CompileError::InvalidRegex {
            token: token.into(),
            reason: reason.into(),
        };
        match pattern {
            Regex::Empty => self.states[start].epsilon.push(end),
            Regex::Literal(bytes) => {
                let mut previous = start;
                for &byte in bytes {
                    let next = self.state()?;
                    let mut set = [0; 4];
                    set[byte as usize / 64] |= 1 << (byte % 64);
                    self.states[previous].edges.push((set, next));
                    previous = next;
                }
                self.states[previous].epsilon.push(end);
            }
            Regex::Bytes(ranges) => {
                let mut set = [0; 4];
                for &(first, last) in ranges {
                    if first > last {
                        return Err(invalid("a byte range has reversed endpoints"));
                    }
                    for byte in first..=last {
                        set[byte as usize / 64] |= 1 << (byte % 64);
                    }
                }
                if set != [0; 4] {
                    self.states[start].edges.push((set, end));
                }
            }
            Regex::Sequence(patterns) => {
                let mut previous = start;
                for pattern in patterns {
                    let (a, b) = self.pattern(pattern, token, depth + 1)?;
                    self.states[previous].epsilon.push(a);
                    previous = b;
                }
                self.states[previous].epsilon.push(end);
            }
            Regex::Choice(patterns) => {
                for pattern in patterns {
                    let (a, b) = self.pattern(pattern, token, depth + 1)?;
                    self.states[start].epsilon.push(a);
                    self.states[b].epsilon.push(end);
                }
            }
            Regex::Repeat { pattern, min, max } => {
                if max.is_some_and(|max| max < *min) {
                    return Err(invalid("the repeat maximum is smaller than its minimum"));
                }
                let mut previous = start;
                for _ in 0..*min {
                    let (a, b) = self.pattern(pattern, token, depth + 1)?;
                    self.states[previous].epsilon.push(a);
                    previous = b;
                }
                match max {
                    Some(max) => {
                        for _ in *min..*max {
                            self.states[previous].epsilon.push(end);
                            let (a, b) = self.pattern(pattern, token, depth + 1)?;
                            self.states[previous].epsilon.push(a);
                            previous = b;
                        }
                        self.states[previous].epsilon.push(end);
                    }
                    None => {
                        let (a, b) = self.pattern(pattern, token, depth + 1)?;
                        self.states[previous].epsilon.extend([end, a]);
                        self.states[b].epsilon.push(previous);
                    }
                }
            }
        }
        Ok((start, end))
    }

    fn closure(&self, seeds: &[usize]) -> Vec<usize> {
        let mut seen = vec![false; self.states.len()];
        let mut pending = Vec::new();
        for &seed in seeds {
            if !seen[seed] {
                seen[seed] = true;
                pending.push(seed);
            }
        }
        while let Some(state) = pending.pop() {
            for &next in &self.states[state].epsilon {
                if !seen[next] {
                    seen[next] = true;
                    pending.push(next);
                }
            }
        }
        seen.iter()
            .enumerate()
            .filter_map(|(i, &present)| present.then_some(i))
            .collect()
    }
}

/// Thompson NFA construction, then deterministic subset construction.
pub(crate) fn compile(
    tokens: &[(u32, &str, &Regex)],
    limits: &Limits,
) -> Result<Tables, CompileError> {
    let mut nfa = Nfa {
        states: Vec::new(),
        limits,
    };
    let root = nfa.state()?;
    for &(symbol, name, pattern) in tokens {
        let (start, end) = nfa.pattern(pattern, name, 1)?;
        if nfa.closure(&[start]).binary_search(&end).is_ok() {
            return Err(CompileError::NullableToken { token: name.into() });
        }
        nfa.states[root].epsilon.push(start);
        nfa.states[end].accept = Some(symbol);
    }
    check_limit(1, limits.max_dfa_states, "DFA states")?;
    check_table(1, 256, limits)?;
    let nfa_count = nfa.states.len();
    let words = nfa_count.div_ceil(64).max(1);
    let mut eps_closures = vec![vec![0u64; words]; nfa_count];
    for (s, closure) in eps_closures.iter_mut().enumerate() {
        for i in nfa.closure(&[s]) {
            closure[i / 64] |= 1u64 << (i % 64);
        }
    }
    let initial = eps_closures[root].clone();
    let mut ids = HashMap::from([(initial.clone(), 0u32)]);
    let mut subsets = vec![initial];
    let mut transitions = Vec::new();
    let mut accepts = Vec::new();
    let mut index = 0;
    while index < subsets.len() {
        // The smallest terminal ID is the earliest declaration.
        let mut best_accept = None::<u32>;
        let mut targets = vec![0u64; 256 * words];
        for (w_idx, &word) in subsets[index].iter().enumerate() {
            let mut state_bits = word;
            while state_bits != 0 {
                let s_bit = state_bits.trailing_zeros() as usize;
                let state = w_idx * 64 + s_bit;
                if let Some(acc) = nfa.states[state].accept {
                    best_accept = Some(best_accept.map_or(acc, |prev| prev.min(acc)));
                }
                for &(set, target) in &nfa.states[state].edges {
                    let target_closure = &eps_closures[target];
                    for (word_index, &edge_word) in set.iter().enumerate() {
                        let mut bits = edge_word;
                        while bits != 0 {
                            let bit = bits.trailing_zeros() as usize;
                            let byte = word_index * 64 + bit;
                            let dst = &mut targets[byte * words..(byte + 1) * words];
                            for (d, &c) in dst.iter_mut().zip(target_closure) {
                                *d |= c;
                            }
                            bits &= bits - 1;
                        }
                    }
                }
                state_bits &= state_bits - 1;
            }
        }
        accepts.push(best_accept.unwrap_or(ironoak_abi::NONE));
        for byte in 0..256 {
            let slice = &targets[byte * words..(byte + 1) * words];
            if slice.iter().all(|&w| w == 0) {
                transitions.push(ironoak_abi::NONE);
                continue;
            }
            let target = if let Some(&id) = ids.get(slice) {
                id
            } else {
                check_limit(
                    subsets.len() + 1,
                    limits.max_dfa_states.min(u32::MAX as usize - 1),
                    "DFA states",
                )?;
                check_table(subsets.len() + 1, 256, limits)?;
                let id = subsets.len() as u32;
                let subset = slice.to_vec();
                ids.insert(subset.clone(), id);
                subsets.push(subset);
                id
            };
            transitions.push(target);
        }
        index += 1;
    }
    Ok(Tables {
        transitions,
        accepts,
    })
}
