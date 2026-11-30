//! Dockerfile and BuildKit grammar tables for the Ironoak assembly runtime.
//!
//! Uses ABI v2 (`ModeGrammar`) with dynamic `CAPTURE`/`BEGIN` heredocs
//! (`RUN <<EOF`, `COPY <<-EOT /dest`, `<<'EOF'`, `<<"EOF"`), case-insensitive
//! instructions, BuildKit `--mount` / `--chmod` / `--from` / `--link` flags,
//! JSON exec arrays, `$VAR` / `${VAR:-default}` expansions, parser directives
//! (`# syntax=`, `# escape=`, `# check=`), and backslash/backtick line
//! continuations with interleaved comments.

use ironoak_abi::{
    CAPTURE_STRIP_TABS, CAPTURE_TRIM_PAIR, Grammar, MODE_BEGIN, MODE_CLOSE, MODE_ENTER, MODE_OPEN,
    MODE_POP, MODE_PUSH, MODE_STAY, MODE_SWITCH, ModeAction, ModeGrammar,
};
use ironoak_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};
use std::sync::OnceLock;

pub fn grammar() -> &'static Grammar {
    tables().as_abi()
}

pub fn mode_grammar() -> &'static ModeGrammar {
    tables().as_mode_abi().expect("Dockerfile lexer modes")
}

pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| build().expect("valid built-in Dockerfile grammar"))
}

fn stay() -> ModeAction {
    ModeAction {
        operation: MODE_STAY,
        target: 0,
    }
}

fn push(mode: LexerMode) -> ModeAction {
    ModeAction {
        operation: MODE_PUSH,
        target: mode.id(),
    }
}

fn pop() -> ModeAction {
    ModeAction {
        operation: MODE_POP,
        target: 0,
    }
}

fn switch(mode: LexerMode) -> ModeAction {
    ModeAction {
        operation: MODE_SWITCH,
        target: mode.id(),
    }
}

fn enter(return_mode: LexerMode, nested_mode: LexerMode) -> ModeAction {
    ModeAction {
        operation: MODE_ENTER,
        target: (return_mode.id() << 16) | nested_mode.id(),
    }
}

fn begin_returning_to(mode: LexerMode) -> ModeAction {
    ModeAction {
        operation: MODE_BEGIN,
        target: mode.id() + 1,
    }
}

fn ci_keyword(word: &str) -> Regex {
    Regex::sequence(word.bytes().map(|b| {
        if b.is_ascii_alphabetic() {
            Regex::bytes([b.to_ascii_lowercase(), b.to_ascii_uppercase()])
        } else {
            Regex::byte(b)
        }
    }))
}

fn bytes_except(excluded: &[u8]) -> Regex {
    let mut ranges = Vec::new();
    let mut start: Option<u8> = None;
    for byte in 0u8..=255u8 {
        if excluded.contains(&byte) {
            if let Some(s) = start.take() {
                ranges.push((s, byte - 1));
            }
        } else if start.is_none() {
            start = Some(byte);
        }
    }
    if let Some(s) = start {
        ranges.push((s, 255));
    }
    Regex::Bytes(ranges)
}

fn build() -> Result<OwnedGrammar, ironoak_grammar::CompileError> {
    let mut g = GrammarBuilder::new();
    g.merge_compatible_states(true);
    g.limits(Limits {
        max_dfa_states: 8_192,
        max_lr_states: 8_192,
        ..Limits::default()
    });

    // Modes:
    // 0 (DEFAULT): line_start — parser directives, comments, instruction keywords
    // 1: args_start — right after instruction keyword / flags; recognizes `--flag=...`, `[` JSON array, `<<` heredocs, words, quotes, `$VAR`
    // 2: args_rest — after non-flag args on an instruction line; recognizes `<<` heredocs, quotes, `$VAR`, plain words
    // 3: kv_mode — for ENV / LABEL / ARG keys (`key=value`, `key value`, quotes, `$VAR`)
    // 4: kv_val_mode — right after `=` in ENV / LABEL / ARG (allows `=` inside values like `GOFLAGS=-mod=vendor`)
    // 5: from_mode — for FROM (`--platform=...`, image, `AS`, stage)
    // 6: healthcheck_mode — for HEALTHCHECK (`--flags`, `NONE`, `CMD` -> `args_start`)
    // 7: json_mode — JSON exec string array `["cmd", "arg"]`
    // 8: heredoc_delim — captures `EOF` / `'EOF'` / `"EOF"` (no tab strip)
    // 9: heredoc_delim_strip — captures `EOF` / `'EOF'` / `"EOF"` (`<<-` tab strip)
    // 10: heredoc_body — dynamic heredoc body lines until closing delimiter
    let line_start = LexerMode::DEFAULT;
    let args_start = g.lexer_mode("args_start");
    let args_rest = g.lexer_mode("args_rest");
    let kv_mode = g.lexer_mode("kv_mode");
    let kv_val_mode = g.lexer_mode("kv_val_mode");
    let from_mode = g.lexer_mode("from_mode");
    let healthcheck_mode = g.lexer_mode("healthcheck_mode");
    let json_mode = g.lexer_mode("json_mode");
    let heredoc_delim = g.lexer_mode("heredoc_delim");
    let heredoc_delim_strip = g.lexer_mode("heredoc_delim_strip");
    let heredoc_body = g.lexer_mode("heredoc_body");

    // -------------------------------------------------------------------------
    // Skipped tokens
    // -------------------------------------------------------------------------
    let bom = g.skip("bom", Regex::literal([0xEF, 0xBB, 0xBF]));
    g.set_token_modes(bom, &[line_start]);

    let hspace = g.skip("hspace", Regex::bytes(b" \t").one_or_more());
    g.set_token_modes(
        hspace,
        &[
            line_start,
            args_start,
            args_rest,
            kv_mode,
            from_mode,
            healthcheck_mode,
            heredoc_delim,
            heredoc_delim_strip,
        ],
    );

    // Space after a KV value terminates the value and returns to `kv_mode` for the next pair.
    let kv_val_space = g.skip("kv_val_space", Regex::bytes(b" \t").one_or_more());
    g.set_token_modes(kv_val_space, &[kv_val_mode]);
    g.mode_action(kv_val_mode, kv_val_space, switch(kv_mode));

    let json_ws = g.skip("json_ws", Regex::bytes(b" \t\r\n").one_or_more());
    g.set_token_modes(json_ws, &[json_mode]);

    // Line continuations: `\` or Windows `` ` `` followed by optional spaces, newline,
    // and zero or more interleaved comment or blank lines (BuildKit & Docker spec).
    let nl = Regex::sequence([Regex::byte(b'\r').optional(), Regex::byte(b'\n')]);
    let comment_or_blank_line = Regex::choice([
        Regex::sequence([
            Regex::bytes(b" \t").zero_or_more(),
            Regex::byte(b'#'),
            bytes_except(b"\r\n").zero_or_more(),
            nl.clone(),
        ]),
        Regex::sequence([Regex::bytes(b" \t").zero_or_more(), nl.clone()]),
    ]);
    let line_continuation = g.skip(
        "line_continuation",
        Regex::sequence([
            Regex::bytes(b"\\`"),
            Regex::bytes(b" \t").zero_or_more(),
            nl.clone(),
            comment_or_blank_line.zero_or_more(),
        ]),
    );
    g.set_token_modes(
        line_continuation,
        &[
            args_start,
            args_rest,
            kv_mode,
            kv_val_mode,
            from_mode,
            healthcheck_mode,
            json_mode,
        ],
    );

    // Parser directives (`# syntax=...`, `# escape=...`, `# check=...`) declared BEFORE `comment`
    let parser_directive = g.terminal(
        "parser_directive",
        Regex::sequence([
            Regex::byte(b'#'),
            Regex::bytes(b" \t").zero_or_more(),
            Regex::choice([
                ci_keyword("syntax"),
                ci_keyword("escape"),
                ci_keyword("check"),
            ]),
            Regex::bytes(b" \t").zero_or_more(),
            Regex::byte(b'='),
            bytes_except(b"\r\n").zero_or_more(),
        ]),
        true,
    );
    g.set_token_modes(parser_directive, &[line_start]);

    let comment = g.skip(
        "comment",
        Regex::sequence([Regex::byte(b'#'), bytes_except(b"\r\n").zero_or_more()]),
    );
    g.set_token_modes(comment, &[line_start]);

    // -------------------------------------------------------------------------
    // Newlines (with `MODE_BEGIN` to trigger any pending heredoc body)
    // -------------------------------------------------------------------------
    let newline = g.terminal("newline", nl.clone(), false);
    g.set_token_modes(
        newline,
        &[
            line_start,
            args_start,
            args_rest,
            kv_mode,
            kv_val_mode,
            from_mode,
            healthcheck_mode,
        ],
    );
    for mode in [
        args_start,
        args_rest,
        kv_mode,
        kv_val_mode,
        from_mode,
        healthcheck_mode,
    ] {
        g.mode_action(mode, newline, begin_returning_to(line_start));
    }

    // -------------------------------------------------------------------------
    // Instruction keywords (case-insensitive, only in `line_start`)
    // -------------------------------------------------------------------------
    let kw_from = g.terminal("FROM", ci_keyword("FROM"), false);
    let kw_run = g.terminal("RUN", ci_keyword("RUN"), false);
    let kw_cmd = g.terminal("CMD", ci_keyword("CMD"), false);
    let kw_entrypoint = g.terminal("ENTRYPOINT", ci_keyword("ENTRYPOINT"), false);
    let kw_copy = g.terminal("COPY", ci_keyword("COPY"), false);
    let kw_add = g.terminal("ADD", ci_keyword("ADD"), false);
    let kw_env = g.terminal("ENV", ci_keyword("ENV"), false);
    let kw_arg = g.terminal("ARG", ci_keyword("ARG"), false);
    let kw_label = g.terminal("LABEL", ci_keyword("LABEL"), false);
    let kw_workdir = g.terminal("WORKDIR", ci_keyword("WORKDIR"), false);
    let kw_expose = g.terminal("EXPOSE", ci_keyword("EXPOSE"), false);
    let kw_volume = g.terminal("VOLUME", ci_keyword("VOLUME"), false);
    let kw_user = g.terminal("USER", ci_keyword("USER"), false);
    let kw_shell = g.terminal("SHELL", ci_keyword("SHELL"), false);
    let kw_stopsignal = g.terminal("STOPSIGNAL", ci_keyword("STOPSIGNAL"), false);
    let kw_healthcheck = g.terminal("HEALTHCHECK", ci_keyword("HEALTHCHECK"), false);
    let kw_onbuild = g.terminal("ONBUILD", ci_keyword("ONBUILD"), false);
    let kw_maintainer = g.terminal("MAINTAINER", ci_keyword("MAINTAINER"), false);

    g.set_token_modes(kw_from, &[line_start]);
    g.mode_action(line_start, kw_from, switch(from_mode));

    for kw in [kw_env, kw_arg, kw_label] {
        g.set_token_modes(kw, &[line_start]);
        g.mode_action(line_start, kw, switch(kv_mode));
    }

    g.set_token_modes(kw_healthcheck, &[line_start]);
    g.mode_action(line_start, kw_healthcheck, switch(healthcheck_mode));

    // ONBUILD stays in `line_start` so the nested instruction keyword is lexed normally.
    g.set_token_modes(kw_onbuild, &[line_start]);
    g.mode_action(line_start, kw_onbuild, stay());

    for kw in [
        kw_run,
        kw_cmd,
        kw_entrypoint,
        kw_copy,
        kw_add,
        kw_workdir,
        kw_expose,
        kw_volume,
        kw_user,
        kw_shell,
        kw_stopsignal,
        kw_maintainer,
    ] {
        g.set_token_modes(kw, &[line_start]);
        g.mode_action(line_start, kw, switch(args_start));
    }

    // -------------------------------------------------------------------------
    // Sub-keywords & Flags (`--mount=...`, `--from=...`, `AS`, `NONE`, `CMD`)
    // -------------------------------------------------------------------------
    let kw_as = g.terminal("AS", ci_keyword("AS"), false);
    g.set_token_modes(kw_as, &[from_mode]);

    let kw_none = g.terminal("NONE", ci_keyword("NONE"), false);
    g.set_token_modes(kw_none, &[healthcheck_mode]);

    let kw_hc_cmd = g.terminal("HEALTHCHECK_CMD", ci_keyword("CMD"), false);
    g.set_token_modes(kw_hc_cmd, &[healthcheck_mode]);
    g.mode_action(healthcheck_mode, kw_hc_cmd, switch(args_start));

    let param = g.terminal(
        "param",
        Regex::sequence([
            Regex::literal("--"),
            Regex::choice([
                Regex::range(b'a', b'z'),
                Regex::range(b'A', b'Z'),
                Regex::range(b'0', b'9'),
                Regex::bytes(b"_-"),
            ])
            .one_or_more(),
            Regex::sequence([
                Regex::byte(b'='),
                Regex::choice([
                    // Allow quoted segments inside flag value e.g. `--mount="type=cache,target=/foo"`
                    Regex::sequence([
                        Regex::byte(b'"'),
                        Regex::choice([
                            bytes_except(b"\"\\\r\n"),
                            Regex::sequence([Regex::byte(b'\\'), bytes_except(b"\r\n")]),
                        ])
                        .zero_or_more(),
                        Regex::byte(b'"'),
                    ]),
                    Regex::sequence([Regex::bytes(b"\\`"), bytes_except(b" \t\r\n")]),
                    bytes_except(b" \t\r\n\\`"),
                ])
                .zero_or_more(),
            ])
            .optional(),
        ]),
        true,
    );
    g.set_token_modes(param, &[args_start, from_mode, healthcheck_mode]);

    // -------------------------------------------------------------------------
    // JSON exec array mode (`["/bin/sh", "-c", "echo hi"]`)
    // Only enter `json_mode` when `[` begins a JSON array (`[]` or `["..."` followed by `,` or `]`),
    // so shell POSIX test commands like `RUN [ "$FOO" = "true" ] && exit 0` stay in shell args mode.
    // -------------------------------------------------------------------------
    let json_str_re = Regex::sequence([
        Regex::byte(b'"'),
        Regex::choice([
            bytes_except(b"\"\\\r\n"),
            Regex::sequence([Regex::byte(b'\\'), bytes_except(b"\r\n")]),
        ])
        .zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let lbracket = g.terminal(
        "[",
        Regex::sequence([
            Regex::byte(b'['),
            Regex::bytes(b" \t").zero_or_more(),
            Regex::choice([
                Regex::byte(b']'),
                Regex::sequence([
                    json_str_re.clone(),
                    Regex::bytes(b" \t").zero_or_more(),
                    Regex::bytes(b",]"),
                ]),
            ]),
        ]),
        false,
    );
    g.set_token_modes(lbracket, &[args_start]);
    g.mode_action(
        args_start,
        lbracket,
        enter(args_rest, json_mode).with_prefix(1),
    );

    let rbracket = g.terminal("]", Regex::byte(b']'), false);
    g.set_token_modes(rbracket, &[json_mode]);
    g.mode_action(json_mode, rbracket, pop());

    let json_comma = g.terminal(",", Regex::byte(b','), false);
    g.set_token_modes(json_comma, &[json_mode]);

    let json_string = g.terminal("json_string", json_str_re, true);
    g.set_token_modes(json_string, &[json_mode]);

    // -------------------------------------------------------------------------
    // BuildKit & Shell Heredocs (`<<EOF`, `<<-EOF`, `<<"EOF"`, `<<'EOF'`)
    // -------------------------------------------------------------------------
    let heredoc_op = g.terminal("<<", Regex::literal("<<"), false);
    let heredoc_strip_op = g.terminal("<<-", Regex::literal("<<-"), false);
    g.set_token_modes(heredoc_op, &[args_start, args_rest]);
    g.set_token_modes(heredoc_strip_op, &[args_start, args_rest]);
    g.mode_action(args_start, heredoc_op, enter(args_rest, heredoc_delim));
    g.mode_action(args_rest, heredoc_op, push(heredoc_delim));
    g.mode_action(
        args_start,
        heredoc_strip_op,
        enter(args_rest, heredoc_delim_strip),
    );
    g.mode_action(args_rest, heredoc_strip_op, push(heredoc_delim_strip));

    let ident_delim = Regex::choice([
        Regex::range(b'A', b'Z'),
        Regex::range(b'a', b'z'),
        Regex::range(b'0', b'9'),
        Regex::bytes(b"_.-"),
    ])
    .one_or_more();
    let heredoc_unquoted_delim = g.terminal("heredoc_delimiter", ident_delim.clone(), true);
    let heredoc_quoted_delim = g.terminal(
        "heredoc_quoted_delimiter",
        Regex::choice([
            Regex::sequence([Regex::byte(b'"'), ident_delim.clone(), Regex::byte(b'"')]),
            Regex::sequence([Regex::byte(b'\''), ident_delim, Regex::byte(b'\'')]),
        ]),
        true,
    );
    g.set_token_modes(
        heredoc_unquoted_delim,
        &[heredoc_delim, heredoc_delim_strip],
    );
    g.set_token_modes(heredoc_quoted_delim, &[heredoc_delim, heredoc_delim_strip]);

    let heredoc_close = g.terminal(
        "heredoc_end",
        Regex::sequence([Regex::byte(0xFF), Regex::byte(0xFE)]), // dynamically matched by runtime
        true,
    );
    g.set_token_modes(heredoc_close, &[heredoc_body]);
    g.mode_action(heredoc_body, heredoc_close, pop());

    let heredoc_line = g.terminal(
        "heredoc_line",
        Regex::choice([
            Regex::sequence([bytes_except(b"\r\n").one_or_more(), nl.clone().optional()]),
            nl.clone(),
        ]),
        false,
    );
    g.set_token_modes(heredoc_line, &[heredoc_body]);

    g.capture_delimiter(
        heredoc_delim,
        heredoc_unquoted_delim,
        heredoc_body,
        heredoc_close,
        0,
    );
    g.capture_delimiter(
        heredoc_delim,
        heredoc_quoted_delim,
        heredoc_body,
        heredoc_close,
        CAPTURE_TRIM_PAIR,
    );
    g.capture_delimiter(
        heredoc_delim_strip,
        heredoc_unquoted_delim,
        heredoc_body,
        heredoc_close,
        CAPTURE_STRIP_TABS,
    );
    g.capture_delimiter(
        heredoc_delim_strip,
        heredoc_quoted_delim,
        heredoc_body,
        heredoc_close,
        CAPTURE_TRIM_PAIR | CAPTURE_STRIP_TABS,
    );

    // -------------------------------------------------------------------------
    // Expansions (`$VAR`, `${VAR}`, `${VAR:-default}`), Strings, Words, KV `=`
    // -------------------------------------------------------------------------
    let ident_start = Regex::choice([
        Regex::range(b'A', b'Z'),
        Regex::range(b'a', b'z'),
        Regex::byte(b'_'),
    ]);
    let ident_cont = Regex::choice([
        Regex::range(b'A', b'Z'),
        Regex::range(b'a', b'z'),
        Regex::range(b'0', b'9'),
        Regex::byte(b'_'),
    ]);
    let expansion_re = Regex::choice([
        Regex::sequence([
            Regex::byte(b'$'),
            ident_start.clone(),
            ident_cont.clone().zero_or_more(),
        ]),
        Regex::sequence([
            Regex::literal("${"),
            bytes_except(b"}\r\n").one_or_more(),
            Regex::byte(b'}'),
        ]),
    ]);
    let expansion = g.terminal("expansion", expansion_re.clone(), true);
    g.set_token_modes(expansion, &[args_start, args_rest, kv_mode, from_mode]);
    g.mode_action(args_start, expansion, switch(args_rest));

    let kv_val_expansion = g.terminal("kv_val_expansion", expansion_re, true);
    g.set_token_modes(kv_val_expansion, &[kv_val_mode]);

    // Quoted strings (multiline allowed in ENV/LABEL/RUN via line continuation or literal newline)
    let dquote_re = Regex::sequence([
        Regex::byte(b'"'),
        Regex::choice([
            bytes_except(b"\"\\"),
            Regex::sequence([Regex::byte(b'\\'), Regex::range(0, 255)]),
        ])
        .zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let squote_re = Regex::sequence([
        Regex::byte(b'\''),
        bytes_except(b"'").zero_or_more(),
        Regex::byte(b'\''),
    ]);
    let double_quoted_string = g.terminal("double_quoted_string", dquote_re.clone(), true);
    let single_quoted_string = g.terminal("single_quoted_string", squote_re.clone(), true);
    g.set_token_modes(double_quoted_string, &[args_start, args_rest, kv_mode]);
    g.set_token_modes(single_quoted_string, &[args_start, args_rest, kv_mode]);
    g.mode_action(args_start, double_quoted_string, switch(args_rest));
    g.mode_action(args_start, single_quoted_string, switch(args_rest));

    let kv_val_dquote = g.terminal("kv_val_dquote", dquote_re, true);
    let kv_val_squote = g.terminal("kv_val_squote", squote_re, true);
    g.set_token_modes(kv_val_dquote, &[kv_val_mode]);
    g.set_token_modes(kv_val_squote, &[kv_val_mode]);

    // Here-string `<<<` wins over `<<` heredoc operator by maximal munch!
    let here_string = g.terminal("<<<", Regex::literal("<<<"), false);
    g.set_token_modes(here_string, &[args_start, args_rest]);
    g.mode_action(args_start, here_string, switch(args_rest));

    // Plain words in `args_start` and `args_rest`:
    // Stop before whitespace, newline, `$`, `"`, `'`, `<<`, and trailing `\`/`\`` before newline
    // so `echo hello\\\n  world` triggers `line_continuation` cleanly.
    let arg_safe = bytes_except(b" \t\r\n$\"'<\\`");
    let arg_atom = Regex::choice([
        arg_safe.clone(),
        Regex::sequence([Regex::byte(b'<'), arg_safe.clone()]),
        Regex::sequence([Regex::bytes(b"\\`"), bytes_except(b" \t\r\n")]),
    ]);
    let arg_word = g.terminal(
        "arg_word",
        Regex::choice([
            Regex::sequence([arg_atom.one_or_more(), Regex::byte(b'<').optional()]),
            Regex::byte(b'<'),
            Regex::byte(b'$'),
            Regex::bytes(b"\\`"),
        ]),
        false,
    );
    g.set_token_modes(arg_word, &[args_start, args_rest]);
    g.mode_action(args_start, arg_word, switch(args_rest));

    let bare_quote = g.terminal("bare_quote", Regex::bytes(b"\"'"), false);
    g.set_token_modes(bare_quote, &[args_start, args_rest]);
    g.mode_action(args_start, bare_quote, switch(args_rest));

    // KV mode tokens (`ENV`, `ARG`, `LABEL`)
    // `=` followed by whitespace or newline denotes an empty value (`ARG FOO= BAR=1`);
    // `=` directly followed by a non-whitespace value byte switches to `kv_val_mode`
    // where `=` inside values (e.g. `ENV GOFLAGS=-mod=vendor`) is treated as plain text.
    let eq_empty = g.terminal(
        "eq_empty",
        Regex::sequence([Regex::byte(b'='), Regex::bytes(b" \t\r\n")]),
        false,
    );
    g.set_token_modes(eq_empty, &[kv_mode]);
    g.mode_action(kv_mode, eq_empty, stay().with_prefix(1));

    let eq = g.terminal("=", Regex::byte(b'='), false);
    g.set_token_modes(eq, &[kv_mode]);
    g.mode_action(kv_mode, eq, switch(kv_val_mode));

    let kv_safe = bytes_except(b" \t\r\n=$\"'\\`");
    let kv_word = g.terminal(
        "kv_word",
        Regex::choice([
            Regex::choice([
                kv_safe,
                Regex::sequence([Regex::bytes(b"\\`"), bytes_except(b" \t\r\n")]),
            ])
            .one_or_more(),
            Regex::byte(b'$'),
            Regex::bytes(b"\\`"),
        ]),
        true,
    );
    g.set_token_modes(kv_word, &[kv_mode]);

    let kv_val_safe = bytes_except(b" \t\r\n$\"'\\`");
    let kv_val_word = g.terminal(
        "kv_val_word",
        Regex::choice([
            Regex::choice([
                kv_val_safe,
                Regex::sequence([Regex::bytes(b"\\`"), bytes_except(b" \t\r\n")]),
            ])
            .one_or_more(),
            Regex::byte(b'$'),
            Regex::bytes(b"\\`"),
        ]),
        true,
    );
    g.set_token_modes(kv_val_word, &[kv_val_mode]);

    // FROM mode tokens (`image:tag@sha256:...`, `stage_name`)
    let from_word = g.terminal(
        "image_spec",
        Regex::choice([bytes_except(b" \t\r\n$").one_or_more(), Regex::byte(b'$')]),
        true,
    );
    g.set_token_modes(from_word, &[from_mode]);

    // Ensure `open`/`close` unused warning doesn't fire (keep imports clean)
    let _ = (MODE_OPEN, MODE_CLOSE);

    // -------------------------------------------------------------------------
    // Nonterminals
    // -------------------------------------------------------------------------
    let source_file = g.nonterminal("source_file", true);
    let lines = g.nonterminal("_lines", false);
    let line = g.nonterminal("_line", false);
    let item = g.nonterminal("_item", false);
    let instruction = g.nonterminal("_instruction", false);

    let from_instruction = g.nonterminal("from_instruction", true);
    let run_instruction = g.nonterminal("run_instruction", true);
    let cmd_instruction = g.nonterminal("cmd_instruction", true);
    let entrypoint_instruction = g.nonterminal("entrypoint_instruction", true);
    let copy_instruction = g.nonterminal("copy_instruction", true);
    let add_instruction = g.nonterminal("add_instruction", true);
    let env_instruction = g.nonterminal("env_instruction", true);
    let arg_instruction = g.nonterminal("arg_instruction", true);
    let label_instruction = g.nonterminal("label_instruction", true);
    let workdir_instruction = g.nonterminal("workdir_instruction", true);
    let expose_instruction = g.nonterminal("expose_instruction", true);
    let volume_instruction = g.nonterminal("volume_instruction", true);
    let user_instruction = g.nonterminal("user_instruction", true);
    let shell_instruction = g.nonterminal("shell_instruction", true);
    let stopsignal_instruction = g.nonterminal("stopsignal_instruction", true);
    let healthcheck_instruction = g.nonterminal("healthcheck_instruction", true);
    let onbuild_instruction = g.nonterminal("onbuild_instruction", true);
    let maintainer_instruction = g.nonterminal("maintainer_instruction", true);

    let params = g.nonterminal("_params", false);
    let from_image = g.nonterminal("_from_image", false);
    let from_image_part = g.nonterminal("_from_image_part", false);
    let stage_name = g.nonterminal("stage_name", true);
    let args_body = g.nonterminal("_args_body", false);
    let arg_items = g.nonterminal("_arg_items", false);
    let arg_item = g.nonterminal("_arg_item", false);
    let json_string_array = g.nonterminal("json_string_array", true);
    let json_elems_opt = g.nonterminal("_json_elems_opt", false);
    let json_elems = g.nonterminal("_json_elems", false);
    let heredoc_marker = g.nonterminal("heredoc_marker", true);
    let heredoc_block = g.nonterminal("heredoc_block", true);
    let heredoc_lines = g.nonterminal("_heredoc_lines", false);
    let kv_items = g.nonterminal("_kv_items", false);
    let kv_item = g.nonterminal("_kv_item", false);
    let kv_atom = g.nonterminal("_kv_atom", false);
    let kv_value = g.nonterminal("_kv_value", false);
    let kv_val_atom = g.nonterminal("_kv_val_atom", false);
    let pair = g.nonterminal("pair", true);

    // -------------------------------------------------------------------------
    // Document structure
    // -------------------------------------------------------------------------
    g.production(source_file, []);
    g.production(source_file, [lines]);
    g.production(source_file, [lines, item]);
    g.production(source_file, [item]);

    g.production(lines, [line]);
    g.production(lines, [lines, line]);

    g.production(line, [newline]);
    g.production(line, [item, newline]);
    g.production(line, [heredoc_block]);

    g.production(item, [parser_directive]);
    g.production(item, [instruction]);

    g.production(heredoc_block, [heredoc_close]);
    g.production(heredoc_block, [heredoc_lines, heredoc_close]);
    g.production(heredoc_lines, [heredoc_line]);
    g.production(heredoc_lines, [heredoc_lines, heredoc_line]);

    // -------------------------------------------------------------------------
    // Instructions
    // -------------------------------------------------------------------------
    for inst in [
        from_instruction,
        run_instruction,
        cmd_instruction,
        entrypoint_instruction,
        copy_instruction,
        add_instruction,
        env_instruction,
        arg_instruction,
        label_instruction,
        workdir_instruction,
        expose_instruction,
        volume_instruction,
        user_instruction,
        shell_instruction,
        stopsignal_instruction,
        healthcheck_instruction,
        onbuild_instruction,
        maintainer_instruction,
    ] {
        g.production(instruction, [inst]);
    }

    // FROM [--platform=...] image [AS stage]
    g.production(from_instruction, [kw_from, from_image]);
    g.production(from_instruction, [kw_from, params, from_image]);
    g.production(from_instruction, [kw_from, from_image, kw_as, stage_name]);
    g.production(
        from_instruction,
        [kw_from, params, from_image, kw_as, stage_name],
    );
    g.production(from_image, [from_image_part]);
    g.production(from_image, [from_image, from_image_part]);
    g.production(from_image_part, [from_word]);
    g.production(from_image_part, [expansion]);
    g.production(stage_name, [from_word]);
    g.production(stage_name, [expansion]);

    // Params (`--flag`, `--flag=val`)
    g.production(params, [param]);
    g.production(params, [params, param]);

    // RUN / COPY / ADD (optional leading `--flags`, then JSON array or shell/heredoc args)
    for inst_nt_and_kw in [
        (run_instruction, kw_run),
        (copy_instruction, kw_copy),
        (add_instruction, kw_add),
    ] {
        let (nt, kw) = inst_nt_and_kw;
        g.production(nt, [kw, args_body]);
        g.production(nt, [kw, params, args_body]);
    }

    // CMD / ENTRYPOINT / WORKDIR / EXPOSE / VOLUME / USER / SHELL / STOPSIGNAL / MAINTAINER
    for (nt, kw) in [
        (cmd_instruction, kw_cmd),
        (entrypoint_instruction, kw_entrypoint),
        (workdir_instruction, kw_workdir),
        (expose_instruction, kw_expose),
        (volume_instruction, kw_volume),
        (user_instruction, kw_user),
        (shell_instruction, kw_shell),
        (stopsignal_instruction, kw_stopsignal),
        (maintainer_instruction, kw_maintainer),
    ] {
        g.production(nt, [kw, args_body]);
        g.production(nt, [kw, params, args_body]);
    }

    // HEALTHCHECK [--flags] CMD ... | HEALTHCHECK NONE
    g.production(healthcheck_instruction, [kw_healthcheck, kw_none]);
    g.production(
        healthcheck_instruction,
        [kw_healthcheck, kw_hc_cmd, args_body],
    );
    g.production(
        healthcheck_instruction,
        [kw_healthcheck, params, kw_hc_cmd, args_body],
    );

    // ONBUILD <instruction>
    g.production(onbuild_instruction, [kw_onbuild, instruction]);

    // ENV / ARG / LABEL
    for (nt, kw) in [
        (env_instruction, kw_env),
        (arg_instruction, kw_arg),
        (label_instruction, kw_label),
    ] {
        g.production(nt, [kw, kv_items]);
    }
    g.production(kv_items, [kv_item]);
    g.production(kv_items, [kv_items, kv_item]);
    g.production(kv_item, [pair]);
    g.production(kv_item, [kv_atom]);
    g.production(pair, [kv_atom, eq_empty]);
    g.production(pair, [kv_atom, eq, kv_value]);
    g.production(kv_value, [kv_val_atom]);
    g.production(kv_value, [kv_value, kv_val_atom]);
    g.production(kv_val_atom, [kv_val_word]);
    g.production(kv_val_atom, [kv_val_dquote]);
    g.production(kv_val_atom, [kv_val_squote]);
    g.production(kv_val_atom, [kv_val_expansion]);
    g.production(kv_atom, [kv_word]);
    g.production(kv_atom, [double_quoted_string]);
    g.production(kv_atom, [single_quoted_string]);
    g.production(kv_atom, [expansion]);

    // Argument bodies: JSON exec array (optionally followed by trailing items? No, standalone)
    // or 1+ shell/path/heredoc items.
    g.production(args_body, [json_string_array]);
    g.production(args_body, [arg_items]);

    g.production(json_string_array, [lbracket, json_elems_opt, rbracket]);
    g.production(json_elems_opt, []);
    g.production(json_elems_opt, [json_elems]);
    g.production(json_elems, [json_string]);
    g.production(json_elems, [json_elems, json_comma, json_string]);

    g.production(arg_items, [arg_item]);
    g.production(arg_items, [arg_items, arg_item]);
    for tok in [
        arg_word,
        here_string,
        double_quoted_string,
        single_quoted_string,
        bare_quote,
        expansion,
        heredoc_marker,
    ] {
        g.production(arg_item, [tok]);
    }

    g.production(heredoc_marker, [heredoc_op, heredoc_unquoted_delim]);
    g.production(heredoc_marker, [heredoc_op, heredoc_quoted_delim]);
    g.production(heredoc_marker, [heredoc_strip_op, heredoc_unquoted_delim]);
    g.production(heredoc_marker, [heredoc_strip_op, heredoc_quoted_delim]);

    g.start(source_file);
    g.compile()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammar_compiles_with_zero_conflicts() {
        let compiled = tables();
        assert_eq!(compiled.as_abi().abi_version, ironoak_abi::MODE_ABI_VERSION);
        assert!(compiled.as_abi().state_count > 0);
        assert!(compiled.as_abi().lexer_state_count > 0);
    }
}
