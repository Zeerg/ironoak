/* Representative unified GAS / Clang / LLVM assembly corpus
 * covering AArch64, x86_64 (Intel & AT&T), ARM, RISC-V, GAS macros, and CPP. */

#include <asm/unistd.h>
#ifdef __APPLE__
#define ENTRY(name) _##name
#else
#define ENTRY(name) name
#endif
#define ALIGN_UP(x, a) \
    (((x) + ((a) - 1)) & ~((a) - 1))

# GAS directives, assignments, and macros
.file 1 "valid.S"
.equ BUF_SIZE, 1 << 8
.set MASK, (BUF_SIZE - 1) & 0xff
CONST_VAL = 42

.macro SAVE_PAIR r1, r2=x0
    stp \r1, \r2, [sp, #-16]!
.Ldone_\@:
.endm

/* AArch64 + NEON + Mach-O & ELF relocations */
.text
.p2align 2
.globl ENTRY(aarch64_demo)
ENTRY(aarch64_demo):
    stp x29, x30, [sp, #-192]!
    mov x29, sp
    adrp x0, sym@PAGE
    add x0, x0, sym@PAGEOFF
    adrp x1, :got:other
    ldr x1, [x1, #:got_lo12:other]
    add x2, x2, :lo12:sym
    ldr x3, [x1, x2, lsl #3]
    ldr w4, [x1, w2, uxtw #2]
    movk x9, #0x0804, lsl #16
    movi v0.16b, #0xff
    tbl v1.16b, {v16.16b, v17.16b}, v1.16b
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x4], #64
    ld1 {v0.b}[0], [x0]
    st1 {v0.4s - v3.4s}, [x0]
    fmov d0, #1.0
    cmp x0, #'a'
    b.hs 1f
1:
    subs x0, x0, #1; b.ne 1b
    ldp x29, x30, [sp], #192
    ret

/* x86_64 AT&T syntax + CFI + ELF PIC + AVX-512 */
.text
.p2align 4,,15
.globl att_demo
.type att_demo, @function
att_demo:
    .cfi_startproc
    pushq %rbp
    .cfi_def_cfa_offset 16
    .cfi_offset %rbp, -16
    movq %rsp, %rbp
    movl $0, -4(%rbp)
    movq (%rdi,%rsi,8), %rax # load qword
    leaq (,%rax,4), %rcx
    movq foo@GOTPCREL(%rip), %rdx
    call printf@PLT
    movq %fs:0x28, %r8
    movq %gs:8(%rip), %r9
    fstp %st(0)
    vaddps %zmm1, %zmm2, %zmm0{%k1}{z}
    call *%r11
    jmp *(%rax)
    jmp *table(,%rax,8)
    lock cmpxchgq %rsi, (%rdi)
    rep movsb
    rep; ret
    .cfi_endproc
    .size att_demo, .-att_demo

/* x86_64 Intel syntax */
.intel_syntax noprefix
.globl intel_demo
intel_demo:
    mov eax, dword ptr [rbx + rcx*4 + 16]
    movzx edx, byte ptr [r12 + rsi]
    mov rax, qword ptr fs:[0x28]
    lea rdi, [rip + .Lmsg]
    mov rax, offset flat:.Lmsg
    vaddps zmm0{k1}{z}, zmm1, dword ptr [rax]{1to16}
    jmp short .Lintel_done
.Lintel_done:
    ret

/* RISC-V */
.option norvc
.attribute arch, "rv64imafdc"
.globl rv_demo
rv_demo:
    addi sp, sp, -32
    sd ra, 24(sp)
    ld s0, 16(sp)
    lui a0, %hi(msg)
    addi a0, a0, %lo(msg)
    lw a1, %lo(val)(a0)
    auipc t0, %pcrel_hi(sym)
    addi t0, t0, %pcrel_lo(1b)
    fadd.d fa0, fa1, fa2
    fmv.w.x ft0, a0
    c.addi sp, -16
    ret

/* ARM32 / unified syntax */
.syntax unified
.arm
arm_demo:
    push {r0-r3, lr}
    ldmia r0!, {r1-r4}
    add r0, r1, r2, lsl r3
    ldr r0, =0x12345678
    pop {r0-r3, pc}

/* Read-only data and ELF section notes */
.if CONST_VAL == 42 && MASK != 0
.section .rodata.str1.1,"aMS",@progbits,1
.Lmsg:
    .asciz "hello\n"
    .byte 'x', 0x00
    .quad att_demo - aarch64_demo, 0
.else
    .zero 8
.endif

#if !defined(__APPLE__) && !defined(_WIN32)
.section .note.GNU-stack,"",@progbits
#endif
