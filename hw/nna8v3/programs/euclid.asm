; for nna8v3 design 2
; calculates the gcd using euclid's algorithm
; arguments are passed in r1 and r2 and the answer gets written to ans

.arch "nna8v3"
.org 0x00

; set db to onboard ram
lih 0x8
mdb r0

; a: r1 = 56
lil r0 0x3
lih r0 0x8
mov r1 r0

; b: r2 = 16
lil r0 0x1
lih r0 0x0
mov r2 r0

; write a and b to a_orig & b_orig
lil &a_orig.low
lih &a_orig.high
mwr r1 r0 ; write a to a_orig
inc r0 ; next memory cel
mwr r2 r0 ; write b to b_orig

; start euclid
loop:
eq r1 r2
jrs end ; if a == b exit loop
gt r1 r2 ; a > b
$jrs a_greater

b_greater:
cal r2 r1 sub ; b -= a

clf
$jrn loop ; continue the loop

a_greater:
cal r1 r2 sub ; a -= b

clf
$jrn loop ; continue the loop

end:

; write the answer to memory
lil &ans.low
lih &ans.high
mwr r1 r0

; busy wait and break the debugger
brk
clf
$jrn end


.bank 0x80  ; on chip ram
.org 0x00
a_orig: 0x00
b_orig: 0x00
ans: 0x00

.org 0x0F ; To make sure we don't go over the on board ram
