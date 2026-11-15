#ifndef ASAST_H
#define ASAST_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define ASAST_ABI_VERSION      1u
#define ASAST_MODE_ABI_VERSION 2u
#define ASAST_NONE             0xFFFFFFFFu

#define ASAST_NODE_NAMED       1u
#define ASAST_NODE_ERROR       2u
#define ASAST_NODE_HAS_ERROR   4u

typedef struct asast_symbol_name {
    const uint8_t *data;
    size_t len;
} asast_symbol_name;

typedef struct asast_production {
    uint32_t lhs;
    uint32_t rhs_len;
} asast_production;

typedef struct asast_grammar {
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
    const asast_production *productions;
    const uint32_t *symbol_flags;
    const asast_symbol_name *symbol_names;
} asast_grammar;

typedef struct asast_node {
    uint32_t symbol;
    uint32_t flags;
    uint32_t start_byte;
    uint32_t end_byte;
    uint32_t first_child;
    uint32_t last_child;
    uint32_t next_sibling;
    uint32_t parent;
} asast_node;

typedef struct asast_edit {
    uint32_t start_byte;
    uint32_t old_end_byte;
    uint32_t new_end_byte;
} asast_edit;

typedef struct asast_parser asast_parser;
typedef struct asast_tree asast_tree;

const asast_grammar *asast_language_builtin(const uint8_t *name_ptr, size_t name_len);
asast_parser *asast_parser_new(const asast_grammar *grammar);
void asast_parser_free(asast_parser *parser);

asast_tree *asast_parser_parse(
    asast_parser *parser,
    const uint8_t *source_ptr,
    size_t source_len
);

asast_tree *asast_parser_reparse(
    asast_parser *parser,
    const uint8_t *source_ptr,
    size_t source_len,
    const asast_edit *edit
);

void asast_tree_free(asast_tree *tree);
uint32_t asast_tree_root(const asast_tree *tree);
const asast_node *asast_tree_nodes(const asast_tree *tree, uint32_t *count_out);
bool asast_tree_has_error(const asast_tree *tree);
void asast_tree_point_for_byte(
    const asast_tree *tree,
    size_t byte_offset,
    size_t *row_out,
    size_t *col_out
);

#ifdef __cplusplus
}
#endif

#endif /* ASAST_H */
