/* Structural Python declaration indexing. No expression AST or syntax validator. */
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
    mov w28, #0
    lsr x9, x21, #32
    cbnz x9, .Lpi_argument
    cbz x21, .Lpi_success
    cbz x20, .Lpi_argument
    cbz x23, .Lpi_argument
    cbz x24, .Lpi_argument
    stp wzr, wzr, [sp, #96]
    stp wzr, wzr, [sp, #104]
    stp wzr, wzr, [sp, #112]
    stp wzr, wzr, [sp, #120]
    stp wzr, wzr, [sp, #128]
    stp wzr, wzr, [sp, #136]
    mov w9, #1
    str w9, [sp, #100]
    str w9, [sp, #144]
/* 96 indent,100 line start,104 bracket depth,108 last end,112 last line,
 * 120 pending declaration kind,124 indent,132 start line,136 start byte. */
.Lpi_loop:
    cmp x22, x21
    b.hs .Lpi_eof
    ldrb w9, [x20, x22]
    cbz w9, .Lpi_argument
    cmp w9, #10
    b.eq .Lpi_newline
    cmp w9, #13
    b.eq .Lpi_carriage
    cmp w9, #35
    b.eq .Lpi_comment
    cmp w9, #32
    b.eq .Lpi_space
    cmp w9, #9
    b.eq .Lpi_tab
    cmp w9, #12
    b.eq .Lpi_formfeed
    ldr w10, [sp, #100]
    cbz w10, .Lpi_token
    ldr w11, [sp, #96]
.Lpi_close_scopes:
    cbz w26, .Lpi_line_ready
    sub w10, w26, #1
    add x12, x24, x10, lsl #3
    ldp w13, w14, [x12]
    cmp w13, w11
    b.lo .Lpi_line_ready
    mov w26, w10
    add x12, x23, x14, lsl #5
    ldr w13, [sp, #108]
    str w13, [x12, #16]
    ldr w13, [sp, #112]
    str w13, [x12, #24]
    b .Lpi_close_scopes
.Lpi_line_ready:
    str wzr, [sp, #100]
.Lpi_token:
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
    cmp w9, #128
    b.hs .Lpi_word
    cmp w9, #95
    b.eq .Lpi_word
    orr w10, w9, #32
    sub w10, w10, #97
    cmp w10, #25
    b.ls .Lpi_word
    str wzr, [sp, #120]
.Lpi_punctuation:
    str wzr, [sp, #144]
    add x22, x22, #1
.Lpi_mark:
    str w22, [sp, #108]
    str w27, [sp, #112]
    b .Lpi_loop
.Lpi_space:
    ldr w10, [sp, #100]
    cbz w10, .Lpi_skip
    ldr w10, [sp, #96]
    add w10, w10, #1
    str w10, [sp, #96]
    b .Lpi_skip
.Lpi_tab:
    ldr w10, [sp, #100]
    cbz w10, .Lpi_skip
    ldr w10, [sp, #96]
    add w10, w10, #8
    and w10, w10, #0xfffffff8
    str w10, [sp, #96]
    b .Lpi_skip
.Lpi_formfeed:
    ldr w10, [sp, #100]
    cbz w10, .Lpi_skip
    str wzr, [sp, #96]
.Lpi_skip:
    add x22, x22, #1
    b .Lpi_loop
.Lpi_comment:
    add x22, x22, #1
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
    mov w28, w22
    ldr w9, [sp, #104]
    cbnz w9, .Lpi_loop
    str wzr, [sp, #96]
    str wzr, [sp, #120]
    mov w9, #1
    str w9, [sp, #100]
    str w9, [sp, #144]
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
    mov w28, w22
    add w27, w27, #1
    b .Lpi_loop
.Lpi_open:
    ldr w10, [sp, #104]
    add w10, w10, #1
    str w10, [sp, #104]
    b .Lpi_punctuation
.Lpi_close:
    ldr w10, [sp, #104]
    cbz w10, .Lpi_argument
    sub w10, w10, #1
    str w10, [sp, #104]
    b .Lpi_punctuation

.Lpi_word:
    mov x10, x22
.Lpi_word_loop:
    add x22, x22, #1
    cmp x22, x21
    b.hs .Lpi_word_done
    ldrb w9, [x20, x22]
    cmp w9, #128
    b.hs .Lpi_word_loop
    cmp w9, #95
    b.eq .Lpi_word_loop
    sub w11, w9, #48
    cmp w11, #9
    b.ls .Lpi_word_loop
    orr w11, w9, #32
    sub w11, w11, #97
    cmp w11, #25
    b.ls .Lpi_word_loop
.Lpi_word_done:
    sub w11, w22, w10
    ldr w12, [sp, #120]
    cmp w12, #4
    b.eq .Lpi_after_async
    cbnz w12, .Lpi_declaration
    ldr w12, [sp, #144]
    cbz w12, .Lpi_mark
    str wzr, [sp, #144]
    cmp w11, #3
    b.eq .Lpi_def_keyword
    cmp w11, #5
    b.ne .Lpi_mark
    ldr w12, [x20, x10]
    mov w13, #0x6c63
    movk w13, #0x7361, lsl #16
    cmp w12, w13
    b.ne .Lpi_async_keyword
    add x12, x10, #4
    ldrb w12, [x20, x12]
    cmp w12, #115
    b.ne .Lpi_mark
    mov w12, #1
    b .Lpi_pending
.Lpi_async_keyword:
    mov w13, #0x7361
    movk w13, #0x6e79, lsl #16
    cmp w12, w13
    b.ne .Lpi_mark
    add x12, x10, #4
    ldrb w12, [x20, x12]
    cmp w12, #99
    b.ne .Lpi_mark
    mov w12, #4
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
    mov w12, #2
.Lpi_pending:
    str w12, [sp, #120]
    str w10, [sp, #136]
    str w27, [sp, #132]
    ldr w12, [sp, #96]
    str w12, [sp, #124]
    b .Lpi_mark
.Lpi_after_async:
    str wzr, [sp, #120]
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
    mov w12, #3
    str w12, [sp, #120]
    b .Lpi_mark
.Lpi_declaration:
    ldr w9, [x19, #24]
    cmp w25, w9
    b.hs .Lpi_nodes_full
    ldr w9, [x19, #40]
    cmp w26, w9
    b.hs .Lpi_scopes_full
    mov w13, #-1
    cbz w26, .Lpi_parent_ready
    sub w9, w26, #1
    add x9, x24, x9, lsl #3
    ldr w13, [x9, #4]
.Lpi_parent_ready:
    add x9, x23, x25, lsl #5
    stp w12, w10, [x9]
    ldr w14, [sp, #136]
    stp w22, w14, [x9, #8]
    ldr w14, [sp, #132]
    stp w22, w14, [x9, #16]
    stp w27, w13, [x9, #24]
    ldr w14, [sp, #124]
    add x9, x24, x26, lsl #3
    stp w14, w25, [x9]
    add w26, w26, #1
    add w25, w25, #1
    str wzr, [sp, #120]
    b .Lpi_mark

.Lpi_string:
    str wzr, [sp, #120]
    str wzr, [sp, #144]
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
.Lpi_string_loop:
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
    b .Lpi_string_loop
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
    mov w28, w22
    b .Lpi_string_loop
.Lpi_eof:
    ldr w9, [sp, #104]
    cbnz w9, .Lpi_argument
    cbz w26, .Lpi_success
.Lpi_finish_scopes:
    sub w26, w26, #1
    add x9, x24, x26, lsl #3
    ldr w9, [x9, #4]
    add x9, x23, x9, lsl #5
    ldr w10, [sp, #108]
    str w10, [x9, #16]
    ldr w10, [sp, #112]
    str w10, [x9, #24]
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
