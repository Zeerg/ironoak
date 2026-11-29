/* Structural Python declaration indexing. No expression AST or syntax validator.
 * Leaf function: hot state stays in registers (zero stack traffic in main loops):
 *   x19=ctx, x20=source, x21=source_len, x22=pos, x23=decls, x24=scopes,
 *   w25=decl_count, w26=scope_len, w27=line, w28=line_start,
 *   w14=indent, w15=brackets, w16=pending_kind, w17=stmt_start,
 *   w13=last_end, w8=last_line.
 * Cold pending declaration metadata on stack: [sp,#124] indent, [sp,#132] line, [sp,#136] start. */
#ifdef __APPLE__
#define ENTRY(name) _##name
#else
#define ENTRY(name) name
#endif

.text
.p2align 2
.globl ENTRY(ironoak_python_index)
ENTRY(ironoak_python_index):
    cbz x0, .Lpi_null
    stp x29, x30, [sp, #-192]!
    mov x29, sp
    stp x19, x20, [sp, #16]
    stp x21, x22, [sp, #32]
    stp x23, x24, [sp, #48]
    stp x25, x26, [sp, #64]
    stp x27, x28, [sp, #80]
    mov x19, x0
    ldp x20, x21, [x19]
    ldr x23, [x19, #16]
    ldr x24, [x19, #32]
    str wzr, [x19, #28]
    str wzr, [x19, #44]
    mov w9, #-1
    str w9, [x19, #48]
    mov x22, #0
    mov w25, #0
    mov w26, #0
    mov w27, #1
    mov w28, #1                  /* line_start = 1 */
    lsr x9, x21, #32
    cbnz x9, .Lpi_argument
    cbz x21, .Lpi_success
    cbz x20, .Lpi_argument
    cbz x23, .Lpi_argument
    cbz x24, .Lpi_argument
    mov w14, #0                  /* indent = 0 */
    mov w15, #0                  /* brackets = 0 */
    mov w16, #0                  /* pending_kind = 0 */
    mov w17, #1                  /* stmt_start = 1 */
    mov w13, #0                  /* last_end = 0 */
    mov w8, #0                   /* last_line = 0 */
    stp wzr, wzr, [sp, #124]
    str wzr, [sp, #136]
    /* Preload NEON constants for 16B single-reg tbl body-line scanner:
     *   v16 = 128-bit bitmap of the 13 special Python bytes {0,10,13,34,35,39,40,41,91,92,93,123,125}
     *   v18 = {1,2,4,8,16,32,64,128, 1,2,4,8,16,32,64,128}
     *   v19 = {7,7,...,7} */
    movz x9, #0x2401
    movk x9, #0x0000, lsl #16
    movk x9, #0x038c, lsl #32
    movk x9, #0x0000, lsl #48
    movz x10, #0x0000
    movk x10, #0x3800, lsl #16
    movk x10, #0x0000, lsl #32
    movk x10, #0x2800, lsl #48
    ins v16.d[0], x9
    ins v16.d[1], x10
    movz x9, #0x0201
    movk x9, #0x0804, lsl #16
    movk x9, #0x2010, lsl #32
    movk x9, #0x8040, lsl #48
    dup v18.2d, x9
    movi v19.16b, #7

.Lpi_loop:
    cmp x22, x21
    b.hs .Lpi_eof
    /* Mid-line non-declaration body fast path: 16B single-reg NEON tbl skips all
     * ordinary identifiers, operators, numbers, and spaces straight to the next special byte! */
    orr w10, w28, w16
    orr w10, w10, w17
    cbz w10, .Lpi_body_fast
.Lpi_dispatch_one:
    ldrb w9, [x20, x22]
    /* Frequency-ordered dispatch: spaces, ASCII letters (mid-line), newline first. */
    cmp w9, #32
    b.eq .Lpi_space
    cbnz w28, .Lpi_at_line_start
    orr w10, w9, #32
    sub w10, w10, #97
    cmp w10, #25
    b.ls .Lpi_word
    cmp w9, #10
    b.eq .Lpi_newline
    cmp w9, #95
    b.eq .Lpi_word
    cmp w9, #128
    b.hs .Lpi_word
    cmp w9, #35
    b.eq .Lpi_comment
    cmp w9, #39
    b.eq .Lpi_string
    cmp w9, #34
    b.eq .Lpi_string
    cmp w9, #40
    b.eq .Lpi_open
    cmp w9, #41
    b.eq .Lpi_close
    cmp w9, #91
    b.eq .Lpi_open
    cmp w9, #93
    b.eq .Lpi_close
    cmp w9, #123
    b.eq .Lpi_open
    cmp w9, #125
    b.eq .Lpi_close
    cmp w9, #13
    b.eq .Lpi_carriage
    cmp w9, #9
    b.eq .Lpi_skip
    cmp w9, #92
    b.eq .Lpi_backslash
    cmp w9, #12
    b.eq .Lpi_skip
    cbz w9, .Lpi_argument
    mov w16, #0
.Lpi_punctuation:
    mov w17, #0
    add x22, x22, #1
.Lpi_mark:
    mov w13, w22
    mov w8, w27
    b .Lpi_loop

.Lpi_body_fast:
    sub x12, x21, x22
    cmp x12, #16
    b.lo .Lpi_dispatch_one
    mov x10, x22
.Lpi_body_simd:
    ldr q0, [x20, x22]
    ushr v1.16b, v0.16b, #3
    and v2.16b, v0.16b, v19.16b
    tbl v1.16b, {v16.16b}, v1.16b    /* single-reg tbl: bytes >= 128 auto-zero! */
    tbl v2.16b, {v18.16b}, v2.16b
    cmtst v1.16b, v1.16b, v2.16b     /* 0xFF if one of the 13 special bytes */
    shrn v1.8b, v1.8h, #4
    fmov x0, d1
    cbnz x0, .Lpi_body_hit
    add x22, x22, #16
    sub x12, x21, x22
    cmp x12, #16
    b.hs .Lpi_body_simd
    /* Reached within 15 bytes of EOF: sync last_end/last_line from [x10..x22). */
    mov x11, x22
.Lpi_body_eof_trim:
    cmp x11, x10
    b.ls .Lpi_body_tail
    sub x11, x11, #1
    ldrb w9, [x20, x11]
    cmp w9, #32
    b.eq .Lpi_body_eof_trim
    cmp w9, #9
    b.eq .Lpi_body_eof_trim
    cmp w9, #12
    b.eq .Lpi_body_eof_trim
    add w13, w11, #1
    mov w8, w27
.Lpi_body_tail:
    cmp x22, x21
    b.hs .Lpi_eof
    b .Lpi_dispatch_one
.Lpi_body_hit:
    rbit x0, x0
    clz x0, x0
    lsr x0, x0, #2                   /* exact offset 0..15 of special byte */
    add x22, x22, x0
    /* Sync last_end/last_line to last non-ws byte in [x10..x22) (usually 1 byte check!). */
    mov x11, x22
.Lpi_body_trim:
    cmp x11, x10
    b.ls .Lpi_body_special
    sub x11, x11, #1
    ldrb w9, [x20, x11]
    cmp w9, #32
    b.eq .Lpi_body_trim
    cmp w9, #9
    b.eq .Lpi_body_trim
    cmp w9, #12
    b.eq .Lpi_body_trim
    add w13, w11, #1
    mov w8, w27
.Lpi_body_special:
    ldrb w9, [x20, x22]
    cmp w9, #10
    b.eq .Lpi_newline
    cmp w9, #40
    b.eq .Lpi_open
    cmp w9, #41
    b.eq .Lpi_close
    cmp w9, #39
    b.eq .Lpi_string
    cmp w9, #34
    b.eq .Lpi_string
    cmp w9, #35
    b.eq .Lpi_comment
    cmp w9, #91
    b.eq .Lpi_open
    cmp w9, #93
    b.eq .Lpi_close
    cmp w9, #123
    b.eq .Lpi_open
    cmp w9, #125
    b.eq .Lpi_close
    cmp w9, #13
    b.eq .Lpi_carriage
    cmp w9, #92
    b.eq .Lpi_backslash
    b .Lpi_argument

.Lpi_at_line_start:
    cmp w9, #10
    b.eq .Lpi_newline
    cmp w9, #35
    b.eq .Lpi_comment
    cmp w9, #9
    b.eq .Lpi_tab
    cmp w9, #13
    b.eq .Lpi_carriage
    cmp w9, #12
    b.eq .Lpi_formfeed
    cbz w9, .Lpi_argument
.Lpi_close_scopes:
    cbz w26, .Lpi_line_ready
    sub w10, w26, #1
    add x12, x24, x10, lsl #3
    ldp w1, w2, [x12]
    cmp w1, w14
    b.lo .Lpi_line_ready
    mov w26, w10
    add x12, x23, x2, lsl #5
    str w13, [x12, #16]
    str w8, [x12, #24]
    b .Lpi_close_scopes
.Lpi_line_ready:
    mov w28, #0
    /* Only 'd'(100), 'c'(99), 'a'(97) can start def/class/async at stmt_start!
     * Any other byte jumps straight into 16B NEON .Lpi_body_fast (which handles all 13 special bytes). */
    cbnz w16, .Lpi_line_check_word
    cmp w9, #100
    b.eq .Lpi_word
    cmp w9, #99
    b.eq .Lpi_word
    cmp w9, #97
    b.eq .Lpi_word
    mov w17, #0
    b .Lpi_body_fast
.Lpi_line_check_word:
    orr w10, w9, #32
    sub w10, w10, #97
    cmp w10, #25
    b.ls .Lpi_word
    cmp w9, #95
    b.eq .Lpi_word
    cmp w9, #128
    b.hs .Lpi_word
    cmp w9, #39
    b.eq .Lpi_string
    cmp w9, #34
    b.eq .Lpi_string
    cmp w9, #92
    b.eq .Lpi_backslash
    cmp w9, #40
    b.eq .Lpi_open
    cmp w9, #91
    b.eq .Lpi_open
    cmp w9, #123
    b.eq .Lpi_open
    cmp w9, #41
    b.eq .Lpi_close
    cmp w9, #93
    b.eq .Lpi_close
    cmp w9, #125
    b.eq .Lpi_close
    mov w16, #0
    b .Lpi_punctuation

.Lpi_space:
    /* Fast 4-space loop (Python 4-space indents with zero GP<->NEON domain crossing!). */
    mov x11, x22
    add x22, x22, #1
    mov w10, #0x2020
    movk w10, #0x2020, lsl #16
.Lpi_space_4:
    sub x12, x21, x22
    cmp x12, #4
    b.lo .Lpi_space_scalar
    ldr w9, [x20, x22]
    cmp w9, w10
    b.ne .Lpi_space_scalar
    add x22, x22, #4
    b .Lpi_space_4
.Lpi_space_scalar:
    cmp x22, x21
    b.hs .Lpi_space_done
    ldrb w9, [x20, x22]
    cmp w9, #32
    b.ne .Lpi_space_done
    add x22, x22, #1
    b .Lpi_space_scalar
.Lpi_space_done:
    cbz w28, .Lpi_loop
    sub w11, w22, w11
    adds w14, w14, w11
    b.cs .Lpi_argument
    b .Lpi_loop
.Lpi_tab:
    adds w14, w14, #8
    b.cs .Lpi_argument
    and w14, w14, #0xfffffff8
    b .Lpi_skip
.Lpi_formfeed:
    mov w14, #0
.Lpi_skip:
    add x22, x22, #1
    b .Lpi_loop

.Lpi_comment:
    add x22, x22, #1
    sub x12, x21, x22
    cmp x12, #16
    b.lo .Lpi_comment_loop
    movi v0.16b, #10
    movi v1.16b, #13
.Lpi_comment_simd:
    ldr q2, [x20, x22]
    cmeq v3.16b, v2.16b, v0.16b
    cmeq v2.16b, v2.16b, v1.16b
    orr v2.16b, v2.16b, v3.16b
    shrn v2.8b, v2.8h, #4
    fmov x10, d2
    cbnz x10, .Lpi_comment_hit
    add x22, x22, #16
    sub x12, x21, x22
    cmp x12, #16
    b.hs .Lpi_comment_simd
    b .Lpi_comment_loop
.Lpi_comment_hit:
    rbit x10, x10
    clz x10, x10
    add x22, x22, x10, lsr #2
    ldrb w9, [x20, x22]
    cmp w9, #10
    b.eq .Lpi_newline
    b .Lpi_carriage
.Lpi_comment_loop:
    cmp x22, x21
    b.hs .Lpi_eof
    ldrb w9, [x20, x22]
    cmp w9, #10
    b.eq .Lpi_newline
    cmp w9, #13
    b.eq .Lpi_carriage
    add x22, x22, #1
    b .Lpi_comment_loop

.Lpi_carriage:
    add x22, x22, #1
    cmp x22, x21
    b.hs .Lpi_line_increment
    ldrb w9, [x20, x22]
    cmp w9, #10
    b.ne .Lpi_line_increment
.Lpi_newline:
    add x22, x22, #1
.Lpi_line_increment:
    add w27, w27, #1
    cbnz w15, .Lpi_loop
    mov w14, #0
    mov w16, #0
    mov w28, #1
    mov w17, #1
    b .Lpi_loop

.Lpi_backslash:
    add x10, x22, #1
    cmp x10, x21
    b.hs .Lpi_argument
    ldrb w9, [x20, x10]
    cmp w9, #10
    b.eq .Lpi_continuation
    cmp w9, #13
    b.ne .Lpi_argument
    add x10, x10, #1
    cmp x10, x21
    b.hs .Lpi_continuation_no_lf
    ldrb w9, [x20, x10]
    cmp w9, #10
    b.eq .Lpi_continuation
    b .Lpi_continuation_no_lf
.Lpi_continuation:
    add x10, x10, #1
.Lpi_continuation_no_lf:
    mov x22, x10
    add w27, w27, #1
    b .Lpi_loop

.Lpi_open:
    mov w16, #0
    add w15, w15, #1
    b .Lpi_punctuation
.Lpi_close:
    cbz w15, .Lpi_argument
    mov w16, #0
    sub w15, w15, #1
    b .Lpi_punctuation

.Lpi_word:
    mov x10, x22
.Lpi_word_loop:
    add x22, x22, #1
    cmp x22, x21
    b.hs .Lpi_word_done
    ldrb w9, [x20, x22]
    orr w11, w9, #32
    sub w11, w11, #97
    cmp w11, #25
    b.ls .Lpi_word_loop
    cmp w9, #95
    b.eq .Lpi_word_loop
    sub w11, w9, #48
    cmp w11, #9
    b.ls .Lpi_word_loop
    cmp w9, #128
    b.hs .Lpi_word_loop
.Lpi_word_done:
    cbnz w16, .Lpi_word_pending
    cbz w17, .Lpi_mark
    sub w11, w22, w10
    mov w17, #0
    cmp w11, #3
    b.eq .Lpi_def_keyword
    cmp w11, #5
    b.ne .Lpi_mark
    ldr w12, [x20, x10]
    mov w0, #0x6c63
    movk w0, #0x7361, lsl #16
    cmp w12, w0
    b.ne .Lpi_async_keyword
    add x12, x10, #4
    ldrb w12, [x20, x12]
    cmp w12, #115
    b.ne .Lpi_mark
    mov w16, #1
    b .Lpi_pending
.Lpi_async_keyword:
    mov w0, #0x7361
    movk w0, #0x6e79, lsl #16
    cmp w12, w0
    b.ne .Lpi_mark
    add x12, x10, #4
    ldrb w12, [x20, x12]
    cmp w12, #99
    b.ne .Lpi_mark
    mov w16, #4
    b .Lpi_pending
.Lpi_def_keyword:
    ldrb w12, [x20, x10]
    cmp w12, #100
    b.ne .Lpi_mark
    add x12, x10, #1
    ldrb w12, [x20, x12]
    cmp w12, #101
    b.ne .Lpi_mark
    add x12, x10, #2
    ldrb w12, [x20, x12]
    cmp w12, #102
    b.ne .Lpi_mark
    mov w16, #2
.Lpi_pending:
    str w10, [sp, #136]
    str w27, [sp, #132]
    str w14, [sp, #124]
    b .Lpi_mark
.Lpi_word_pending:
    cmp w16, #4
    b.ne .Lpi_declaration
    mov w16, #0
    sub w11, w22, w10
    cmp w11, #3
    b.ne .Lpi_mark
    ldrb w12, [x20, x10]
    cmp w12, #100
    b.ne .Lpi_mark
    add x12, x10, #1
    ldrb w12, [x20, x12]
    cmp w12, #101
    b.ne .Lpi_mark
    add x12, x10, #2
    ldrb w12, [x20, x12]
    cmp w12, #102
    b.ne .Lpi_mark
    mov w16, #3
    b .Lpi_mark

.Lpi_declaration:
    ldr w9, [x19, #24]
    cmp w25, w9
    b.hs .Lpi_nodes_full
    ldr w9, [x19, #40]
    cmp w26, w9
    b.hs .Lpi_scopes_full
    mov w0, #-1
    cbz w26, .Lpi_parent_ready
    sub w9, w26, #1
    add x9, x24, x9, lsl #3
    ldr w0, [x9, #4]
.Lpi_parent_ready:
    add x9, x23, x25, lsl #5
    stp w16, w10, [x9]
    ldr w1, [sp, #136]
    stp w22, w1, [x9, #8]
    ldr w1, [sp, #132]
    stp w22, w1, [x9, #16]
    stp w27, w0, [x9, #24]
    ldr w1, [sp, #124]
    add x9, x24, x26, lsl #3
    stp w1, w25, [x9]
    add w26, w26, #1
    add w25, w25, #1
    mov w16, #0
    b .Lpi_mark

.Lpi_string:
    mov w16, #0
    mov w17, #0
    mov w10, w9
    mov w11, #1
    add x12, x22, #2
    cmp x12, x21
    b.hs .Lpi_string_begin
    add x12, x22, #1
    ldrb w12, [x20, x12]
    cmp w12, w10
    b.ne .Lpi_string_begin
    add x12, x22, #2
    ldrb w12, [x20, x12]
    cmp w12, w10
    b.ne .Lpi_string_begin
    mov w11, #3
.Lpi_string_begin:
    add x22, x22, x11
    movi v0.16b, #0
    movi v1.16b, #92
    dup v2.16b, w10
    movi v3.16b, #10
    movi v4.16b, #13
.Lpi_string_loop:
    sub x12, x21, x22
    cmp x12, #16
    b.lo .Lpi_string_scalar
.Lpi_string_simd:
    ldr q5, [x20, x22]
    cmeq v6.16b, v5.16b, v0.16b
    cmeq v7.16b, v5.16b, v1.16b
    orr v6.16b, v6.16b, v7.16b
    cmeq v7.16b, v5.16b, v2.16b
    orr v6.16b, v6.16b, v7.16b
    cmeq v7.16b, v5.16b, v3.16b
    orr v6.16b, v6.16b, v7.16b
    cmeq v7.16b, v5.16b, v4.16b
    orr v6.16b, v6.16b, v7.16b
    shrn v6.8b, v6.8h, #4
    fmov x9, d6
    cbnz x9, .Lpi_string_simd_hit
    add x22, x22, #16
    sub x12, x21, x22
    cmp x12, #16
    b.hs .Lpi_string_simd
    b .Lpi_string_scalar
.Lpi_string_simd_hit:
    rbit x9, x9
    clz x9, x9
    add x22, x22, x9, lsr #2
.Lpi_string_scalar:
    cmp x22, x21
    b.hs .Lpi_argument
    ldrb w9, [x20, x22]
    cbz w9, .Lpi_argument
    cmp w9, #92
    b.eq .Lpi_string_escape
    cmp w9, w10
    b.eq .Lpi_string_quote
    cmp w9, #10
    b.eq .Lpi_string_newline
    cmp w9, #13
    b.eq .Lpi_string_carriage
    add x22, x22, #1
    b .Lpi_string_scalar
.Lpi_string_quote:
    cmp w11, #1
    b.eq .Lpi_string_end
    add x12, x22, #2
    cmp x12, x21
    b.hs .Lpi_string_step
    add x12, x22, #1
    ldrb w12, [x20, x12]
    cmp w12, w10
    b.ne .Lpi_string_step
    add x12, x22, #2
    ldrb w12, [x20, x12]
    cmp w12, w10
    b.eq .Lpi_string_end
.Lpi_string_step:
    add x22, x22, #1
    b .Lpi_string_loop
.Lpi_string_end:
    add x22, x22, x11
    b .Lpi_mark
.Lpi_string_escape:
    add x22, x22, #1
    cmp x22, x21
    b.hs .Lpi_argument
    ldrb w9, [x20, x22]
    cbz w9, .Lpi_argument
    cmp w9, #10
    b.eq .Lpi_string_escaped_newline
    cmp w9, #13
    b.eq .Lpi_string_escaped_carriage
    add x22, x22, #1
    b .Lpi_string_loop
.Lpi_string_carriage:
    cmp w11, #3
    b.ne .Lpi_argument
.Lpi_string_escaped_carriage:
    add x22, x22, #1
    cmp x22, x21
    b.hs .Lpi_string_line_increment
    ldrb w9, [x20, x22]
    cmp w9, #10
    b.ne .Lpi_string_line_increment
    b .Lpi_string_escaped_newline
.Lpi_string_newline:
    cmp w11, #3
    b.ne .Lpi_argument
.Lpi_string_escaped_newline:
    add x22, x22, #1
.Lpi_string_line_increment:
    add w27, w27, #1
    b .Lpi_string_loop

.Lpi_eof:
    cbnz w15, .Lpi_argument
    cbz w26, .Lpi_success
.Lpi_finish_scopes:
    sub w26, w26, #1
    add x9, x24, x26, lsl #3
    ldr w9, [x9, #4]
    add x9, x23, x9, lsl #5
    str w13, [x9, #16]
    str w8, [x9, #24]
    cbnz w26, .Lpi_finish_scopes
.Lpi_success:
    mov w0, #0
    b .Lpi_finish
.Lpi_nodes_full:
    mov w0, #3
    b .Lpi_finish
.Lpi_scopes_full:
    mov w0, #4
    b .Lpi_finish
.Lpi_argument:
    mov w0, #2
    str w22, [x19, #48]
.Lpi_finish:
    str w25, [x19, #28]
    str w0, [x19, #44]
    ldp x19, x20, [sp, #16]
    ldp x21, x22, [sp, #32]
    ldp x23, x24, [sp, #48]
    ldp x25, x26, [sp, #64]
    ldp x27, x28, [sp, #80]
    ldp x29, x30, [sp], #192
    ret
.Lpi_null:
    mov w0, #2
    ret

#ifndef __APPLE__
.section .note.GNU-stack,"",@progbits
#endif
