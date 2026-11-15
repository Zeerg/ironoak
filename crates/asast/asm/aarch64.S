/* The runtime has no allocator, callbacks, or non-assembly parser fallback. */
#ifdef __APPLE__
#define ENTRY(name) _##name
#else
#define ENTRY(name) name
#endif

.text
.p2align 2
.globl ENTRY(asast_parse)
ENTRY(asast_parse):
    mov x1, #0
    mov w16, #0
    b .Lparse_entry
.globl ENTRY(asast_parse_modes)
ENTRY(asast_parse_modes):
    mov x1, #0
    mov w16, #1
    b .Lparse_entry
.globl ENTRY(asast_parse_context)
ENTRY(asast_parse_context):
    mov w16, #2
    b .Lparse_entry
.globl ENTRY(asast_parse_ambiguous)
ENTRY(asast_parse_ambiguous):
    cbz x0, .Lnull_argument
    cbz x2, .Lnull_argument
    sub sp, sp, #64
    stp x29, x30, [sp]
    stp x19, x20, [sp, #16]
    mov x29, sp
    str x0, [sp, #32]
    str x1, [sp, #40]
    str x2, [sp, #48]
    ldr w9, [x2, #8]
    cbz w9, .Lambiguity_state_valid
    ldr x10, [x2]
    cbz x10, .Lambiguity_bad_argument
.Lambiguity_state_valid:
    ldr w9, [x2, #20]
    cbz w9, .Lambiguity_outer_capacity
    str wzr, [x2, #12]
    str wzr, [x2, #16]
    str wzr, [x2, #24]
    str wzr, [x2, #28]
.Lambiguity_attempt:
    ldr x19, [sp, #32]
    ldr x20, [sp, #48]
    ldr w9, [x20, #24]
    ldr w10, [x20, #20]
    cmp w9, w10
    b.hs .Lambiguity_outer_capacity
    add w9, w9, #1
    str w9, [x20, #24]
    str wzr, [x19, #68]
    str wzr, [x19, #88]
    ldr x0, [sp, #32]
    ldr x1, [sp, #40]
    ldr x2, [sp, #48]
    mov w16, #3
    ldr x9, [x0]
    cbz x9, .Lambiguity_parse_attempt
    ldr w9, [x9]
    cmp w9, #5
    cinc w16, w16, eq
.Lambiguity_parse_attempt:
    bl .Lparse_entry
    cmp w0, #11
    b.ne .Lambiguity_return
    ldr x20, [sp, #48]
    ldr w9, [x20, #16]
    str w9, [x20, #12]
    cbz w9, .Lambiguity_fallback
    sub w9, w9, #1
.Lambiguity_backtrack:
    ldr x10, [x20]
    add x10, x10, x9, lsl #3
    ldp w11, w12, [x10]
    ldr x13, [x19]
    ldr w14, [x13, #144]
    cmp w11, w14
    b.hs .Lbad_table_outer
    ldr x14, [x13, #160]
    add x14, x14, x11, lsl #4
    ldr w14, [x14, #12]
    add w15, w12, #1
    cmp w15, w14
    b.lo .Lambiguity_try_next
    cbz w9, .Lambiguity_fallback
    sub w9, w9, #1
    b .Lambiguity_backtrack
.Lambiguity_try_next:
    str w15, [x10, #4]
    add w9, w9, #1
    str w9, [x20, #12]
    str wzr, [x20, #16]
    b .Lambiguity_attempt
.Lambiguity_fallback:
    str wzr, [x20, #12]
    str wzr, [x20, #16]
    mov w9, #1
    str w9, [x20, #28]
    b .Lambiguity_attempt
.Lambiguity_return:
    ldp x19, x20, [sp, #16]
    ldp x29, x30, [sp]
    add sp, sp, #64
    ret
.Lambiguity_bad_argument:
    mov w0, #2
    ldr x9, [sp, #32]
    cbz x9, .Lambiguity_return
    str w0, [x9, #80]
    b .Lambiguity_return
.Lambiguity_outer_capacity:
    mov w0, #10
    ldr x9, [sp, #32]
    cbz x9, .Lambiguity_return
    str w0, [x9, #80]
    b .Lambiguity_return
.Lbad_table_outer:
    mov w0, #6
    ldr x9, [sp, #32]
    cbz x9, .Lambiguity_return
    str w0, [x9, #80]
    b .Lambiguity_return
.Lparse_entry:
    cbz x0, .Lnull_argument
    sub sp, sp, #2336
    str x1, [sp, #2304]
    str xzr, [sp, #2328]
    cmp w16, #3
    b.lo .Lnot_ambiguous_entry
    str x2, [sp, #2328]
.Lnot_ambiguous_entry:
    str w16, [sp, #416]
    stp x29, x30, [sp]
    mov x29, sp
    stp x19, x20, [sp, #16]
    stp x21, x22, [sp, #32]
    stp x23, x24, [sp, #48]
    stp x25, x26, [sp, #64]
    stp x27, x28, [sp, #80]
    mov x19, x0
    mov w17, #0
    mov w27, #0
    str wzr, [x19, #36]
    str wzr, [x19, #52]
    str wzr, [x19, #76]
    str wzr, [x19, #80]
    str wzr, [x19, #84]
    str wzr, [x19, #88]
    mov w9, #-1
    str w9, [x19, #72]
    str w9, [x19, #92]
    ldr x20, [x19]
    cbz x20, .Lbad_argument
    ldr w9, [x20]
    ldr w10, [sp, #416]
    add w10, w10, #1
    cmp w9, w10
    b.ne .Lbad_abi
    ldr w9, [x20, #4]
    ldr w10, [x20, #8]
    ldr w11, [x20, #12]
    cmp w10, #2
    b.lo .Lbad_table
    adds w12, w10, w11
    b.cs .Lbad_table
    cmp w9, w12
    b.ne .Lbad_table
    cbz w11, .Lbad_table
    ldr w12, [x20, #28]
    cmp w12, w10
    b.lo .Lbad_table
    cmp w12, w9
    b.hs .Lbad_table
    ldr w9, [x20, #16]
    cbz w9, .Lbad_table
    ldr w9, [x20, #24]
    cbz w9, .Lbad_table
    mov x9, #32
.Lcheck_tables:
    ldr x10, [x20, x9]
    cbz x10, .Lbad_table
    add x9, x9, #8
    cmp x9, #80
    b.lo .Lcheck_tables
    ldr w9, [sp, #416]
    cbz w9, .Lmodes_initialized
    ldr w9, [x20, #88]
    cbnz w9, .Lmode_count_present
    ldr w10, [sp, #416]
    sub w10, w10, #2
    cmp w10, #2
    b.hi .Lbad_table
.Lmode_count_empty_valid:
    ldr w10, [x20, #92]
    cbnz w10, .Lbad_table
    str wzr, [sp, #416]
    b .Lmodes_initialized
.Lmode_count_present:
    cmp w9, #256
    b.hi .Lbad_table
    str w9, [sp, #416]
    ldr w9, [x20, #92]
    cbnz w9, .Lbad_table
    ldr x9, [x20, #96]
    cbz x9, .Lbad_table
    ldr x9, [x20, #104]
    cbz x9, .Lbad_table
    str wzr, [sp, #420]
    str xzr, [sp, #512]
    str xzr, [sp, #520]
    str xzr, [sp, #528]
.Lmodes_initialized:
    ldr x21, [x19, #8]
    ldr x28, [x19, #16]
    lsr x9, x28, #32
    cbnz x9, .Lbad_argument
    cbz x28, .Lsource_valid
    cbz x21, .Lbad_argument
.Lsource_valid:
    ldr x22, [x19, #24]
    ldr x23, [x19, #40]
    ldr x24, [x19, #56]
    cbz x22, .Lbad_argument
    cbz x23, .Lbad_argument
    cbz x24, .Lbad_argument
    ldr w9, [x19, #32]
    cbz w9, .Lnodes_full
    ldr w9, [x19, #48]
    cbz w9, .Lstack_full
    ldr w9, [x19, #64]
    ldr w10, [x19, #68]
    cmp w10, w9
    b.hi .Lbad_argument
    ldr w9, [x20]
    cmp w9, #3
    b.lo .Lnames_initialized
.Lcontext_metadata:
    ldr x9, [sp, #2304]
    cbz x9, .Lbad_argument
    ldr w10, [x20, #116]
    cbnz w10, .Lbad_table
    ldr w10, [x20, #112]
    cbz w10, .Lname_classifiers_valid
    ldr x10, [x20, #120]
    cbz x10, .Lbad_table
.Lname_classifiers_valid:
    ldr x10, [x20, #128]
    cbz x10, .Lbad_table
    ldr x10, [x20, #136]
    cbz x10, .Lbad_table
    ldr w10, [x20]
    cmp w10, #4
    b.eq .Lambiguity_metadata
    cmp w10, #5
    b.ne .Lcontext_names_supported
    ldr x10, [x20, #176]
    cbz x10, .Lbad_table
    ldr w10, [x20, #144]
    cbnz w10, .Lambiguity_metadata
    ldr w10, [x20, #148]
    cbnz w10, .Lbad_table
    ldr x10, [x20, #152]
    cbz x10, .Lbad_table
    b .Lcontext_names_supported
.Lambiguity_metadata:
    ldr w10, [x20, #144]
    cbz w10, .Lbad_table
    ldr w10, [x20, #148]
    cbz w10, .Lbad_table
    ldr x10, [x20, #152]
    cbz x10, .Lbad_table
    ldr x10, [x20, #160]
    cbz x10, .Lbad_table
    ldr x10, [x20, #168]
    cbz x10, .Lbad_table
.Lcontext_names_supported:
    str wzr, [x9, #12]
    str wzr, [x9, #28]
    ldr w10, [x9, #8]
    cbz w10, .Lname_bindings_valid
    ldr x10, [x9]
    cbz x10, .Lbad_argument
.Lname_bindings_valid:
    ldr w10, [x9, #24]
    cbnz w10, .Lname_scopes_present
    mov w0, #9
    b .Lstore_status
.Lname_scopes_present:
    ldr x10, [x9, #16]
    cbz x10, .Lbad_argument
    str wzr, [x10]
    mov w10, #1
    str w10, [x9, #28]
.Lnames_initialized:
    ldr x21, [x20, #48]
    ldr x24, [x20, #72]
    /* Keep action and flag tables in registers throughout parsing. */
    stp wzr, wzr, [sp, #112]
    str wzr, [sp, #120]
    ldr x9, [x20, #72]
    ldr w10, [x20, #8]
    mov w11, #2
.Llayout_symbols:
    cmp w11, w10
    b.hs .Llayout_symbols_done
    ldr w12, [x9, x11, lsl #2]
    tbz w12, #2, .Llayout_check_indent
    str w11, [sp, #112]
.Llayout_check_indent:
    tbz w12, #3, .Llayout_check_dedent
    str w11, [sp, #116]
.Llayout_check_dedent:
    tbz w12, #4, .Llayout_symbol_next
    str w11, [sp, #120]
.Llayout_symbol_next:
    add w11, w11, #1
    b .Llayout_symbols
.Llayout_symbols_done:
    ldr w9, [x20]
    cmp w9, #5
    b.ne .Llayout_prefix_checked
    ldp w9, w10, [sp, #112]
    ldr w11, [sp, #120]
    orr w9, w9, w10
    orr w9, w9, w11
    cbnz w9, .Lbad_table
.Llayout_prefix_checked:
    ldr w9, [sp, #112]
    cbz w9, .Llayout_initialized
    ldr w10, [sp, #116]
    ldr w11, [sp, #120]
    cbz w10, .Lbad_table
    cbz w11, .Lbad_table
    str wzr, [x19, #68]
    stp wzr, wzr, [sp, #124]
    stp wzr, wzr, [sp, #132]
    mov w9, #1
    str w9, [sp, #140]
    str wzr, [sp, #160]
.Llayout_initialized:
    mov w9, #-1
    stp wzr, w9, [x23]
    mov w27, #1
    mov x25, #0
    mov x26, #0
.Lconsume:
    ldr w9, [sp, #112]
    cbnz w9, .Lconsume_layout
    bl .Lnext_token
    b .Lconsumed_token
.Lconsume_layout:
    bl .Llayout_next
.Lconsumed_token:
    cmn w0, #1
    b.eq .Lreturn_status
    stp w0, w1, [sp, #96]
    str w2, [sp, #104]
    ldr x30, [x20, #8]
.Laction:
    sub w9, w27, #1
    add x9, x23, x9, lsl #3
    ldr w9, [x9]
    ldr w10, [x20, #16]
    cmp w9, w10
    b.hs .Lbad_table
.Laction_valid_state:
    ldr w11, [sp, #96]
    ldr x12, [sp, #2304]
    cbz x12, .Lname_classified
    mov w0, w11
    bl .Lclassify_name
    cmn w0, #1
    b.eq .Lreturn_status
    mov w11, w0
    ldr x30, [x20, #8]
.Lname_classified:
    str w11, [sp, #2312]
    cmp w11, w30
    b.hs .Lbad_table
    umaddl x9, w9, w30, x11
    ldr w10, [x21, x9, lsl #2]
    /* Preserve every raw action, including reductions. Commit a prefix only once. */
    cbnz w10, .Lprefix_checked
    ldr w12, [x20]
    cmp w12, #5
    b.ne .Lprefix_checked
    ldr w12, [sp, #96]
    cmp w11, w12
    b.ne .Lprefix_checked
    ldr x12, [x20, #176]
    add x12, x12, x11, lsl #3
    ldp w0, w1, [x12]
    cmn w0, #1
    b.ne .Lprefix_enabled
    cbnz w1, .Lbad_table
    b .Lprefix_checked
.Lprefix_enabled:
    cmp w11, #2
    b.lo .Lbad_table
    cmp w0, #2
    b.lo .Lbad_table
    cmp w0, w30
    b.hs .Lbad_table
    cmp w0, w11
    b.eq .Lbad_table
    cbz w1, .Lbad_table
    ldr w6, [x24, x11, lsl #2]
    bic w6, w6, #1
    cbnz w6, .Lbad_table
    ldr w6, [x24, x0, lsl #2]
    bic w6, w6, #1
    cbnz w6, .Lbad_table
    ldr x12, [x20, #176]
    add x12, x12, x0, lsl #3
    ldp w6, w7, [x12]
    cmn w6, #1
    b.ne .Lbad_table
    cbnz w7, .Lbad_table
    sub x2, x9, x11
    add x2, x2, x0
    ldr w3, [x21, x2, lsl #2]
    cbz w3, .Lprefix_checked
    ldp w4, w5, [sp, #100]
    sub w6, w5, w4
    cmp w1, w6
    b.hs .Lbad_table
    add w4, w4, w1
    ldr x6, [x19, #8]
    ldrb w8, [x6, x4]
    and w8, w8, #0xc0
    cmp w8, #0x80
    b.eq .Lbad_table
    /* Fresh, non-layout attempts cannot have a cached suffix. */
    cbz w26, .Lbad_table
    ldr w6, [x19, #68]
    cmp w26, w6
    b.ne .Lbad_table
    cmp w25, w5
    b.ne .Lbad_table
    sub w6, w26, #1
    ldr x7, [x19, #56]
    add x7, x7, x6, lsl #4
    ldr w6, [x7]
    cmp w6, w11
    b.ne .Lbad_table
    ldr w6, [x7, #4]
    ldr w8, [sp, #100]
    cmp w6, w8
    b.ne .Lbad_table
    ldr w6, [x7, #8]
    cmp w6, w5
    b.ne .Lbad_table
    ldr w13, [x20, #88]
    mov w14, #0
    ldr x12, [x20, #104]
.Lprefix_modes:
    cmp w14, w13
    b.hs .Lprefix_commit
    umaddl x15, w14, w30, x11
    ldr x15, [x12, x15, lsl #3]
    cbnz x15, .Lbad_table
    umaddl x15, w14, w30, x0
    ldr x15, [x12, x15, lsl #3]
    cbnz x15, .Lbad_table
    add w14, w14, #1
    b .Lprefix_modes
.Lprefix_commit:
    str w0, [sp, #96]
    str w0, [sp, #2312]
    str w4, [sp, #104]
    str w0, [x7]
    str w4, [x7, #8]
    mov w25, w4
    mov x9, x2
    mov w10, w3
.Lprefix_checked:
    ldr x12, [sp, #2304]
    cbz x12, .Laction_named
    ldr x12, [x20, #136]
    ldr w12, [x12, x9, lsl #2]
    str w12, [sp, #2320]
.Laction_named:
    ldr w14, [x20]
    cmp w14, #4
    b.lo .Laction_ready
    ldr x12, [sp, #2328]
    cbz x12, .Laction_ready
    ldr w14, [x12, #28]
    cbnz w14, .Laction_ready
    ldr x13, [x20, #152]
    ldr w8, [x13, x9, lsl #2]
    cbz w8, .Laction_ready
    sub w8, w8, #1
    ldr x13, [x20, #160]
    add x13, x13, x8, lsl #4
    ldr w14, [x13, #8]
    ldr w15, [x13, #12]
    ldr w0, [x12, #16]
    ldr w1, [x12, #12]
    ldr x2, [x12]
    cmp w0, w1
    b.lo .Lambiguity_decision_exists
    ldr w3, [x12, #8]
    cmp w0, w3
    b.hs .Lambiguity_capacity
    add x2, x2, x0, lsl #3
    stp w8, wzr, [x2]
    add w1, w0, #1
    str w1, [x12, #12]
    mov w4, #0
    b .Lambiguity_decision_ready
.Lambiguity_decision_exists:
    add x2, x2, x0, lsl #3
    ldp w3, w4, [x2]
    cmp w3, w8
    b.ne .Lambiguity_decision_reset
    cmp w4, w15
    b.hs .Lbad_table
    b .Lambiguity_decision_ready
.Lambiguity_decision_reset:
    stp w8, wzr, [x2]
    add w1, w0, #1
    str w1, [x12, #12]
    mov w4, #0
.Lambiguity_decision_ready:
    add w0, w0, #1
    str w0, [x12, #16]
    add w14, w14, w4
    ldr x13, [x20, #168]
    ldr w10, [x13, x14, lsl #2]
.Laction_ready:
    mov w11, #0x7fffffff
    cmp w10, w11
    b.eq .Laccept
    cbz w10, .Lsyntax_error
    tbnz w10, #31, .Lreduce

    sub w10, w10, #1
    ldr w9, [x20, #16]
    cmp w10, w9
    b.hs .Lbad_table
    ldr w9, [x19, #48]
    cmp w27, w9
    b.hs .Lstack_full
    ldr w0, [sp, #2312]
    ldr w1, [x24, x0, lsl #2]
    and w1, w1, #1
    ldp w2, w3, [sp, #100]
    cmp w0, #1
    b.ne .Lshift_allocate
    orr w1, w1, #6
    bl .Lrecord_error
    ldr x30, [x20, #8]
.Lshift_allocate:
    ldr w4, [x19, #32]
    cmp w17, w4
    b.hs .Lnodes_full
    add x6, x22, x17, lsl #5
    stp w0, w1, [x6]
    stp w2, w3, [x6, #8]
    mov w7, #-1
    stp w7, w7, [x6, #16]
    stp w7, w7, [x6, #24]
    add x9, x23, x27, lsl #3
    stp w10, w17, [x9]
    add w17, w17, #1
    add w27, w27, #1
    ldr x9, [sp, #2304]
    cbz x9, .Lconsume
    ldr w0, [sp, #2320]
    cbz w0, .Lconsume
    bl .Lname_scope_action
    cmn w0, #1
    b.eq .Lreturn_status
    b .Lconsume

.Lreduce:
    neg w9, w10
    sub w9, w9, #1
    ldr w10, [x20, #20]
    cmp w9, w10
    b.hs .Lbad_table
    str w9, [sp, #2316]
    ldr x10, [x20, #64]
    add x10, x10, x9, lsl #3
    ldp w10, w11, [x10]
    cmp w10, w30
    b.lo .Lbad_table
    ldr w9, [x20, #4]
    cmp w10, w9
    b.hs .Lbad_table
    cmp w11, w27
    b.hs .Lbad_table
    sub w9, w27, w11
    add x12, x23, x9, lsl #3
    cmp w11, #1
    b.eq .Lreduce_single
    ldr w2, [sp, #100]
    mov w3, w2
    ldr w1, [x24, x10, lsl #2]
    and w1, w1, #1
    cbz w11, .Lreduce_allocate
    ldr w9, [x12, #4]
    cmp w9, w17
    b.hs .Lbad_table
    add x9, x22, x9, lsl #5
    ldr w2, [x9, #8]
    sub w9, w11, #1
    add x9, x12, x9, lsl #3
    ldr w9, [x9, #4]
    cmp w9, w17
    b.hs .Lbad_table
    add x9, x22, x9, lsl #5
    ldr w3, [x9, #12]
.Lreduce_allocate:
    ldr w4, [x19, #32]
    cmp w17, w4
    b.hs .Lnodes_full
    mov w13, w17
    add x14, x22, x13, lsl #5
    stp w10, w1, [x14]
    stp w2, w3, [x14, #8]
    mov w7, #-1
    stp w7, w7, [x14, #16]
    stp w7, w7, [x14, #24]
    add w17, w17, #1
    mov w6, #0
    cbz w11, .Lreduce_goto_ready
    ldr w7, [x12, #4]
    cmp w7, w13
    b.hs .Lbad_table
    add x16, x22, x7, lsl #5
    ldr w6, [x16, #4]
    str w13, [x16, #28]
    str w7, [x14, #16]
    mov w15, #1
.Lreduce_children:
    add x9, x12, x15, lsl #3
    ldr w7, [x9, #4]
    cmp w7, w13
    b.hs .Lbad_table
    add x8, x22, x7, lsl #5
    ldr w9, [x8, #4]
    orr w6, w6, w9
    str w13, [x8, #28]
    str w7, [x16, #24]
    mov x16, x8
    add w15, w15, #1
    cmp w15, w11
    b.lo .Lreduce_children
    str w7, [x14, #20]
.Lreduce_goto:
    tst w6, #6
    b.eq .Lreduce_goto_ready
    ldr w9, [x14, #4]
    orr w9, w9, #4
    str w9, [x14, #4]
.Lreduce_goto_ready:
    ldr w9, [x12, #-8]
    ldr w4, [x20, #16]
    cmp w9, w4
    b.hs .Lbad_table
    sub w10, w10, w30
    lsr x4, x30, #32
    umaddl x9, w9, w4, x10
    ldr x4, [x20, #56]
    ldr w9, [x4, x9, lsl #2]
    ldr w4, [x20, #16]
    cmp w9, w4
    b.hs .Lbad_table
    ldr w4, [x19, #48]
    sub w5, w27, w11
    cmp w5, w4
    b.hs .Lstack_full
    stp w9, w13, [x12]
    add w27, w5, #1
    ldr x12, [sp, #2304]
    cbz x12, .Laction_valid_state
    ldr w0, [sp, #2316]
    mov w1, w13
    bl .Lname_reduce_action
    cmn w0, #1
    b.eq .Lreturn_status
    ldr x30, [x20, #8]
    b .Laction

/* Unit productions still emit their complete wrapper node. Link one child directly. */
.Lreduce_single:
    ldr w16, [x12, #4]
    cmp w16, w17
    b.hs .Lbad_table
    add x14, x22, x16, lsl #5
    ldp w2, w3, [x14, #8]
    ldr w1, [x24, x10, lsl #2]
    and w1, w1, #1
    ldr w9, [x14, #4]
    tst w9, #6
    cset w9, ne
    orr w1, w1, w9, lsl #2
    ldr w4, [x19, #32]
    cmp w17, w4
    b.hs .Lnodes_full
    mov w13, w17
    add x6, x22, x13, lsl #5
    stp w10, w1, [x6]
    stp w2, w3, [x6, #8]
    stp w16, w16, [x6, #16]
    mov w7, #-1
    stp w7, w7, [x6, #24]
    str w13, [x14, #28]
    add w17, w17, #1
    b .Lreduce_goto_ready

.Lsyntax_error:
    ldr x9, [sp, #2328]
    cbz x9, .Lsyntax_recover
    ldr w10, [x20]
    cmp w10, #4
    b.lo .Lsyntax_recover
    ldr w10, [x9, #28]
    cbnz w10, .Lsyntax_recover
    ldr w10, [x9, #16]
    cbz w10, .Lsyntax_recover
    mov w0, #11
    b .Lstore_status
.Lsyntax_recover:
    mov w0, #1
    mov w1, #7
    ldp w2, w3, [sp, #100]
    bl .Lnew_node
    cmn w0, #1
    b.eq .Lreturn_status
    bl .Lrecord_error
    ldr w9, [sp, #96]
    cbnz w9, .Lconsume
    ldr w0, [x20, #28]
    mov w1, #7
    mov w2, #0
    mov w3, w28
    bl .Lnew_node
    cmn w0, #1
    b.eq .Lreturn_status
    b .Lfinish
.Laccept:
    ldr x9, [sp, #2304]
    cbz x9, .Laccept_names_valid
    ldr w10, [x19, #76]
    cbnz w10, .Laccept_names_valid
    ldr w10, [x9, #28]
    cmp w10, #1
    b.ne .Lbad_table
.Laccept_names_valid:
    ldr w9, [sp, #96]
    cbnz w9, .Lbad_table
    cmp w27, #2
    b.ne .Lbad_table
    ldr w0, [x23, #12]
    cmp w0, w17
    b.hs .Lbad_table
    add x9, x22, x0, lsl #5
    ldr w9, [x9]
    ldr w10, [x20, #28]
    cmp w9, w10
    b.ne .Lbad_table
.Lfinish:
    mov w25, w0
    str w25, [x19, #72]
    add x12, x22, x25, lsl #5
    str wzr, [x12, #8]
    str w28, [x12, #12]
    ldr w9, [x19, #76]
    cbz w9, .Lsuccess
    ldr w9, [x12, #4]
    orr w9, w9, #4
    str w9, [x12, #4]
.Lfinish_roots:
    mov w26, #0
    mov w16, w17
    mov w15, #0
    mov w21, w25
/* Attach incomplete roots first, then put diagnostics inside their containers. */
.Lorphans:
    cmp w26, w16
    b.hs .Lorphan_pass
    cmp w26, w25
    b.eq .Lnext_orphan
    add x13, x22, x26, lsl #5
    ldr w9, [x13, #28]
    cmn w9, #1
    b.ne .Lnext_orphan
    ldr w9, [x13]
    cmp w9, #1
    cset w9, eq
    cmp w9, w15
    b.ne .Lnext_orphan
    mov w10, w25
    add x12, x22, x10, lsl #5
    ldr w1, [x13, #8]
    ldr w5, [x13, #12]
    cbz w15, .Lorphan_container
    /* Diagnostics arrive in source order. Retry the last containing branch. */
    mov w10, w21
.Lorphan_cached_container:
    add x12, x22, x10, lsl #5
    ldr w4, [x12, #8]
    cmp w4, w1
    b.hi .Lorphan_cached_parent
    ldr w4, [x12, #12]
    cmp w4, w5
    b.hs .Lorphan_container
.Lorphan_cached_parent:
    ldr w10, [x12, #28]
    cmn w10, #1
    b.ne .Lorphan_cached_container
    mov w10, w25
    add x12, x22, x10, lsl #5
.Lorphan_container:
    /* Ordered children cannot contain a later, nonempty diagnostic. */
    ldr w2, [x12, #20]
    cmn w2, #1
    b.eq .Lorphan_attach
    add x9, x22, x2, lsl #5
    ldr w4, [x9, #12]
    cmp w4, w1
    b.lo .Lorphan_attach
    b.hi .Lorphan_search
    cmp w1, w5
    b.lo .Lorphan_attach
.Lorphan_search:
    ldr w2, [x12, #16]
.Lorphan_descend:
    cmn w2, #1
    b.eq .Lorphan_attach
    add x9, x22, x2, lsl #5
    ldr w4, [x9, #8]
    cmp w4, w1
    b.hi .Lorphan_attach
    ldr w4, [x9]
    ldr w6, [x20, #8]
    cmp w4, w6
    b.lo .Lorphan_descend_next
    ldr w4, [x9, #12]
    cmp w4, w5
    b.lo .Lorphan_descend_next
    mov w10, w2
    mov x12, x9
    b .Lorphan_container
.Lorphan_descend_next:
    ldr w2, [x9, #24]
    b .Lorphan_descend
.Lorphan_attach:
    mov w21, w10
    str w10, [x13, #28]
    mov w11, w10
.Lorphan_error_flags:
    add x9, x22, x11, lsl #5
    ldr w4, [x9, #4]
    tbnz w4, #2, .Lorphan_insert
    orr w4, w4, #4
    str w4, [x9, #4]
    ldr w11, [x9, #28]
    cmn w11, #1
    b.ne .Lorphan_error_flags
.Lorphan_insert:
    ldr w3, [x12, #20]
    cmn w3, #1
    b.eq .Lorphan_insert_head
    add x9, x22, x3, lsl #5
    ldr w4, [x9, #8]
    cmp w4, w1
    b.lo .Lorphan_append
    b.hi .Lorphan_insert_head
    ldr w4, [x9, #12]
    cmp w4, w5
    b.ls .Lorphan_append
.Lorphan_insert_head:
    ldr w2, [x12, #16]
    mov w3, #-1
    b .Linsert_orphan
.Lorphan_append:
    mov w2, #-1
    b .Lorphan_position
.Linsert_orphan:
    cmn w2, #1
    b.eq .Lorphan_position
    add x9, x22, x2, lsl #5
    ldr w4, [x9, #8]
    cmp w4, w1
    b.hi .Lorphan_position
    b.lo .Lorphan_insert_next
    ldr w4, [x9, #12]
    cmp w4, w5
    b.hi .Lorphan_position
.Lorphan_insert_next:
    mov w3, w2
    ldr w2, [x9, #24]
    b .Linsert_orphan
.Lorphan_position:
    str w2, [x13, #24]
    cmn w3, #1
    b.ne .Lorphan_after
    str w26, [x12, #16]
    b .Lorphan_tail
.Lorphan_after:
    add x9, x22, x3, lsl #5
    str w26, [x9, #24]
.Lorphan_tail:
    cmn w2, #1
    b.ne .Lnext_orphan
    str w26, [x12, #20]
.Lnext_orphan:
    add w26, w26, #1
    b .Lorphans
.Lorphan_pass:
    cbnz w15, .Lsuccess
    mov w15, #1
    mov w26, #0
    mov w21, w25
    b .Lorphans
.Lsuccess:
    mov w0, #0
    b .Lstore_status
.Lbad_abi:
    mov w0, #1
    b .Lstore_status
.Lbad_argument:
    mov w0, #2
    b .Lstore_status
.Lnodes_full:
    mov w0, #3
    b .Lstore_status
.Lstack_full:
    mov w0, #4
    b .Lstore_status
.Lbad_table:
    mov w0, #6
    b .Lstore_status
.Lambiguity_capacity:
    mov w0, #10
.Lstore_status:
    str w0, [x19, #80]
.Lreturn_status:
    str w17, [x19, #36]
    str w27, [x19, #52]
    ldr w0, [x19, #80]
    ldp x19, x20, [sp, #16]
    ldp x21, x22, [sp, #32]
    ldp x23, x24, [sp, #48]
    ldp x25, x26, [sp, #64]
    ldp x27, x28, [sp, #80]
    ldp x29, x30, [sp]
    add sp, sp, #2336
    ret
.Lnull_argument:
    mov w0, #2
    ret

/* Cached token IDs stay raw. Recheck names after every LR reduction. Preserve x9. */
.Lclassify_name:
    ldr w1, [x20, #112]
    cbz w1, .Lname_unchanged
    ldr x2, [x20, #120]
.Lname_candidate:
    ldr w3, [x2], #4
    cmp w3, w0
    b.eq .Lname_candidate_found
    subs w1, w1, #1
    b.ne .Lname_candidate
.Lname_unchanged:
    ret
.Lname_candidate_found:
    ldp w6, w7, [sp, #100]
    cmp w6, w7
    b.hs .Lname_invalid
    cmp w7, w28
    b.hi .Lname_invalid
    ldr x1, [sp, #2304]
    ldr w2, [x1, #12]
    ldr x1, [x1]
    /* Reduction actions validate every stored span and terminal before insertion. */
.Lname_binding_next:
    cbz w2, .Lname_unchanged
    sub w2, w2, #1
    add x3, x1, x2, lsl #4
    ldp w4, w5, [x3]
    sub w5, w5, w4
    ldp w6, w7, [sp, #100]
    sub w7, w7, w6
    cmp w5, w7
    b.ne .Lname_binding_next
    ldr x8, [x19, #8]
    add x4, x8, x4
    add x6, x8, x6
.Lname_compare:
    ldrb w10, [x4], #1
    ldrb w11, [x6], #1
    cmp w10, w11
    b.ne .Lname_binding_next
    subs w5, w5, #1
    b.ne .Lname_compare
    ldr w0, [x3, #8]
    ret

/* Reduction rows select a complete RHS child, never a guessed token spelling. */
.Lname_reduce_action:
    ldr x2, [x20, #128]
    add x2, x2, x0, lsl #4
    ldp w3, w4, [x2]
    ldp w5, w6, [x2, #8]
    cbnz w3, .Lname_reduce_present
    orr w7, w4, w5
    orr w7, w7, w6
    cbnz w7, .Lname_invalid
    mov w0, #0
    ret
.Lname_reduce_present:
    cmp w3, #2
    b.eq .Lname_reduce_pop
    cmp w3, #1
    b.ne .Lname_invalid
    cbnz w6, .Lname_invalid
    cmp w5, #2
    b.lo .Lname_invalid
    ldr w6, [x20, #8]
    cmp w5, w6
    b.hs .Lname_invalid
    ldr w6, [x24, x5, lsl #2]
    tbnz w6, #1, .Lname_invalid
    ldr x2, [x20, #64]
    add x2, x2, x0, lsl #3
    ldr w6, [x2, #4]
    cmp w4, w6
    b.hs .Lname_invalid
    cmp w1, w17
    b.hs .Lname_invalid
    add x2, x22, x1, lsl #5
    ldr w3, [x2, #16]
.Lname_child:
    cmp w3, w1
    b.hs .Lname_invalid
    add x2, x22, x3, lsl #5
    cbz w4, .Lname_child_found
    ldr w3, [x2, #24]
    sub w4, w4, #1
    b .Lname_child
.Lname_child_found:
    ldp w4, w7, [x2, #8]
    cmp w4, w7
    b.hs .Lname_invalid
    cmp w7, w28
    b.hi .Lname_invalid
    ldr x1, [sp, #2304]
    ldr w6, [x1, #12]
    ldr w3, [x1, #8]
    cmp w6, w3
    b.hs .Lname_bindings_full
    ldr x2, [x1]
    add x2, x2, x6, lsl #4
    stp w4, w7, [x2]
    stp w5, wzr, [x2, #8]
    add w6, w6, #1
    str w6, [x1, #12]
    mov w0, #0
    ret
.Lname_reduce_pop:
    orr w7, w4, w5
    cbnz w7, .Lname_invalid
    cbz w6, .Lname_invalid
    lsr w7, w6, #16
    cbnz w7, .Lname_invalid
    mov w0, w6
    b .Lname_scope_action

/* Scope markers restore the exact binding prefix. The implicit root cannot pop. */
.Lname_scope_action:
    and w2, w0, #0xffff
    lsr w3, w0, #16
    ldr x1, [sp, #2304]
    ldr w4, [x1, #28]
    cmp w2, w4
    b.hs .Lname_invalid
    sub w5, w4, w2
    adds w7, w5, w3
    b.cs .Lname_scopes_full
    ldr w6, [x1, #24]
    cmp w7, w6
    b.hi .Lname_scopes_full
    ldr x8, [x1, #16]
    ldr w6, [x1, #12]
    cbz w2, .Lname_scope_push
    ldr w10, [x8, x5, lsl #2]
    cmp w10, w6
    b.hi .Lname_invalid
    mov w6, w10
    str w6, [x1, #12]
.Lname_scope_push:
    cmp w5, w7
    b.hs .Lname_scope_done
    str w6, [x8, x5, lsl #2]
    add w5, w5, #1
    b .Lname_scope_push
.Lname_scope_done:
    str w7, [x1, #28]
    mov w0, #0
    ret
.Lname_invalid:
    mov w0, #6
    b .Lname_error
.Lname_bindings_full:
    mov w0, #8
    b .Lname_error
.Lname_scopes_full:
    mov w0, #9
.Lname_error:
    str w0, [x19, #80]
    mov w0, #-1
    ret

/* Only x9 is scratch. Preserve token and parser registers. */
.Lrecord_error:
    ldr w9, [x19, #76]
    add w9, w9, #1
    str w9, [x19, #76]
    ldr w9, [sp, #100]
    str w9, [x19, #92]
    ret

/* Inputs w0..w3. Preserve x10..x16; w17 holds the node count until return. */
.Lnew_node:
    mov w4, w17
    ldr w5, [x19, #32]
    cmp w4, w5
    b.hs .Lnew_node_full
    add x6, x22, x4, lsl #5
    stp w0, w1, [x6]
    stp w2, w3, [x6, #8]
    mov w7, #-1
    stp w7, w7, [x6, #16]
    stp w7, w7, [x6, #24]
    mov w0, w4
    add w4, w4, #1
    mov w17, w4
    ret
.Lnew_node_full:
    mov w4, #3
    str w4, [x19, #80]
    mov w0, #-1
    ret

/* Return a non-skipped token. x25 is source cursor; x26 is cache cursor.
 * Mode state: 416 count; 420 frame index; 424 dynamic lookahead high-water.
 * Frames: 512..2047, 24 bytes each: mode/depth, delimiter start/end, target/state.
 * Body source starts: 2048..2303, one 32-bit offset per mode frame.
 * Cached and scanned tokens apply the same action before skip handling. */
.Lnext_token:
    cmp x25, x28
    b.hs .Llex_eof
    ldr w9, [x19, #68]
    cmp w26, w9
    b.hs .Llex_scan
    ldr x9, [x19, #56]
    add x9, x9, x26, lsl #4
    ldp w0, w1, [x9]
    ldr w2, [x9, #8]
    cmp w1, w25
    b.ne .Llex_bad_table
    cmp w2, w1
    b.ls .Llex_bad_table
    cmp w2, w28
    b.hi .Llex_bad_table
    ldr w9, [x19, #88]
    add w9, w9, #1
    str w9, [x19, #88]
    b .Llex_deliver
.Llex_scan:
    str w25, [sp, #424]
    ldr w9, [sp, #416]
    cbz w9, .Llex_dfa
    ldr w9, [sp, #420]
    add x0, sp, #512
    add w9, w9, w9, lsl #1
    add x0, x0, x9, lsl #3
    ldr w9, [x0, #20]
    cmp w9, #2
    b.ne .Llex_dfa
    ldr x4, [x19, #8]
    cbz x25, .Llex_delimiter_line
    sub x9, x25, #1
    ldrb w9, [x4, x9]
    cmp w9, #10
    b.ne .Llex_dfa
.Llex_delimiter_line:
    ldp w6, w7, [x0, #8]
    ldr w8, [x0, #16]
    mov x11, x25
    tbnz w8, #27, .Llex_delimiter_indent_start
    tbz w8, #25, .Llex_delimiter_compare
.Llex_delimiter_tabs:
    cmp x11, x28
    b.hs .Llex_delimiter_miss
    ldrb w9, [x4, x11]
    add x10, x11, #1
    str w10, [sp, #424]
    cmp w9, #9
    b.ne .Llex_delimiter_compare
    add x11, x11, #1
    b .Llex_delimiter_tabs
.Llex_delimiter_indent_start:
    mov w12, #0
    mov w13, #0
.Llex_delimiter_indent:
    cmp x11, x28
    b.hs .Llex_delimiter_miss
    ldrb w9, [x4, x11]
    add x10, x11, #1
    str w10, [sp, #424]
    cmp w9, #32
    b.eq .Llex_delimiter_indent_byte
    cmp w9, #9
    b.ne .Llex_delimiter_indent_end
.Llex_delimiter_indent_byte:
    cbz w12, .Llex_delimiter_indent_kind
    cmp w12, w9
    b.eq .Llex_delimiter_indent_kind
    mov w13, #1
.Llex_delimiter_indent_kind:
    mov w12, w9
    add x11, x11, #1
    b .Llex_delimiter_indent
.Llex_delimiter_indent_end:
    sub w5, w11, w25
.Llex_delimiter_compare:
    cmp w6, w7
    b.hs .Llex_delimiter_tail
    cmp x11, x28
    b.hs .Llex_delimiter_miss
    ldrb w9, [x4, x6]
    ldrb w10, [x4, x11]
    add x11, x11, #1
    str w11, [sp, #424]
    add w6, w6, #1
    cmp w9, w10
    b.ne .Llex_delimiter_miss
    b .Llex_delimiter_compare
.Llex_delimiter_tail:
    mov w14, w11
    cmp x11, x28
    b.hs .Llex_delimiter_match
    ldrb w9, [x4, x11]
    add x11, x11, #1
    str w11, [sp, #424]
    tbnz w8, #26, .Llex_delimiter_boundary
    cmp w9, #10
    b.ne .Llex_delimiter_miss
    b .Llex_delimiter_match
.Llex_delimiter_boundary:
    cmp w9, #128
    b.hs .Llex_delimiter_miss
    sub w10, w9, #48
    cmp w10, #9
    b.ls .Llex_delimiter_miss
    orr w10, w9, #32
    sub w10, w10, #97
    cmp w10, #25
    b.ls .Llex_delimiter_miss
    cmp w9, #95
    b.eq .Llex_delimiter_miss
.Llex_delimiter_match:
    tbz w8, #27, .Llex_delimiter_ready
    cbnz w13, .Llex_delimiter_invalid_indent
    cbz w5, .Llex_delimiter_ready
    ldr w6, [sp, #420]
    add x3, sp, #2048
    ldr w6, [x3, x6, lsl #2]
    /* Check only the required prefix. Extra body indentation remains literal. */
.Llex_delimiter_body_line:
    cmp w6, w25
    b.hs .Llex_delimiter_ready
    mov w3, #0
.Llex_delimiter_body_prefix:
    cmp w3, w5
    b.hs .Llex_delimiter_body_tail
    cmp w6, w25
    b.hs .Llex_delimiter_ready
    ldrb w9, [x4, x6]
    cmp w9, w12
    b.eq .Llex_delimiter_body_space
    cmp w9, #10
    b.eq .Llex_delimiter_body_blank
    cmp w9, #13
    b.ne .Llex_delimiter_invalid_indent
    add w10, w6, #1
    cmp w10, w25
    b.hs .Llex_delimiter_invalid_indent
    ldrb w9, [x4, x10]
    cmp w9, #10
    b.ne .Llex_delimiter_invalid_indent
    mov w6, w10
.Llex_delimiter_body_blank:
    add w6, w6, #1
    b .Llex_delimiter_body_line
.Llex_delimiter_body_space:
    add w6, w6, #1
    add w3, w3, #1
    b .Llex_delimiter_body_prefix
.Llex_delimiter_body_tail:
    cmp w6, w25
    b.hs .Llex_delimiter_ready
    ldrb w9, [x4, x6]
    add w6, w6, #1
    cmp w9, #10
    b.ne .Llex_delimiter_body_tail
    b .Llex_delimiter_body_line
.Llex_delimiter_invalid_indent:
    mov w13, #1
    b .Llex_delimiter_emit
.Llex_delimiter_ready:
    ubfx w13, w8, #8, #16
.Llex_delimiter_emit:
    mov w10, w25
    mov w15, w11
    b .Llex_matched
.Llex_delimiter_miss:
    /* The DFA still owns the body token. Preserve bytes inspected by matching. */
.Llex_dfa:
    mov x10, x25
    mov x11, x25
    mov w12, #0
    mov w13, #-1
    mov w14, w25
    mov w15, w25
    ldr x6, [x20, #32]
    ldr x7, [x20, #40]
    ldr w8, [x20, #24]
    ldr x4, [x19, #8]
    ldr w9, [sp, #416]
    cbz w9, .Llex_start_ready
    ldr w9, [sp, #420]
    add x0, sp, #512
    add w9, w9, w9, lsl #1
    add x0, x0, x9, lsl #3
    ldr w9, [x0]
    ldr x0, [x20, #96]
    ldr w12, [x0, x9, lsl #2]
    cmp w12, w8
    b.hs .Llex_bad_scanned_table
.Llex_start_ready:
    mov w16, #-1
.Llex_byte:
    cmp x11, x28
    b.hs .Llex_matched
    ldrb w9, [x4, x11]
    add x11, x11, #1
    mov w15, w11
    lsl x0, x12, #8
    add x0, x0, x9
    ldr w12, [x6, x0, lsl #2]
    cmn w12, #1
    b.eq .Llex_matched
    cmp w12, w8
    b.hs .Llex_bad_scanned_table
    ldr w0, [x7, x12, lsl #2]
    cmn w0, #1
    b.eq .Llex_byte
    cmp w0, #2
    b.lo .Llex_bad_scanned_table
    mov w13, w0
    mov w14, w11
    cmp w12, w16
    b.eq .Llex_same_state
    mov w16, w12
    b .Llex_byte
/* Equal DFA states let four independent transitions share one row address.
 * This path is grammar-independent and still emits the same longest-match token. */
.Llex_same_state:
    sub x3, x28, x11
    cmp x3, #4
    b.lo .Llex_byte
    add x5, x6, x12, lsl #10
    ldr w9, [x4, x11]
    and w0, w9, #255
    ldr w0, [x5, x0, lsl #2]
    cmp w0, w12
    b.ne .Llex_byte
    ubfx w0, w9, #8, #8
    ldr w0, [x5, x0, lsl #2]
    cmp w0, w12
    b.ne .Llex_byte
    ubfx w0, w9, #16, #8
    ldr w0, [x5, x0, lsl #2]
    cmp w0, w12
    b.ne .Llex_byte
    lsr w0, w9, #24
    ldr w0, [x5, x0, lsl #2]
    cmp w0, w12
    b.ne .Llex_byte
    add x11, x11, #4
    mov w15, w11
    mov w14, w11
    b .Llex_same_state
.Llex_matched:
    sub w3, w11, w10
    ldr w0, [x19, #84]
    adds w0, w0, w3
    csinv w0, w0, wzr, cc
    str w0, [x19, #84]
    cmn w13, #1
    b.ne .Llex_save
    mov w13, #1
    add w14, w10, #1
.Llex_save:
    ldr w9, [sp, #424]
    cmp w15, w9
    csel w15, w15, w9, hs
    ldr w9, [x19, #64]
    cmp w26, w9
    b.hs .Llex_full
    ldr x9, [x19, #56]
    add x9, x9, x26, lsl #4
    stp w13, w10, [x9]
    stp w14, w15, [x9, #8]
    add w9, w26, #1
    str w9, [x19, #68]
    mov w0, w13
    mov w1, w10
    mov w2, w14
.Llex_deliver:
    ldr w9, [x20, #8]
    cmp w0, w9
    b.hs .Llex_bad_table
    ldr w10, [sp, #416]
    cbz w10, .Llex_mode_applied
    ldr w11, [sp, #420]
    add x12, sp, #512
    add w13, w11, w11, lsl #1
    add x12, x12, x13, lsl #3
    ldr w13, [x12]
    cmp w13, w10
    b.hs .Llex_bad_table
    umaddl x14, w13, w9, x0
    ldr x15, [x20, #104]
    add x15, x15, x14, lsl #3
    ldp w13, w14, [x15]
    lsr w15, w13, #16
    and w13, w13, #0xffff
    cbz w15, .Llex_mode_dispatch
    sub w3, w2, w1
    cmp w15, w3
    b.hi .Llex_bad_table
    add w2, w1, w15
    /* Keep the full lookahead_end so edits invalidate the complete probe. */
    ldr x3, [x19, #56]
    add x3, x3, x26, lsl #4
    str w2, [x3, #8]
.Llex_mode_dispatch:
    cmp w13, #1
    b.eq .Llex_mode_push
    cmp w13, #5
    b.eq .Llex_mode_switch
    cmp w13, #6
    b.eq .Llex_mode_enter
    cmp w13, #7
    b.eq .Llex_mode_capture
    cmp w13, #8
    b.eq .Llex_mode_begin
    cbnz w14, .Llex_bad_table
    cbz w13, .Llex_mode_applied
    cmp w13, #2
    b.eq .Llex_mode_pop
    cmp w13, #3
    b.eq .Llex_mode_open
    cmp w13, #4
    b.ne .Llex_bad_table
    ldr w13, [x12, #4]
    cbz w13, .Llex_mode_close_zero
    sub w13, w13, #1
    str w13, [x12, #4]
    b .Llex_mode_applied
.Llex_mode_close_zero:
    cbz w11, .Llex_mode_applied
.Llex_mode_pop:
    cbz w11, .Llex_bad_table
    sub w11, w11, #1
    str w11, [sp, #420]
    b .Llex_mode_applied
.Llex_mode_open:
    ldr w13, [x12, #4]
    adds w13, w13, #1
    b.cs .Llex_mode_full
    str w13, [x12, #4]
    b .Llex_mode_applied
.Llex_mode_push:
    cmp w14, w10
    b.hs .Llex_bad_table
    add w11, w11, #1
    cmp w11, #64
    b.hs .Llex_mode_full
    str w11, [sp, #420]
    stp w14, wzr, [x12, #24]
    str xzr, [x12, #32]
    str xzr, [x12, #40]
    b .Llex_mode_applied
.Llex_mode_switch:
    cmp w14, w10
    b.hs .Llex_bad_table
    str w14, [x12]
    b .Llex_mode_applied
.Llex_mode_enter:
    lsr w13, w14, #16
    cmp w13, w10
    b.hs .Llex_bad_table
    and w14, w14, #0xffff
    cmp w14, w10
    b.hs .Llex_bad_table
    add w15, w11, #1
    cmp w15, #64
    b.hs .Llex_mode_full
    str w13, [x12]
    b .Llex_mode_push
.Llex_mode_capture:
    cbz w11, .Llex_bad_table
    lsr w13, w14, #28
    cbnz w13, .Llex_bad_table
    and w13, w14, #255
    cmp w13, w10
    b.hs .Llex_bad_table
    ubfx w13, w14, #8, #16
    cmp w13, #2
    b.lo .Llex_bad_table
    cmp w13, w9
    b.hs .Llex_bad_table
    ldr w13, [x24, x13, lsl #2]
    tbnz w13, #1, .Llex_bad_table
    mov w13, w1
    mov w15, w2
    tbz w14, #24, .Llex_mode_capture_span
    add w13, w13, #1
    sub w15, w15, #1
.Llex_mode_capture_span:
    cmp w13, w15
    b.hs .Llex_bad_table
    sub x12, x12, #24
    ldr w3, [x12, #20]
    cbnz w3, .Llex_mode_full
    stp w13, w15, [x12, #8]
    mov w3, #1
    stp w14, w3, [x12, #16]
    sub w11, w11, #1
    str w11, [sp, #420]
    b .Llex_mode_applied
.Llex_mode_begin:
    cmp w14, w10
    b.hi .Llex_bad_table
    cbz w14, .Llex_mode_begin_pending
    sub w13, w14, #1
    str w13, [x12]
.Llex_mode_begin_pending:
    ldr w13, [x12, #20]
    cmp w13, #1
    b.ne .Llex_mode_applied
    add w11, w11, #1
    cmp w11, #64
    b.hs .Llex_mode_full
    ldr w14, [x12, #16]
    and w13, w14, #255
    cmp w13, w10
    b.hs .Llex_bad_table
    ldr x3, [x12, #8]
    stp w13, wzr, [x12, #24]
    str x3, [x12, #32]
    mov w13, #2
    stp w14, w13, [x12, #40]
    str wzr, [x12, #20]
    str w11, [sp, #420]
    add x3, sp, #2048
    str w2, [x3, x11, lsl #2]
    b .Llex_mode_applied
.Llex_mode_applied:
    mov w25, w2
    add w26, w26, #1
    ldr w9, [x24, x0, lsl #2]
    tbnz w9, #1, .Lnext_token
    ret
.Llex_mode_full:
    mov w9, #7
    b .Llex_failure
.Llex_eof:
    mov w0, #0
    mov w1, w28
    mov w2, w28
    ret
.Llex_full:
    mov w9, #5
    b .Llex_failure
.Llex_bad_table:
    mov w9, #6
    b .Llex_failure
.Llex_bad_scanned_table:
    sub w3, w11, w10
    ldr w0, [x19, #84]
    adds w0, w0, w3
    csinv w0, w0, wzr, cc
    str w0, [x19, #84]
    mov w9, #6
.Llex_failure:
    str w9, [x19, #80]
    mov w0, #-1
    ret

/* Frame: 112..120 layout IDs; 124 depth; 128 brackets; 132 line/target indent;
 * 136 pending; 140 line start; 144..148 token; 108 end; 152 LR; 160..412 indents.
 * Layout grammars rebuild their cache. Virtual tokens never enter that cache. */
.Llayout_next:
    str x30, [sp, #152]
    ldr w9, [sp, #136]
    cbnz w9, .Llayout_pending
.Llayout_read:
    bl .Lnext_token
    cmn w0, #1
    b.eq .Llayout_return
    cbz w0, .Llayout_eof
    ldr w9, [x24, x0, lsl #2]
    tbnz w9, #2, .Llayout_newline
    stp w0, w1, [sp, #144]
    str w2, [sp, #108]
    ldr w9, [sp, #128]
    cbnz w9, .Llayout_deliver
    ldr w9, [sp, #140]
    cbz w9, .Llayout_deliver
    ldr w10, [sp, #132]
    mov w11, #0
    ldr x4, [x19, #8]
.Llayout_spaces:
    cmp w10, w1
    b.hs .Llayout_compare
    ldrb w9, [x4, x10]
    cmp w9, #32
    b.ne .Llayout_bad_indent
    add w10, w10, #1
    add w11, w11, #1
    b .Llayout_spaces
.Llayout_compare:
    str wzr, [sp, #140]
    str w11, [sp, #132]
    ldr w9, [sp, #124]
    add x10, sp, #160
    ldr w12, [x10, x9, lsl #2]
    cmp w11, w12
    b.eq .Llayout_deliver
    b.lo .Llayout_queue_dedent
    cmp w9, #63
    b.hs .Llayout_limit
    add w9, w9, #1
    str w9, [sp, #124]
    str w11, [x10, x9, lsl #2]
    mov w9, #1
    str w9, [sp, #136]
    ldr w0, [sp, #116]
    mov w2, w1
    b .Llayout_return
.Llayout_queue_dedent:
    mov w9, #1
    str w9, [sp, #136]
.Llayout_pending:
    ldr w9, [sp, #124]
    ldr w11, [sp, #132]
    add x10, sp, #160
    ldr w12, [x10, x9, lsl #2]
    cmp w11, w12
    b.eq .Llayout_pending_done
    b.hi .Llayout_mismatched_indent
    cbz w9, .Llayout_mismatched_indent
    sub w9, w9, #1
    str w9, [sp, #124]
    ldr w0, [sp, #120]
    ldr w1, [sp, #148]
    mov w2, w1
    b .Llayout_return
.Llayout_pending_done:
    str wzr, [sp, #136]
    ldp w0, w1, [sp, #144]
    ldr w2, [sp, #108]
    cbz w0, .Llayout_return
    b .Llayout_deliver
.Llayout_bad_indent:
    str wzr, [sp, #140]
    mov w0, #1
    ldr w1, [sp, #132]
    ldr w2, [sp, #148]
    mov w9, #1
    str w9, [sp, #136]
    ldr w10, [sp, #124]
    add x9, sp, #160
    ldr w10, [x9, x10, lsl #2]
    str w10, [sp, #132]
    b .Llayout_return
.Llayout_mismatched_indent:
    str wzr, [sp, #136]
    mov w0, #1
    ldr w1, [sp, #148]
    mov w2, w1
    mov w9, #1
    str w9, [sp, #136]
    add x10, sp, #160
    ldr w9, [sp, #124]
    ldr w11, [x10, x9, lsl #2]
    str w11, [sp, #132]
    b .Llayout_return
.Llayout_newline:
    ldr w9, [sp, #128]
    cbnz w9, .Llayout_read
    ldr w9, [sp, #140]
    str w2, [sp, #132]
    cbnz w9, .Llayout_read
    mov w9, #1
    str w9, [sp, #140]
    b .Llayout_return
.Llayout_deliver:
    ldr w9, [x24, x0, lsl #2]
    tbz w9, #5, .Llayout_close
    ldr w10, [sp, #128]
    add w10, w10, #1
    str w10, [sp, #128]
.Llayout_close:
    tbz w9, #6, .Llayout_mark_line
    ldr w10, [sp, #128]
    cbz w10, .Llayout_mark_line
    sub w10, w10, #1
    str w10, [sp, #128]
.Llayout_mark_line:
    str wzr, [sp, #140]
    b .Llayout_return
.Llayout_eof:
    stp w0, w1, [sp, #144]
    str w2, [sp, #108]
    str wzr, [sp, #132]
    mov w9, #1
    str w9, [sp, #136]
    ldr w9, [sp, #140]
    cbnz w9, .Llayout_pending
    mov w9, #1
    str w9, [sp, #140]
    ldr w0, [sp, #112]
    b .Llayout_return
.Llayout_limit:
    mov w9, #4
    str w9, [x19, #80]
    mov w0, #-1
.Llayout_return:
    ldr x30, [sp, #152]
    ret

.p2align 2
.globl ENTRY(asast_invalidate)
ENTRY(asast_invalidate):
    cbz x0, .Linvalidate_argument
    cbz x1, .Linvalidate_argument
    ldp w2, w3, [x1]
    ldr w4, [x1, #8]
    cmp w2, w3
    b.hi .Linvalidate_argument
    cmp w4, w2
    b.lo .Linvalidate_argument
    ldr x5, [x0, #16]
    cmp x3, x5
    b.hi .Linvalidate_argument
    sub x5, x5, x3
    add x5, x5, x4
    lsr x5, x5, #32
    cbnz x5, .Linvalidate_argument
    ldr w3, [x0, #68]
    ldr w4, [x0, #64]
    cmp w3, w4
    b.hi .Linvalidate_argument
    ldr x4, [x0, #56]
    cbz x4, .Linvalidate_argument
    mov w5, #0
.Linvalidate_loop:
    cmp w5, w3
    b.hs .Linvalidate_done
    add x6, x4, x5, lsl #4
    ldr w6, [x6, #12]
    cmp w6, w2
    b.hs .Linvalidate_done
    add w5, w5, #1
    b .Linvalidate_loop
.Linvalidate_done:
    str w5, [x0, #68]
    mov w0, #0
    ret
.Linvalidate_argument:
    mov w0, #2
    ret

.p2align 2
.globl ENTRY(asast_node_child)
ENTRY(asast_node_child):
    cbz x0, .Lchild_none
    cmp w2, w1
    b.hs .Lchild_none
    add x4, x0, x2, lsl #5
    ldr w2, [x4, #16]
.Lchild_loop:
    cmp w2, w1
    b.hs .Lchild_none
    cbz w3, .Lchild_found
    sub w3, w3, #1
    add x4, x0, x2, lsl #5
    ldr w2, [x4, #24]
    b .Lchild_loop
.Lchild_found:
    mov w0, w2
    ret
.Lchild_none:
    mov w0, #-1
    ret

#ifndef __APPLE__
.section .note.GNU-stack,"",@progbits
#endif
