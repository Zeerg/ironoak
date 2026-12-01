//! `IRONOAK1` and word-RLE `IRONOAK2` binary grammar image serialization & fast safe decoding.
//!
//! Zero `unsafe` blocks: bulk slice conversions (`as_chunks::<4>()`) auto-vectorize to
//! `memcpy` on little-endian hosts while preserving full bounds and ABI invariant validation.

use std::collections::BTreeSet;

use ironoak_abi::{ConflictCell, ModeAction, PrefixAlternative, Production, ReductionAction};

use crate::owned::{GrammarParts, OwnedGrammar, validate_prefix_alternatives};
use crate::types::CompileError;

fn read_u32(buf: &[u8], pos: &mut usize) -> Result<u32, CompileError> {
    let end = pos.checked_add(4).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    let slice = buf.get(*pos..end).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    *pos = end;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u32_vec(buf: &[u8], pos: &mut usize, count: usize) -> Result<Vec<u32>, CompileError> {
    let byte_len = count
        .checked_mul(4)
        .ok_or_else(|| CompileError::InvalidGrammar("table size overflow".into()))?;
    let end = pos.checked_add(byte_len).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    let slice = buf.get(*pos..end).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    *pos = end;
    Ok(slice
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .collect())
}

fn read_i32_vec(buf: &[u8], pos: &mut usize, count: usize) -> Result<Vec<i32>, CompileError> {
    let byte_len = count
        .checked_mul(4)
        .ok_or_else(|| CompileError::InvalidGrammar("table size overflow".into()))?;
    let end = pos.checked_add(byte_len).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    let slice = buf.get(*pos..end).ok_or_else(|| {
        CompileError::InvalidGrammar("unexpected EOF in precompiled grammar".into())
    })?;
    *pos = end;
    Ok(slice
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(i32::from_le_bytes)
        .collect())
}

impl OwnedGrammar {
    /// Serializes compiled lexer, parser, symbol, and optional mode tables into a
    /// compact little-endian binary image (`IRONOAK1`) for zero-compilation loading.
    pub fn to_bytes(&self) -> Vec<u8> {
        let abi = self.as_abi();
        let mode_count = self.context_abi.as_ref().map_or_else(
            || self.mode_abi.as_ref().map_or(0, |m| m.mode_count),
            |context| context.modes.mode_count,
        );

        // Pre-compute exact serialized byte length to eliminate intermediate reallocations.
        let mut exact_bytes = 8 + 10 * 4;
        exact_bytes += self.symbol_ids.len() * 4;
        exact_bytes += self._lex_transitions.len() * 4;
        exact_bytes += self._lex_accepts.len() * 4;
        exact_bytes += self._parse_actions.len() * 4;
        exact_bytes += self._parse_gotos.len() * 4;
        exact_bytes += self._productions.len() * 8;
        exact_bytes += self._symbol_flags.len() * 4;
        for name in &self._name_storage {
            exact_bytes += 4 + name.len();
        }
        if let (Some(starts), Some(actions)) = (&self._mode_starts, &self._mode_actions) {
            exact_bytes += starts.len() * 4 + actions.len() * 8;
        }
        if self.context_abi.is_some() {
            exact_bytes += 4
                + self._classifiers.len() * 4
                + self._reduction_actions.len() * 16
                + self._scope_actions.len() * 4;
        }
        if self.ambiguity_abi.is_some() {
            exact_bytes += 8
                + self._conflict_lookup.len() * 4
                + self._conflicts.len() * 16
                + self._choices.len() * 4;
        }
        if let Some(alternatives) = &self._prefix_alternatives {
            exact_bytes += alternatives.len() * 8;
        }

        let mut out = Vec::with_capacity(exact_bytes);
        out.extend_from_slice(b"IRONOAK1");
        for field in [
            abi.abi_version,
            abi.symbol_count,
            abi.terminal_count,
            abi.nonterminal_count,
            abi.state_count,
            abi.production_count,
            abi.lexer_state_count,
            abi.start_symbol,
            mode_count,
            self.symbol_ids.len() as u32,
        ] {
            out.extend_from_slice(&field.to_le_bytes());
        }
        for &id in &self.symbol_ids {
            out.extend_from_slice(&id.to_le_bytes());
        }
        for &t in &self._lex_transitions {
            out.extend_from_slice(&t.to_le_bytes());
        }
        for &a in &self._lex_accepts {
            out.extend_from_slice(&a.to_le_bytes());
        }
        for &a in &self._parse_actions {
            out.extend_from_slice(&a.to_le_bytes());
        }
        for &g in &self._parse_gotos {
            out.extend_from_slice(&g.to_le_bytes());
        }
        for p in &self._productions {
            out.extend_from_slice(&p.lhs.to_le_bytes());
            out.extend_from_slice(&p.rhs_len.to_le_bytes());
        }
        for &f in &self._symbol_flags {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for name in &self._name_storage {
            out.extend_from_slice(&(name.len() as u32).to_le_bytes());
            out.extend_from_slice(name.as_bytes());
        }
        if let (Some(starts), Some(actions)) = (&self._mode_starts, &self._mode_actions) {
            for &s in starts {
                out.extend_from_slice(&s.to_le_bytes());
            }
            for a in actions {
                out.extend_from_slice(&a.operation.to_le_bytes());
                out.extend_from_slice(&a.target.to_le_bytes());
            }
        }
        if let Some(context) = &self.context_abi {
            out.extend_from_slice(&context.classifier_count.to_le_bytes());
            for &id in &self._classifiers {
                out.extend_from_slice(&id.to_le_bytes());
            }
            for action in &self._reduction_actions {
                for value in [
                    action.operation,
                    action.child_index,
                    action.symbol,
                    action.count,
                ] {
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
            for &action in &self._scope_actions {
                out.extend_from_slice(&action.to_le_bytes());
            }
        }
        if let Some(ambiguity) = &self.ambiguity_abi {
            out.extend_from_slice(&ambiguity.conflict_count.to_le_bytes());
            out.extend_from_slice(&ambiguity.choice_count.to_le_bytes());
            for &entry in &self._conflict_lookup {
                out.extend_from_slice(&entry.to_le_bytes());
            }
            for cell in &self._conflicts {
                for value in [
                    cell.state,
                    cell.terminal,
                    cell.first_choice,
                    cell.choice_count,
                ] {
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
            for &choice in &self._choices {
                out.extend_from_slice(&choice.to_le_bytes());
            }
        }
        if let Some(alternatives) = &self._prefix_alternatives {
            for alternative in alternatives {
                out.extend_from_slice(&alternative.symbol.to_le_bytes());
                out.extend_from_slice(&alternative.prefix_bytes.to_le_bytes());
            }
        }
        out
    }

    /// Serializes compiled tables into a compact word-RLE compressed binary image
    /// (`IRONOAK2`) that [`OwnedGrammar::from_bytes`] decodes transparently.
    pub fn to_compressed_bytes(&self) -> Vec<u8> {
        let raw = self.to_bytes();
        let raw_len_u32 = u32::try_from(raw.len())
            .expect("serialized grammar image exceeds 4 GiB IRONOAK2 limit");
        let word_count = raw.len() / 4;
        let tail = &raw[word_count * 4..];
        let mut out = Vec::with_capacity(raw.len() / 8 + 32);
        out.extend_from_slice(b"IRONOAK2");
        out.extend_from_slice(&raw_len_u32.to_le_bytes());
        let word_at = |idx: usize| -> u32 {
            let b = &raw[idx * 4..idx * 4 + 4];
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        };
        let mut i = 0usize;
        while i < word_count {
            let val = word_at(i);
            let mut run = 1usize;
            while i + run < word_count && run < 0x7fff_ffff && word_at(i + run) == val {
                run += 1;
            }
            if run >= 3 {
                out.extend_from_slice(&(0x8000_0000u32 | (run as u32)).to_le_bytes());
                out.extend_from_slice(&val.to_le_bytes());
                i += run;
            } else {
                let lit_start = i;
                i += run;
                while i < word_count && (i - lit_start) < 0x7fff_ffff {
                    let v = word_at(i);
                    if i + 2 < word_count && word_at(i + 1) == v && word_at(i + 2) == v {
                        break;
                    }
                    i += 1;
                }
                let lit_len = (i - lit_start) as u32;
                out.extend_from_slice(&lit_len.to_le_bytes());
                out.extend_from_slice(&raw[lit_start * 4..i * 4]);
            }
        }
        out.extend_from_slice(tail);
        out
    }

    /// Deserializes a compiled grammar image produced by [`OwnedGrammar::to_bytes`]
    /// or [`OwnedGrammar::to_compressed_bytes`] without running NFA/DFA subset
    /// construction or canonical LR(1) closure.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CompileError> {
        let invalid = |msg: &str| CompileError::InvalidGrammar(msg.into());
        if bytes.len() >= 12 && &bytes[..8] == b"IRONOAK2" {
            const MAX_IR2_RAW_BYTES: usize = 128 * 1024 * 1024;
            let raw_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            if raw_len > MAX_IR2_RAW_BYTES {
                return Err(invalid("compressed grammar image exceeds size limit"));
            }
            let word_target = raw_len / 4;
            let tail_len = raw_len % 4;
            // Cap initial pre-allocation so a tiny crafted header cannot force a 128 MiB OOM.
            let initial_cap = raw_len.min(bytes.len().saturating_mul(16).max(4096));
            let mut raw = Vec::with_capacity(initial_cap);
            let mut pos = 12usize;
            let mut words_decoded = 0usize;
            while words_decoded < word_target {
                let tag_end = pos
                    .checked_add(4)
                    .ok_or_else(|| invalid("compressed grammar tag overflow"))?;
                let tag_bytes = bytes
                    .get(pos..tag_end)
                    .ok_or_else(|| invalid("truncated compressed grammar tag"))?;
                pos = tag_end;
                let tag =
                    u32::from_le_bytes([tag_bytes[0], tag_bytes[1], tag_bytes[2], tag_bytes[3]]);
                let count = (tag & 0x7fff_ffff) as usize;
                let next_words = words_decoded
                    .checked_add(count)
                    .ok_or_else(|| invalid("compressed grammar run overflow"))?;
                if count == 0 || next_words > word_target {
                    return Err(invalid("invalid compressed grammar run length"));
                }
                if tag & 0x8000_0000 != 0 {
                    let val_end = pos
                        .checked_add(4)
                        .ok_or_else(|| invalid("compressed repeat value overflow"))?;
                    let val_bytes = bytes
                        .get(pos..val_end)
                        .ok_or_else(|| invalid("truncated compressed grammar repeat value"))?;
                    pos = val_end;
                    let add_bytes = count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("compressed repeat size overflow"))?;
                    let start = raw.len();
                    if val_bytes == [0, 0, 0, 0] {
                        raw.resize(start + add_bytes, 0);
                    } else if val_bytes == [0xff, 0xff, 0xff, 0xff] {
                        raw.resize(start + add_bytes, 0xff);
                    } else {
                        raw.resize(start + add_bytes, 0);
                        let v: [u8; 4] = [val_bytes[0], val_bytes[1], val_bytes[2], val_bytes[3]];
                        raw[start..].as_chunks_mut::<4>().0.fill(v);
                    }
                } else {
                    let byte_len = count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("compressed literal overflow"))?;
                    let lit_end = pos
                        .checked_add(byte_len)
                        .ok_or_else(|| invalid("compressed literal end overflow"))?;
                    let slice = bytes
                        .get(pos..lit_end)
                        .ok_or_else(|| invalid("truncated compressed grammar literal"))?;
                    pos = lit_end;
                    raw.extend_from_slice(slice);
                }
                words_decoded = next_words;
            }
            if pos.checked_add(tail_len) != Some(bytes.len()) {
                return Err(invalid("trailing bytes in compressed grammar image"));
            }
            raw.extend_from_slice(&bytes[pos..]);
            // Disallow nested IRONOAK2 decompression to prevent recursive stack/memory bombs.
            return Self::from_ir1_bytes(&raw);
        }
        Self::from_ir1_bytes(bytes)
    }

    fn from_ir1_bytes(bytes: &[u8]) -> Result<Self, CompileError> {
        let invalid = |msg: &str| CompileError::InvalidGrammar(msg.into());
        if bytes.len() < 48 || (&bytes[..8] != b"IRONOAK1" && &bytes[..8] != b"ASASTG01") {
            return Err(invalid("invalid or truncated precompiled grammar header"));
        }
        let mut cursor = 8usize;
        let abi_version = read_u32(bytes, &mut cursor)?;
        let symbol_count = read_u32(bytes, &mut cursor)?;
        let terminal_count = read_u32(bytes, &mut cursor)?;
        let nonterminal_count = read_u32(bytes, &mut cursor)?;
        let state_count = read_u32(bytes, &mut cursor)?;
        let production_count = read_u32(bytes, &mut cursor)?;
        let lexer_state_count = read_u32(bytes, &mut cursor)?;
        let start_symbol = read_u32(bytes, &mut cursor)?;
        let mode_count = read_u32(bytes, &mut cursor)?;
        let symbol_ids_len = read_u32(bytes, &mut cursor)?;

        let expected_abi = match abi_version {
            ironoak_abi::ABI_VERSION if mode_count == 0 => ironoak_abi::ABI_VERSION,
            ironoak_abi::MODE_ABI_VERSION if mode_count != 0 => ironoak_abi::MODE_ABI_VERSION,
            ironoak_abi::CONTEXT_ABI_VERSION => ironoak_abi::CONTEXT_ABI_VERSION,
            ironoak_abi::AMBIGUITY_ABI_VERSION => ironoak_abi::AMBIGUITY_ABI_VERSION,
            ironoak_abi::PREFIX_ABI_VERSION => ironoak_abi::PREFIX_ABI_VERSION,
            _ => 0,
        };
        if abi_version != expected_abi
            || terminal_count < 2
            || nonterminal_count == 0
            || state_count == 0
            || lexer_state_count == 0
            || terminal_count.checked_add(nonterminal_count) != Some(symbol_count)
            || symbol_ids_len != symbol_count
            || start_symbol < terminal_count
            || start_symbol >= symbol_count
            || mode_count > ironoak_abi::MAX_LEXER_MODES
        {
            return Err(invalid(
                "precompiled grammar header metadata is inconsistent",
            ));
        }

        let mode_words = (terminal_count as usize)
            .checked_mul(2)
            .and_then(|n| n.checked_add(1))
            .and_then(|n| (mode_count as usize).checked_mul(n))
            .ok_or_else(|| invalid("table size overflow"))?;
        let table_words = (symbol_ids_len as usize)
            .checked_add(
                (lexer_state_count as usize)
                    .checked_mul(257)
                    .ok_or_else(|| invalid("table size overflow"))?,
            )
            .and_then(|n| {
                n.checked_add((state_count as usize).checked_mul(terminal_count as usize)?)
            })
            .and_then(|n| {
                n.checked_add((state_count as usize).checked_mul(nonterminal_count as usize)?)
            })
            .and_then(|n| n.checked_add((production_count as usize).checked_mul(2)?))
            .and_then(|n| n.checked_add((symbol_count as usize).checked_mul(2)?))
            .and_then(|n| n.checked_add(mode_words))
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(|| invalid("table size overflow"))?;
        if table_words > bytes.len().saturating_sub(cursor) {
            return Err(invalid("truncated precompiled grammar tables"));
        }

        let symbol_ids = read_u32_vec(bytes, &mut cursor, symbol_ids_len as usize)?;
        let lex_trans_len = (lexer_state_count as usize)
            .checked_mul(256)
            .ok_or_else(|| invalid("lexer transition count overflow"))?;
        let lex_transitions = read_u32_vec(bytes, &mut cursor, lex_trans_len)?;
        let lex_accepts = read_u32_vec(bytes, &mut cursor, lexer_state_count as usize)?;
        let actions_len = (state_count as usize)
            .checked_mul(terminal_count as usize)
            .ok_or_else(|| invalid("parse action count overflow"))?;
        let parse_actions = read_i32_vec(bytes, &mut cursor, actions_len)?;
        let gotos_len = (state_count as usize)
            .checked_mul(nonterminal_count as usize)
            .ok_or_else(|| invalid("parse goto count overflow"))?;
        let parse_gotos = read_u32_vec(bytes, &mut cursor, gotos_len)?;

        let prod_byte_len = (production_count as usize)
            .checked_mul(8)
            .ok_or_else(|| invalid("production count overflow"))?;
        let prod_end = cursor
            .checked_add(prod_byte_len)
            .ok_or_else(|| invalid("unexpected EOF in productions"))?;
        let prod_slice = bytes
            .get(cursor..prod_end)
            .ok_or_else(|| invalid("unexpected EOF in productions"))?;
        cursor = prod_end;
        let productions: Vec<Production> = prod_slice
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| Production {
                lhs: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                rhs_len: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
            })
            .collect();

        let symbol_flags = read_u32_vec(bytes, &mut cursor, symbol_count as usize)?;
        let mut name_storage = Vec::with_capacity(symbol_count as usize);
        for _ in 0..symbol_count {
            let len = read_u32(bytes, &mut cursor)? as usize;
            let end = cursor
                .checked_add(len)
                .ok_or_else(|| invalid("symbol name length overflow"))?;
            let raw = bytes
                .get(cursor..end)
                .ok_or_else(|| invalid("unexpected EOF in symbol names"))?;
            cursor = end;
            let s =
                std::str::from_utf8(raw).map_err(|_| invalid("symbol name is not valid UTF-8"))?;
            name_storage.push(Box::<str>::from(s));
        }

        let (mode_starts, mode_actions) = if mode_count == 0 {
            (None, None)
        } else {
            let starts = read_u32_vec(bytes, &mut cursor, mode_count as usize)?;
            let mode_actions_len = (mode_count as usize)
                .checked_mul(terminal_count as usize)
                .ok_or_else(|| invalid("mode action count overflow"))?;
            let ma_byte_len = mode_actions_len
                .checked_mul(8)
                .ok_or_else(|| invalid("mode action byte length overflow"))?;
            let ma_end = cursor
                .checked_add(ma_byte_len)
                .ok_or_else(|| invalid("unexpected EOF in mode actions"))?;
            let ma_slice = bytes
                .get(cursor..ma_end)
                .ok_or_else(|| invalid("unexpected EOF in mode actions"))?;
            cursor = ma_end;
            let actions: Vec<ModeAction> = ma_slice
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| ModeAction {
                    operation: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                    target: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
                })
                .collect();
            (
                Some(starts.into_boxed_slice()),
                Some(actions.into_boxed_slice()),
            )
        };

        // Validate core lexer, parser, symbol, production, and mode tables unconditionally.
        if lex_transitions
            .iter()
            .any(|&target| target != ironoak_abi::NONE && target >= lexer_state_count)
            || lex_accepts[0] != ironoak_abi::NONE
            || lex_accepts
                .iter()
                .any(|&sym| sym != ironoak_abi::NONE && (sym < 2 || sym >= terminal_count))
        {
            return Err(invalid("invalid lexer transition or accept table entry"));
        }

        // Row-by-row chunks_exact validation avoids millions of `% terms_usize` integer divisions.
        let terms_usize = terminal_count as usize;
        for row in parse_actions.chunks_exact(terms_usize) {
            let eof_action = row[0];
            if eof_action != 0 && eof_action != ironoak_abi::ACCEPT {
                if eof_action > 0 {
                    return Err(invalid("invalid shift action in parse table"));
                }
                if eof_action == i32::MIN || eof_action.unsigned_abs() > production_count {
                    return Err(invalid("invalid reduce action in parse table"));
                }
            }
            for &action in &row[1..] {
                if action == 0 {
                    continue;
                }
                if action == ironoak_abi::ACCEPT {
                    return Err(invalid("accept action on non-EOF terminal"));
                }
                if action > 0 {
                    if (action as u32) > state_count {
                        return Err(invalid("invalid shift action in parse table"));
                    }
                } else if action == i32::MIN || action.unsigned_abs() > production_count {
                    return Err(invalid("invalid reduce action in parse table"));
                }
            }
        }
        if parse_gotos
            .iter()
            .any(|&target| target != ironoak_abi::NONE && target >= state_count)
            || productions
                .iter()
                .any(|p| p.lhs < terminal_count || p.lhs >= symbol_count)
        {
            return Err(invalid("invalid goto or production table entry"));
        }

        let mut layout_counts = [0u32; 3];
        for (idx, &flags) in symbol_flags.iter().enumerate() {
            let special = flags & !(ironoak_abi::SYMBOL_NAMED | ironoak_abi::SYMBOL_SKIP);
            let reserved_or_nt = idx < 2 || idx >= terms_usize;
            if flags & !ironoak_abi::SYMBOL_FLAGS != 0
                || ((special != 0 || flags & ironoak_abi::SYMBOL_SKIP != 0) && reserved_or_nt)
                || (special != 0 && flags & ironoak_abi::SYMBOL_SKIP != 0)
                || special.count_ones() > 1
            {
                return Err(invalid("invalid symbol flags in precompiled grammar"));
            }
            if flags & ironoak_abi::SYMBOL_NEWLINE != 0 {
                layout_counts[0] += 1;
            }
            if flags & ironoak_abi::SYMBOL_INDENT != 0 {
                layout_counts[1] += 1;
            }
            if flags & ironoak_abi::SYMBOL_DEDENT != 0 {
                layout_counts[2] += 1;
            }
        }
        if !(layout_counts == [0, 0, 0] || layout_counts == [1, 1, 1]) {
            return Err(invalid("incomplete layout symbol flags"));
        }

        if let (Some(starts), Some(actions)) = (&mode_starts, &mode_actions) {
            if starts
                .iter()
                .any(|&s| s >= lexer_state_count || lex_accepts[s as usize] != ironoak_abi::NONE)
            {
                return Err(invalid("invalid lexer mode start state"));
            }
            for row in actions.chunks_exact(terms_usize) {
                for (col, action) in row.iter().enumerate() {
                    let op = action.operation & ironoak_abi::MODE_OPERATION_MASK;
                    let prefix = action.operation >> ironoak_abi::MODE_PREFIX_SHIFT;
                    if col < 2 && (action.operation != 0 || action.target != 0) {
                        return Err(invalid("EOF/ERROR terminal cannot have a mode action"));
                    }
                    if op > ironoak_abi::MODE_BEGIN
                        || (col < 2 && prefix != 0)
                        || (matches!(op, ironoak_abi::MODE_PUSH | ironoak_abi::MODE_SWITCH)
                            && action.target >= mode_count)
                        || (op == ironoak_abi::MODE_ENTER
                            && ((action.target & 0xffff) >= mode_count
                                || (action.target >> 16) >= mode_count))
                        || (op == ironoak_abi::MODE_BEGIN && action.target > mode_count)
                        || (op == ironoak_abi::MODE_CAPTURE
                            && ((action.target & 0xe000_0000) != 0
                                || (action.target & 0xff) >= mode_count
                                || ((action.target >> 8) & 0xffff) < 2
                                || ((action.target >> 8) & 0xffff) >= terminal_count
                                || symbol_flags[((action.target >> 8) & 0xffff) as usize]
                                    & ironoak_abi::SYMBOL_SKIP
                                    != 0))
                        || (!matches!(
                            op,
                            ironoak_abi::MODE_PUSH
                                | ironoak_abi::MODE_SWITCH
                                | ironoak_abi::MODE_ENTER
                                | ironoak_abi::MODE_CAPTURE
                                | ironoak_abi::MODE_BEGIN
                        ) && action.target != 0)
                    {
                        return Err(invalid("invalid lexer mode action in precompiled grammar"));
                    }
                }
            }
        }

        let context_enabled = matches!(
            abi_version,
            ironoak_abi::CONTEXT_ABI_VERSION
                | ironoak_abi::AMBIGUITY_ABI_VERSION
                | ironoak_abi::PREFIX_ABI_VERSION
        );
        let (classifiers, reductions, scope_actions) = if context_enabled {
            let classifier_count = read_u32(bytes, &mut cursor)? as usize;
            let scope_count = actions_len;
            let needed = classifier_count
                .checked_add(
                    (production_count as usize)
                        .checked_mul(4)
                        .ok_or_else(|| invalid("context metadata size overflow"))?,
                )
                .and_then(|n| n.checked_add(scope_count))
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| invalid("context metadata size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated context metadata"));
            }
            let classifiers = read_u32_vec(bytes, &mut cursor, classifier_count)?;
            let red_bytes = (production_count as usize)
                .checked_mul(16)
                .ok_or_else(|| invalid("reduction action size overflow"))?;
            let red_end = cursor
                .checked_add(red_bytes)
                .ok_or_else(|| invalid("truncated context metadata"))?;
            let red_slice = bytes
                .get(cursor..red_end)
                .ok_or_else(|| invalid("truncated context metadata"))?;
            cursor = red_end;
            let reductions: Vec<ReductionAction> = red_slice
                .as_chunks::<16>()
                .0
                .iter()
                .map(|c| ReductionAction {
                    operation: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                    child_index: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
                    symbol: u32::from_le_bytes([c[8], c[9], c[10], c[11]]),
                    count: u32::from_le_bytes([c[12], c[13], c[14], c[15]]),
                })
                .collect();
            let scope_actions = read_u32_vec(bytes, &mut cursor, scope_count)?;
            (
                Some(classifiers.into_boxed_slice()),
                Some(reductions.into_boxed_slice()),
                Some(scope_actions.into_boxed_slice()),
            )
        } else {
            (None, None, None)
        };

        let ambiguity_enabled = matches!(
            abi_version,
            ironoak_abi::AMBIGUITY_ABI_VERSION | ironoak_abi::PREFIX_ABI_VERSION
        );
        let (conflict_lookup, conflicts, choices) = if ambiguity_enabled {
            let conflict_count = read_u32(bytes, &mut cursor)? as usize;
            let choice_count = read_u32(bytes, &mut cursor)? as usize;
            let lookup_len = actions_len;
            let needed = lookup_len
                .checked_add(
                    conflict_count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("ambiguity conflict table size overflow"))?,
                )
                .and_then(|n| n.checked_add(choice_count))
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| invalid("ambiguity table size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated ambiguity metadata"));
            }
            let lookup = read_u32_vec(bytes, &mut cursor, lookup_len)?;
            let cell_bytes = conflict_count
                .checked_mul(16)
                .ok_or_else(|| invalid("ambiguity conflict table size overflow"))?;
            let cell_end = cursor
                .checked_add(cell_bytes)
                .ok_or_else(|| invalid("truncated ambiguity metadata"))?;
            let cell_slice = bytes
                .get(cursor..cell_end)
                .ok_or_else(|| invalid("truncated ambiguity metadata"))?;
            cursor = cell_end;
            let conflicts: Vec<ConflictCell> = cell_slice
                .as_chunks::<16>()
                .0
                .iter()
                .map(|c| ConflictCell {
                    state: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                    terminal: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
                    first_choice: u32::from_le_bytes([c[8], c[9], c[10], c[11]]),
                    choice_count: u32::from_le_bytes([c[12], c[13], c[14], c[15]]),
                })
                .collect();
            let choices = read_i32_vec(bytes, &mut cursor, choice_count)?;
            (
                Some(lookup.into_boxed_slice()),
                Some(conflicts.into_boxed_slice()),
                Some(choices.into_boxed_slice()),
            )
        } else {
            (None, None, None)
        };

        let prefix_alternatives = if abi_version == ironoak_abi::PREFIX_ABI_VERSION {
            let needed = (terminal_count as usize)
                .checked_mul(8)
                .ok_or_else(|| invalid("prefix map size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated prefix map"));
            }
            let end = cursor + needed;
            let slice = &bytes[cursor..end];
            cursor = end;
            let alternatives: Vec<PrefixAlternative> = slice
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| PrefixAlternative {
                    symbol: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                    prefix_bytes: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
                })
                .collect();
            Some(alternatives.into_boxed_slice())
        } else {
            None
        };

        if let (Some(classifiers), Some(reductions)) = (&classifiers, &reductions) {
            let unique_classifiers: BTreeSet<_> = classifiers.iter().copied().collect();
            if unique_classifiers.len() != classifiers.len()
                || classifiers.iter().any(|&id| {
                    id < 2
                        || id >= terminal_count
                        || symbol_flags[id as usize] & ironoak_abi::SYMBOL_SKIP != 0
                })
                || reductions.iter().zip(productions.iter()).any(
                    |(action, production)| match action.operation {
                        ironoak_abi::REDUCE_NONE => {
                            action.child_index != 0 || action.symbol != 0 || action.count != 0
                        }
                        ironoak_abi::REDUCE_BIND => {
                            action.child_index >= production.rhs_len
                                || action.symbol < 2
                                || action.symbol >= terminal_count
                                || symbol_flags[action.symbol as usize] & ironoak_abi::SYMBOL_SKIP
                                    != 0
                                || action.count != 0
                        }
                        ironoak_abi::REDUCE_POP => {
                            action.count == 0
                                || action.count > u16::MAX as u32
                                || action.child_index != 0
                                || action.symbol != 0
                        }
                        _ => true,
                    },
                )
            {
                return Err(invalid("invalid context metadata entry"));
            }
            let scope_actions = scope_actions.as_ref().expect("ABI3 scope table");
            if scope_actions
                .iter()
                .zip(parse_actions.iter())
                .any(|(&event, &action)| {
                    event != 0 && (action <= 0 || action == ironoak_abi::ACCEPT)
                })
            {
                return Err(invalid("scope action is not attached to a shift"));
            }
        }

        // O(1)-extra-memory validation of ABI4/ABI5 conflict_lookup:
        // Checking `lookup[slot_i] == i + 1` for every conflict guarantees pairwise distinct
        // slots (each `i + 1` is unique), and verifying `non_zero == conflicts.len()` proves
        // every other entry in `lookup` is zero — without allocating a duplicate lookup table.
        if ambiguity_enabled {
            let (Some(_), Some(_), Some(_), Some(lookup), Some(conflicts), Some(choices)) = (
                &classifiers,
                &reductions,
                &scope_actions,
                &conflict_lookup,
                &conflicts,
                &choices,
            ) else {
                return Err(invalid("missing ABI4 metadata"));
            };
            let mut valid = !conflicts.is_empty()
                || (abi_version == ironoak_abi::PREFIX_ABI_VERSION && choices.is_empty());
            for (index, cell) in conflicts.iter().enumerate() {
                let slot = (cell.state as usize)
                    .checked_mul(terms_usize)
                    .and_then(|row| row.checked_add(cell.terminal as usize));
                let Some(slot) =
                    slot.filter(|_| cell.state < state_count && cell.terminal < terminal_count)
                else {
                    valid = false;
                    break;
                };
                let Some(end) =
                    (cell.first_choice as usize).checked_add(cell.choice_count as usize)
                else {
                    valid = false;
                    break;
                };
                let Some(expected_val) = u32::try_from(index).ok().and_then(|i| i.checked_add(1))
                else {
                    valid = false;
                    break;
                };
                if cell.choice_count < 2 || end > choices.len() || lookup[slot] != expected_val {
                    valid = false;
                    break;
                }
                let alternatives = &choices[cell.first_choice as usize..end];
                if alternatives[0] != parse_actions[slot]
                    || alternatives
                        .iter()
                        .enumerate()
                        .any(|(choice_index, &action)| {
                            alternatives[..choice_index].contains(&action)
                                || action == 0
                                || action == ironoak_abi::ACCEPT
                                || (action > 0
                                    && (action as u32 > state_count
                                        || cell.terminal == ironoak_abi::EOF))
                                || (action < 0
                                    && (-i64::from(action) - 1) >= production_count as i64)
                        })
                {
                    valid = false;
                    break;
                }
            }
            if !valid || lookup.iter().filter(|&&v| v != 0).count() != conflicts.len() {
                return Err(invalid("invalid or unsupported ABI4 ambiguity metadata"));
            }
        }

        if let Some(alternatives) = &prefix_alternatives {
            validate_prefix_alternatives(
                alternatives,
                &symbol_flags,
                classifiers.as_deref().expect("ABI5 classifiers"),
                reductions.as_deref().expect("ABI5 reduction actions"),
                mode_actions.as_deref(),
            )?;
        }
        if cursor != bytes.len() {
            return Err(invalid("trailing bytes in precompiled grammar"));
        }

        Ok(Self::assemble(GrammarParts {
            abi_version,
            symbol_count,
            terminal_count,
            nonterminal_count,
            state_count,
            start_symbol,
            mode_count,
            context_enabled,
            ambiguity_enabled,
            symbol_ids: symbol_ids.into_boxed_slice(),
            lex_transitions: lex_transitions.into_boxed_slice(),
            lex_accepts: lex_accepts.into_boxed_slice(),
            parse_actions: parse_actions.into_boxed_slice(),
            parse_gotos: parse_gotos.into_boxed_slice(),
            productions: productions.into_boxed_slice(),
            symbol_flags: symbol_flags.into_boxed_slice(),
            name_storage: name_storage.into_boxed_slice(),
            mode_starts,
            mode_actions,
            classifiers: classifiers.unwrap_or_default(),
            reduction_actions: reductions.unwrap_or_default(),
            scope_actions: scope_actions.unwrap_or_default(),
            conflict_lookup: conflict_lookup.unwrap_or_default(),
            conflicts: conflicts.unwrap_or_default(),
            choices: choices.unwrap_or_default(),
            prefix_alternatives,
        }))
    }
}
