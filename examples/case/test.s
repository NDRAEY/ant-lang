	.att_syntax
	.file	"test"
	.text
	.globl	print_direction
	.prefalign	4, .Lfunc_end0, nop
	.type	print_direction,@function
print_direction:
	.cfi_startproc
	pushq	%rax
	.cfi_def_cfa_offset 16
	movb	%dil, %al
	movb	%al, 7(%rsp)
	movb	7(%rsp), %al
	movb	%al, 6(%rsp)
	movq	value@GOTPCREL(%rip), %rcx
	cmpb	(%rcx), %al
	je	.LBB0_2
	jmp	.LBB0_3
.LBB0_1:
	popq	%rax
	.cfi_def_cfa_offset 8
	retq
.LBB0_2:
	.cfi_def_cfa_offset 16
	movq	string@GOTPCREL(%rip), %rsi
	movl	$6, %edi
	callq	println.2@PLT
	jmp	.LBB0_1
.LBB0_3:
	movb	6(%rsp), %al
	movq	value.5@GOTPCREL(%rip), %rcx
	cmpb	(%rcx), %al
	jne	.LBB0_5
	movq	string.8@GOTPCREL(%rip), %rsi
	movl	$6, %edi
	callq	println.2@PLT
	jmp	.LBB0_1
.LBB0_5:
	movq	string.9@GOTPCREL(%rip), %rsi
	movl	$36, %edi
	callq	println.2@PLT
	jmp	.LBB0_1
.Lfunc_end0:
	.size	print_direction, .Lfunc_end0-print_direction
	.cfi_endproc

	.globl	main
	.prefalign	4, .Lfunc_end1, nop
	.type	main,@function
main:
	.cfi_startproc
	pushq	%rax
	.cfi_def_cfa_offset 16
	movq	value@GOTPCREL(%rip), %rax
	movzbl	(%rax), %edi
	callq	print_direction@PLT
	movq	value.5@GOTPCREL(%rip), %rax
	movzbl	(%rax), %edi
	callq	print_direction@PLT
	movq	value.6@GOTPCREL(%rip), %rax
	movzbl	(%rax), %edi
	callq	print_direction@PLT
	movq	value.7@GOTPCREL(%rip), %rax
	movzbl	(%rax), %edi
	callq	print_direction@PLT
	popq	%rax
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end1:
	.size	main, .Lfunc_end1-main
	.cfi_endproc

	.globl	print.1
	.prefalign	4, .Lfunc_end2, nop
	.type	print.1,@function
print.1:
	.cfi_startproc
	subq	$24, %rsp
	.cfi_def_cfa_offset 32
	movq	%rdi, 8(%rsp)
	movq	%rsi, 16(%rsp)
	movq	16(%rsp), %rdi
	callq	print@PLT
	addq	$24, %rsp
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end2:
	.size	print.1, .Lfunc_end2-print.1
	.cfi_endproc

	.globl	println.2
	.prefalign	4, .Lfunc_end3, nop
	.type	println.2,@function
println.2:
	.cfi_startproc
	subq	$24, %rsp
	.cfi_def_cfa_offset 32
	movq	%rdi, 8(%rsp)
	movq	%rsi, 16(%rsp)
	movq	16(%rsp), %rdi
	callq	println@PLT
	addq	$24, %rsp
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end3:
	.size	println.2, .Lfunc_end3-println.2
	.cfi_endproc

	.globl	eprint.3
	.prefalign	4, .Lfunc_end4, nop
	.type	eprint.3,@function
eprint.3:
	.cfi_startproc
	subq	$24, %rsp
	.cfi_def_cfa_offset 32
	movq	%rdi, 8(%rsp)
	movq	%rsi, 16(%rsp)
	movq	16(%rsp), %rdi
	callq	eprint@PLT
	addq	$24, %rsp
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end4:
	.size	eprint.3, .Lfunc_end4-eprint.3
	.cfi_endproc

	.globl	eprintln.4
	.prefalign	4, .Lfunc_end5, nop
	.type	eprintln.4,@function
eprintln.4:
	.cfi_startproc
	subq	$24, %rsp
	.cfi_def_cfa_offset 32
	movq	%rdi, 8(%rsp)
	movq	%rsi, 16(%rsp)
	movq	16(%rsp), %rdi
	callq	eprintln@PLT
	addq	$24, %rsp
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end5:
	.size	eprintln.4, .Lfunc_end5-eprintln.4
	.cfi_endproc

	.globl	print_empty_ln
	.prefalign	4, .Lfunc_end6, nop
	.type	print_empty_ln,@function
print_empty_ln:
	.cfi_startproc
	pushq	%rax
	.cfi_def_cfa_offset 16
	movq	string.10@GOTPCREL(%rip), %rsi
	xorl	%eax, %eax
	movl	%eax, %edi
	callq	println.2@PLT
	popq	%rax
	.cfi_def_cfa_offset 8
	retq
.Lfunc_end6:
	.size	print_empty_ln, .Lfunc_end6-print_empty_ln
	.cfi_endproc

	.type	value,@object
	.section	.rodata,"a",@progbits
	.globl	value
value:
	.byte	0
	.size	value, 1

	.type	value.5,@object
	.globl	value.5
value.5:
	.byte	1
	.size	value.5, 1

	.type	value.6,@object
	.globl	value.6
value.6:
	.byte	2
	.size	value.6, 1

	.type	value.7,@object
	.globl	value.7
value.7:
	.byte	3
	.size	value.7, 1

	.type	string,@object
	.globl	string
string:
	.asciz	"North!"
	.size	string, 7

	.type	string.8,@object
	.globl	string.8
string.8:
	.asciz	"South!"
	.size	string.8, 7

	.type	string.9,@object
	.globl	string.9
	.p2align	4, 0x0
string.9:
	.asciz	"Somewhere that is not North or South"
	.size	string.9, 37

	.type	string.10,@object
	.globl	string.10
string.10:
	.zero	1
	.size	string.10, 1

	.section	".note.GNU-stack","",@progbits
