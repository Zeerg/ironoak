/* Structural Python declaration indexing (x86_64: macOS, Linux, Windows). */
/* No expression AST or syntax validator. */
.intel_syntax noprefix

#ifdef __APPLE__
#define ENTRY(name) _##name
#else
#define ENTRY(name) name
#endif

/* Fixed frame offsets relative to rbp (all fit in disp8). */
#define PI_INDENT         -48
#define PI_LINE_START     -52
#define PI_BRACKETS       -56
#define PI_LAST_END       -60
#define PI_LAST_LINE      -64
#define PI_PENDING_KIND   -68
#define PI_PENDING_INDENT -72
#define PI_PENDING_LINE   -76
#define PI_PENDING_START  -80
#define PI_STMT_START     -84
#define PI_FRAME_SUB      56  /* 6 pushes (48B) + 56B = 104B -> rsp 16B aligned */

.text
.p2align 4
.globl ENTRY(ironoak_python_index)
ENTRY(ironoak_python_index):
#ifdef _WIN32
    push rdi
    push rsi
    sub rsp, 8
    mov rdi, rcx
    call .Lpi_sysv_entry
    add rsp, 8
    pop rsi
    pop rdi
    ret
.Lpi_sysv_entry:
#endif
    test rdi, rdi
    jz .Lpi_null
    push rbp
    mov rbp, rsp
    push rbx
    push r12
    push r13
    push r14
    push r15
    sub rsp, PI_FRAME_SUB

    mov rbx, rdi                    /* rbx = ctx */
    mov r12, [rbx]                  /* r12 = source */
    mov r13, [rbx + 8]              /* r13 = source_len */
    mov r14, [rbx + 16]             /* r14 = declarations */
    mov r15, [rbx + 32]             /* r15 = scopes */
    mov dword ptr [rbx + 28], 0     /* count = 0 */
    mov dword ptr [rbx + 44], 0     /* status = 0 */
    mov dword ptr [rbx + 48], -1    /* error_byte = NONE */

    xor esi, esi                    /* rsi = pos = 0 */
    xor edi, edi                    /* edi = decl_count = 0 */
    xor r8d, r8d                    /* r8d = scope_len = 0 */
    mov r9d, 1                      /* r9d = line = 1 */

    mov rax, r13
    shr rax, 32
    test rax, rax
    jnz .Lpi_argument
    test r13, r13
    jz .Lpi_success
    test r12, r12
    jz .Lpi_argument
    test r14, r14
    jz .Lpi_argument
    test r15, r15
    jz .Lpi_argument

    mov dword ptr [rbp + PI_INDENT], 0
    mov dword ptr [rbp + PI_LINE_START], 1
    mov dword ptr [rbp + PI_BRACKETS], 0
    mov dword ptr [rbp + PI_LAST_END], 0
    mov dword ptr [rbp + PI_LAST_LINE], 0
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    mov dword ptr [rbp + PI_PENDING_INDENT], 0
    mov dword ptr [rbp + PI_PENDING_LINE], 0
    mov dword ptr [rbp + PI_PENDING_START], 0
    mov dword ptr [rbp + PI_STMT_START], 1

.Lpi_loop:
    cmp rsi, r13
    jae .Lpi_eof
    movzx eax, byte ptr [r12 + rsi]
    /* Frequency-ordered dispatch: spaces, mid-line ASCII letters, newline first. */
    cmp eax, 32
    je .Lpi_space
    cmp dword ptr [rbp + PI_LINE_START], 0
    jne .Lpi_at_line_start
    mov ecx, eax
    or ecx, 32
    sub ecx, 97
    cmp ecx, 25
    jbe .Lpi_word
    cmp eax, 10
    je .Lpi_newline
    cmp eax, 95
    je .Lpi_word
    cmp eax, 128
    jae .Lpi_word
    cmp eax, 35
    je .Lpi_comment
    cmp eax, 39
    je .Lpi_string
    cmp eax, 34
    je .Lpi_string
    cmp eax, 40
    je .Lpi_open
    cmp eax, 41
    je .Lpi_close
    cmp eax, 91
    je .Lpi_open
    cmp eax, 93
    je .Lpi_close
    cmp eax, 123
    je .Lpi_open
    cmp eax, 125
    je .Lpi_close
    cmp eax, 13
    je .Lpi_carriage
    cmp eax, 9
    je .Lpi_skip
    cmp eax, 92
    je .Lpi_backslash
    cmp eax, 12
    je .Lpi_skip
    test eax, eax
    jz .Lpi_argument
    mov dword ptr [rbp + PI_PENDING_KIND], 0
.Lpi_punctuation:
    mov dword ptr [rbp + PI_STMT_START], 0
    inc rsi
.Lpi_mark:
    mov [rbp + PI_LAST_END], esi
    mov [rbp + PI_LAST_LINE], r9d
    jmp .Lpi_loop

.Lpi_at_line_start:
    cmp eax, 10
    je .Lpi_newline
    cmp eax, 35
    je .Lpi_comment
    cmp eax, 9
    je .Lpi_tab
    cmp eax, 13
    je .Lpi_carriage
    cmp eax, 12
    je .Lpi_formfeed
    test eax, eax
    jz .Lpi_argument
    mov ecx, [rbp + PI_INDENT]
.Lpi_close_scopes:
    test r8d, r8d
    jz .Lpi_line_ready
    lea edx, [r8d - 1]
    mov r10d, [r15 + rdx*8]         /* scope.indent */
    cmp r10d, ecx
    jb .Lpi_line_ready
    mov r11d, [r15 + rdx*8 + 4]     /* scope.declaration */
    mov r8d, edx
    shl r11, 5
    mov r10d, [rbp + PI_LAST_END]
    mov [r14 + r11 + 16], r10d
    mov r10d, [rbp + PI_LAST_LINE]
    mov [r14 + r11 + 24], r10d
    jmp .Lpi_close_scopes
.Lpi_line_ready:
    mov dword ptr [rbp + PI_LINE_START], 0
    mov ecx, eax
    or ecx, 32
    sub ecx, 97
    cmp ecx, 25
    jbe .Lpi_word
    cmp eax, 95
    je .Lpi_word
    cmp eax, 128
    jae .Lpi_word
    cmp eax, 39
    je .Lpi_string
    cmp eax, 34
    je .Lpi_string
    cmp eax, 92
    je .Lpi_backslash
    cmp eax, 40
    je .Lpi_open
    cmp eax, 91
    je .Lpi_open
    cmp eax, 123
    je .Lpi_open
    cmp eax, 41
    je .Lpi_close
    cmp eax, 93
    je .Lpi_close
    cmp eax, 125
    je .Lpi_close
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    jmp .Lpi_punctuation

.Lpi_space:
    /* Batch-scan consecutive ASCII spaces (16B SSE2 + scalar tail; uses xmm0..xmm1 only). */
    mov r10, rsi
    inc rsi
    mov rcx, r13
    sub rcx, rsi
    cmp rcx, 16
    jb .Lpi_space_scalar
    mov eax, 0x20202020
    movd xmm0, eax
    pshufd xmm0, xmm0, 0
.Lpi_space_simd:
    movdqu xmm1, [r12 + rsi]
    pcmpeqb xmm1, xmm0
    pmovmskb eax, xmm1
    cmp eax, 0xffff
    jne .Lpi_space_scalar
    add rsi, 16
    sub rcx, 16
    cmp rcx, 16
    jae .Lpi_space_simd
.Lpi_space_scalar:
    cmp rsi, r13
    jae .Lpi_space_done
    cmp byte ptr [r12 + rsi], 32
    jne .Lpi_space_done
    inc rsi
    jmp .Lpi_space_scalar
.Lpi_space_done:
    cmp dword ptr [rbp + PI_LINE_START], 0
    je .Lpi_loop
    mov ecx, esi
    sub ecx, r10d
    add [rbp + PI_INDENT], ecx
    jmp .Lpi_loop
.Lpi_tab:
    cmp dword ptr [rbp + PI_LINE_START], 0
    je .Lpi_skip
    mov ecx, [rbp + PI_INDENT]
    add ecx, 8
    and ecx, -8
    mov [rbp + PI_INDENT], ecx
    jmp .Lpi_skip
.Lpi_formfeed:
    cmp dword ptr [rbp + PI_LINE_START], 0
    je .Lpi_skip
    mov dword ptr [rbp + PI_INDENT], 0
.Lpi_skip:
    inc rsi
    jmp .Lpi_loop

.Lpi_comment:
    inc rsi
    mov rcx, r13
    sub rcx, rsi
    cmp rcx, 16
    jb .Lpi_comment_loop
    mov eax, 0x0a0a0a0a
    movd xmm0, eax
    pshufd xmm0, xmm0, 0
    mov eax, 0x0d0d0d0d
    movd xmm1, eax
    pshufd xmm1, xmm1, 0
.Lpi_comment_simd:
    movdqu xmm2, [r12 + rsi]
    movdqa xmm3, xmm2
    pcmpeqb xmm3, xmm0
    pcmpeqb xmm2, xmm1
    por xmm2, xmm3
    pmovmskb eax, xmm2
    test eax, eax
    jnz .Lpi_comment_loop
    add rsi, 16
    sub rcx, 16
    cmp rcx, 16
    jae .Lpi_comment_simd
.Lpi_comment_loop:
    cmp rsi, r13
    jae .Lpi_eof
    movzx eax, byte ptr [r12 + rsi]
    cmp eax, 10
    je .Lpi_newline
    cmp eax, 13
    je .Lpi_carriage
    inc rsi
    jmp .Lpi_comment_loop

.Lpi_carriage:
    inc rsi
    cmp rsi, r13
    jae .Lpi_line_increment
    cmp byte ptr [r12 + rsi], 10
    jne .Lpi_line_increment
.Lpi_newline:
    inc rsi
.Lpi_line_increment:
    inc r9d
    cmp dword ptr [rbp + PI_BRACKETS], 0
    jne .Lpi_loop
    mov dword ptr [rbp + PI_INDENT], 0
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    mov dword ptr [rbp + PI_LINE_START], 1
    mov dword ptr [rbp + PI_STMT_START], 1
    jmp .Lpi_loop

.Lpi_backslash:
    lea rcx, [rsi + 1]
    cmp rcx, r13
    jae .Lpi_argument
    movzx eax, byte ptr [r12 + rcx]
    cmp eax, 10
    je .Lpi_continuation
    cmp eax, 13
    jne .Lpi_argument
    inc rcx
    cmp rcx, r13
    jae .Lpi_continuation_no_lf
    cmp byte ptr [r12 + rcx], 10
    je .Lpi_continuation
    jmp .Lpi_continuation_no_lf
.Lpi_continuation:
    inc rcx
.Lpi_continuation_no_lf:
    mov rsi, rcx
    inc r9d
    jmp .Lpi_loop

.Lpi_open:
    inc dword ptr [rbp + PI_BRACKETS]
    jmp .Lpi_punctuation
.Lpi_close:
    mov ecx, [rbp + PI_BRACKETS]
    test ecx, ecx
    jz .Lpi_argument
    dec ecx
    mov [rbp + PI_BRACKETS], ecx
    jmp .Lpi_punctuation

.Lpi_word:
    mov r10, rsi                    /* r10 = word start */
.Lpi_word_loop:
    inc rsi
    cmp rsi, r13
    jae .Lpi_word_done
    movzx eax, byte ptr [r12 + rsi]
    mov ecx, eax
    or ecx, 32
    sub ecx, 97
    cmp ecx, 25
    jbe .Lpi_word_loop
    cmp eax, 95
    je .Lpi_word_loop
    lea ecx, [eax - 48]
    cmp ecx, 9
    jbe .Lpi_word_loop
    cmp eax, 128
    jae .Lpi_word_loop
.Lpi_word_done:
    mov edx, esi
    sub edx, r10d                   /* edx = word len */
    mov ecx, [rbp + PI_PENDING_KIND]
    cmp ecx, 4
    je .Lpi_after_async
    test ecx, ecx
    jnz .Lpi_declaration
    cmp dword ptr [rbp + PI_STMT_START], 0
    je .Lpi_mark
    mov dword ptr [rbp + PI_STMT_START], 0
    cmp edx, 3
    je .Lpi_def_keyword
    cmp edx, 5
    jne .Lpi_mark
    mov eax, [r12 + r10]
    cmp eax, 0x73616c63             /* "clas" */
    jne .Lpi_async_keyword
    cmp byte ptr [r12 + r10 + 4], 115 /* 's' */
    jne .Lpi_mark
    mov ecx, 1
    jmp .Lpi_pending
.Lpi_async_keyword:
    cmp eax, 0x6e797361             /* "asyn" */
    jne .Lpi_mark
    cmp byte ptr [r12 + r10 + 4], 99 /* 'c' */
    jne .Lpi_mark
    mov ecx, 4
    jmp .Lpi_pending
.Lpi_def_keyword:
    cmp byte ptr [r12 + r10], 100     /* 'd' */
    jne .Lpi_mark
    cmp byte ptr [r12 + r10 + 1], 101 /* 'e' */
    jne .Lpi_mark
    cmp byte ptr [r12 + r10 + 2], 102 /* 'f' */
    jne .Lpi_mark
    mov ecx, 2
.Lpi_pending:
    mov [rbp + PI_PENDING_KIND], ecx
    mov [rbp + PI_PENDING_START], r10d
    mov [rbp + PI_PENDING_LINE], r9d
    mov eax, [rbp + PI_INDENT]
    mov [rbp + PI_PENDING_INDENT], eax
    jmp .Lpi_mark
.Lpi_after_async:
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    cmp edx, 3
    jne .Lpi_mark
    cmp byte ptr [r12 + r10], 100
    jne .Lpi_mark
    cmp byte ptr [r12 + r10 + 1], 101
    jne .Lpi_mark
    cmp byte ptr [r12 + r10 + 2], 102
    jne .Lpi_mark
    mov dword ptr [rbp + PI_PENDING_KIND], 3
    jmp .Lpi_mark

.Lpi_declaration:
    cmp edi, [rbx + 24]
    jae .Lpi_nodes_full
    cmp r8d, [rbx + 40]
    jae .Lpi_scopes_full
    mov r11d, -1                    /* parent = NONE */
    test r8d, r8d
    jz .Lpi_parent_ready
    lea eax, [r8d - 1]
    mov r11d, [r15 + rax*8 + 4]
.Lpi_parent_ready:
    mov eax, edi
    shl rax, 5
    mov [r14 + rax], ecx            /* kind */
    mov [r14 + rax + 4], r10d       /* name_start */
    mov [r14 + rax + 8], esi        /* name_end */
    mov edx, [rbp + PI_PENDING_START]
    mov [r14 + rax + 12], edx       /* start_byte */
    mov [r14 + rax + 16], esi       /* end_byte */
    mov edx, [rbp + PI_PENDING_LINE]
    mov [r14 + rax + 20], edx       /* start_line */
    mov [r14 + rax + 24], r9d       /* end_line */
    mov [r14 + rax + 28], r11d      /* parent */
    mov edx, [rbp + PI_PENDING_INDENT]
    mov [r15 + r8*8], edx           /* scope.indent */
    mov [r15 + r8*8 + 4], edi       /* scope.declaration */
    inc r8d
    inc edi
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    jmp .Lpi_mark

.Lpi_string:
    mov dword ptr [rbp + PI_PENDING_KIND], 0
    mov dword ptr [rbp + PI_STMT_START], 0
    mov r10d, eax                   /* r10d = quote byte */
    mov edx, 1                      /* rdx = quote len (1 or 3) */
    lea rcx, [rsi + 2]
    cmp rcx, r13
    jae .Lpi_string_begin
    movzx eax, byte ptr [r12 + rsi + 1]
    cmp eax, r10d
    jne .Lpi_string_begin
    movzx eax, byte ptr [r12 + rsi + 2]
    cmp eax, r10d
    jne .Lpi_string_begin
    mov edx, 3
.Lpi_string_begin:
    add rsi, rdx
    /* Win64-safe volatile registers xmm0..xmm5 only. */
    mov eax, 0x5c5c5c5c             /* '\' */
    movd xmm3, eax
    pshufd xmm3, xmm3, 0
    imul eax, r10d, 0x01010101      /* quote */
    movd xmm4, eax
    pshufd xmm4, xmm4, 0
    mov eax, 0x0a0a0a0a             /* '\n' */
    movd xmm5, eax
    pshufd xmm5, xmm5, 0
.Lpi_string_loop:
    mov rcx, r13
    sub rcx, rsi
    cmp rcx, 16
    jb .Lpi_string_scalar
.Lpi_string_simd:
    movdqu xmm0, [r12 + rsi]
    pxor xmm1, xmm1
    pcmpeqb xmm1, xmm0              /* '\0' */
    movdqa xmm2, xmm0
    pcmpeqb xmm2, xmm3              /* '\' */
    por xmm1, xmm2
    movdqa xmm2, xmm0
    pcmpeqb xmm2, xmm4              /* quote */
    por xmm1, xmm2
    movdqa xmm2, xmm0
    pcmpeqb xmm2, xmm5              /* '\n' */
    por xmm1, xmm2
    mov eax, 0x0d0d0d0d             /* '\r' */
    movd xmm2, eax
    pshufd xmm2, xmm2, 0
    pcmpeqb xmm0, xmm2
    por xmm1, xmm0
    pmovmskb eax, xmm1
    test eax, eax
    jnz .Lpi_string_scalar
    add rsi, 16
    sub rcx, 16
    cmp rcx, 16
    jae .Lpi_string_simd
.Lpi_string_scalar:
    cmp rsi, r13
    jae .Lpi_argument
    movzx eax, byte ptr [r12 + rsi]
    test eax, eax
    jz .Lpi_argument
    cmp eax, 92
    je .Lpi_string_escape
    cmp eax, r10d
    je .Lpi_string_quote
    cmp eax, 10
    je .Lpi_string_newline
    cmp eax, 13
    je .Lpi_string_carriage
    inc rsi
    jmp .Lpi_string_scalar
.Lpi_string_quote:
    cmp edx, 1
    je .Lpi_string_end
    lea rcx, [rsi + 2]
    cmp rcx, r13
    jae .Lpi_string_step
    movzx eax, byte ptr [r12 + rsi + 1]
    cmp eax, r10d
    jne .Lpi_string_step
    movzx eax, byte ptr [r12 + rsi + 2]
    cmp eax, r10d
    je .Lpi_string_end
.Lpi_string_step:
    inc rsi
    jmp .Lpi_string_loop
.Lpi_string_end:
    add rsi, rdx
    jmp .Lpi_mark
.Lpi_string_escape:
    inc rsi
    cmp rsi, r13
    jae .Lpi_argument
    movzx eax, byte ptr [r12 + rsi]
    cmp eax, 10
    je .Lpi_string_escaped_newline
    cmp eax, 13
    je .Lpi_string_escaped_carriage
    inc rsi
    jmp .Lpi_string_loop
.Lpi_string_carriage:
    cmp edx, 3
    jne .Lpi_argument
.Lpi_string_escaped_carriage:
    inc rsi
    cmp rsi, r13
    jae .Lpi_string_line_increment
    cmp byte ptr [r12 + rsi], 10
    jne .Lpi_string_line_increment
    jmp .Lpi_string_escaped_newline
.Lpi_string_newline:
    cmp edx, 3
    jne .Lpi_argument
.Lpi_string_escaped_newline:
    inc rsi
.Lpi_string_line_increment:
    inc r9d
    jmp .Lpi_string_loop

.Lpi_eof:
    cmp dword ptr [rbp + PI_BRACKETS], 0
    jne .Lpi_argument
    test r8d, r8d
    jz .Lpi_success
.Lpi_finish_scopes:
    dec r8d
    mov eax, [r15 + r8*8 + 4]
    shl rax, 5
    mov ecx, [rbp + PI_LAST_END]
    mov [r14 + rax + 16], ecx
    mov ecx, [rbp + PI_LAST_LINE]
    mov [r14 + rax + 24], ecx
    test r8d, r8d
    jnz .Lpi_finish_scopes

.Lpi_success:
    xor eax, eax
    jmp .Lpi_finish
.Lpi_nodes_full:
    mov eax, 3
    jmp .Lpi_finish
.Lpi_scopes_full:
    mov eax, 4
    jmp .Lpi_finish
.Lpi_argument:
    mov eax, 2
    mov [rbx + 48], esi
.Lpi_finish:
    mov [rbx + 28], edi
    mov [rbx + 44], eax
    lea rsp, [rbp - 40]
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp
    ret
.Lpi_null:
    mov eax, 2
    ret

#if !defined(__APPLE__) && !defined(_WIN32)
.section .note.GNU-stack,"",@progbits
#endif
