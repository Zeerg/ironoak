#ifndef IRONOAK_H
#define IRONOAK_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define IRONOAK_ABI_VERSION           1u
#define IRONOAK_MODE_ABI_VERSION      2u
#define IRONOAK_CONTEXT_ABI_VERSION   3u
#define IRONOAK_AMBIGUITY_ABI_VERSION 4u
#define IRONOAK_PREFIX_ABI_VERSION    5u

#define IRONOAK_NONE                  0xFFFFFFFFu
#define IRONOAK_EOF                   0u
#define IRONOAK_ERROR                 1u
#define IRONOAK_ACCEPT                INT32_MAX

#define IRONOAK_SYMBOL_NAMED          1u
#define IRONOAK_SYMBOL_SKIP           2u
#define IRONOAK_SYMBOL_NEWLINE        4u
#define IRONOAK_SYMBOL_INDENT         8u
#define IRONOAK_SYMBOL_DEDENT         16u
#define IRONOAK_SYMBOL_OPEN           32u
#define IRONOAK_SYMBOL_CLOSE          64u

#define IRONOAK_NODE_NAMED            1u
#define IRONOAK_NODE_ERROR            2u
#define IRONOAK_NODE_HAS_ERROR        4u

#define IRONOAK_STATUS_OK                     0u
#define IRONOAK_STATUS_INVALID_ABI            1u
#define IRONOAK_STATUS_INVALID_ARGUMENT       2u
#define IRONOAK_STATUS_NODE_CAPACITY          3u
#define IRONOAK_STATUS_STACK_CAPACITY         4u
#define IRONOAK_STATUS_TOKEN_CAPACITY         5u
#define IRONOAK_STATUS_INVALID_TABLE          6u
#define IRONOAK_STATUS_MODE_CAPACITY          7u
#define IRONOAK_STATUS_NAME_BINDING_CAPACITY  8u
#define IRONOAK_STATUS_NAME_SCOPE_CAPACITY    9u
#define IRONOAK_STATUS_AMBIGUITY_CAPACITY     10u

typedef struct ironoak_symbol_name {
    const uint8_t *data;
    size_t len;
} ironoak_symbol_name;

typedef struct ironoak_production {
    uint32_t lhs;
    uint32_t rhs_len;
} ironoak_production;

typedef struct ironoak_grammar {
    uint32_t abi_version;
    uint32_t symbol_count;
    uint32_t terminal_count;
    uint32_t nonterminal_count;
    uint32_t state_count;
    uint32_t production_count;
    uint32_t lexer_state_count;
    uint32_t start_symbol;
    const uint32_t *lex_transitions;
    const uint32_t *lex_accepts;
    const int32_t *parse_actions;
    const uint32_t *parse_gotos;
    const ironoak_production *productions;
    const uint32_t *symbol_flags;
    const ironoak_symbol_name *symbol_names;
} ironoak_grammar;

typedef struct ironoak_mode_action {
    uint32_t operation;
    uint32_t target;
} ironoak_mode_action;

typedef struct ironoak_mode_grammar {
    ironoak_grammar common;
    uint32_t mode_count;
    uint32_t reserved;
    const uint32_t *mode_start_states;
    const ironoak_mode_action *mode_actions;
} ironoak_mode_grammar;

typedef struct ironoak_reduction_action {
    uint32_t operation;
    uint32_t child_index;
    uint32_t symbol;
    uint32_t count;
} ironoak_reduction_action;

typedef struct ironoak_context_grammar {
    ironoak_mode_grammar modes;
    uint32_t classifier_count;
    uint32_t reserved;
    const uint32_t *classifiers;
    const ironoak_reduction_action *reduction_actions;
    const uint32_t *scope_actions;
} ironoak_context_grammar;

typedef struct ironoak_conflict_cell {
    uint32_t state;
    uint32_t terminal;
    uint32_t first_choice;
    uint32_t choice_count;
} ironoak_conflict_cell;

typedef struct ironoak_ambiguity_grammar {
    ironoak_context_grammar context;
    uint32_t conflict_count;
    uint32_t choice_count;
    const uint32_t *conflict_lookup;
    const ironoak_conflict_cell *conflicts;
    const int32_t *choices;
} ironoak_ambiguity_grammar;

typedef struct ironoak_prefix_alternative {
    uint32_t symbol;
    uint32_t prefix_bytes;
} ironoak_prefix_alternative;

typedef struct ironoak_prefix_grammar {
    ironoak_ambiguity_grammar ambiguity;
    const ironoak_prefix_alternative *prefix_alternatives;
} ironoak_prefix_grammar;

typedef struct ironoak_node {
    uint32_t symbol;
    uint32_t flags;
    uint32_t start_byte;
    uint32_t end_byte;
    uint32_t first_child;
    uint32_t last_child;
    uint32_t next_sibling;
    uint32_t parent;
} ironoak_node;

typedef struct ironoak_edit {
    uint32_t start_byte;
    uint32_t old_end_byte;
    uint32_t new_end_byte;
} ironoak_edit;

typedef struct ironoak_parser ironoak_parser;
typedef struct ironoak_tree ironoak_tree;

/* Returns an immutable built-in grammar descriptor (ABI v1–v5), or NULL if unknown. */
const ironoak_grammar *ironoak_language_builtin(const uint8_t *name_ptr, size_t name_len);

/*
 * Creates a parser for a validated ABI v1–v5 grammar descriptor.
 * `grammar` must point to the full backing struct matching `grammar->abi_version`
 * (`ironoak_grammar`, `ironoak_mode_grammar`, `ironoak_context_grammar`,
 * `ironoak_ambiguity_grammar`, or `ironoak_prefix_grammar`) and outlive the
 * parser and all trees it produces.
 */
ironoak_parser *ironoak_parser_new(const ironoak_grammar *grammar);
void ironoak_parser_free(ironoak_parser *parser);

ironoak_tree *ironoak_parser_parse(
    ironoak_parser *parser,
    const uint8_t *source_ptr,
    size_t source_len
);

ironoak_tree *ironoak_parser_reparse(
    ironoak_parser *parser,
    const uint8_t *source_ptr,
    size_t source_len,
    const ironoak_edit *edit
);

void ironoak_tree_free(ironoak_tree *tree);
uint32_t ironoak_tree_root(const ironoak_tree *tree);
const ironoak_node *ironoak_tree_nodes(const ironoak_tree *tree, uint32_t *count_out);
bool ironoak_tree_has_error(const ironoak_tree *tree);
void ironoak_tree_point_for_byte(
    const ironoak_tree *tree,
    size_t byte_offset,
    size_t *row_out,
    size_t *col_out
);

#ifdef __cplusplus
}
#endif

#endif /* IRONOAK_H */
