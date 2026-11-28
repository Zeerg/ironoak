#ifndef IRONOAK_H
#define IRONOAK_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define IRONOAK_ABI_VERSION      1u
#define IRONOAK_MODE_ABI_VERSION 2u
#define IRONOAK_NONE             0xFFFFFFFFu

#define IRONOAK_NODE_NAMED       1u
#define IRONOAK_NODE_ERROR       2u
#define IRONOAK_NODE_HAS_ERROR   4u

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

const ironoak_grammar *ironoak_language_builtin(const uint8_t *name_ptr, size_t name_len);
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
