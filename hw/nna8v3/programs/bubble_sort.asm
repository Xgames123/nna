; for nna8v3 design 2
; copies an array to ram and sorts it using bubble sort

.arch "nna8v3"
.org 0x00

lih 0x0
lil 0x1
mov r1 r0 ; r1 = src bank

lih 0x8
lil 0x0
mov r2 r0 ; r2 = dest bank

lih 0x0 ; r0 = 0x00
mov r3 r0 ; r3 = rw ptr
copy:
mdb r1 ; db = src bank
mrd r0 r3 ; read the initial array len
mdb r2 ; db = dest bank (ram)
mwr r0 r3 ; write initial array len

inc r3 1

lil &initial_array_len.low
lih &initial_array_len.high
mrd r0 r0

inc r0 1 ; get len of array we have already copied (skip over the initial_array_len memory)

eq r3 r0
$jrn copy ; jump if rw ptr != array_len+1

; yay array has been copied and db is left on ram
; bubble sort time
bubble_sort:

; start at the second element
lil (&array+1).low ; fancy syntax (todo: implement)
lih (&array+1).high
mov r3 r0 ; r3 = cur_cel_ptr

lih 0x0 ; r0 = is_sorted
lil 0x1 ; is_sorted = true

bubble_sort_inner:
; r3 = cur_cel_ptr
mov r1, r0 ; save r0 in r1 r1=r0save
lil &array.low
lih &array.high
mov r2 r0

lil &array_len.low
lih &array_len.high
cal r0 r2 add ; r0 = array_end_ptr

eq r0 r3 ; array_end_ptr == cur_cel_ptr
$jrs bubble_sort_inner_done ; break 
clf

mov r0, r1 ; restore r0

mrd r1 r3 ; r1 = cur_val
dec r3 1
mrd r2 r3 ; r2 = prev_val

gt r1 r2 ; cur_val > prev_val
$jrn swap ; if !(cur_val > prev_val) => swap elements

inc r3 2 ; go to the next cel (2 because r3 == prev_cel)
clf
&jrn bubble_sort_inner

swap:
lil 0x0 ; is_sorted = false
; r3=prev_cel
mwr r1 r3 ; *prev_cel = cur_val
inc r3 1 ; r3 = cur_cel
mwr r2 r3 ; *cur_cel = prev_cal

inc r3 1 ; go to the next cel
clf
&jrn bubble_sort_inner 

bubble_sort_inner_done:
mov r1 r0
lil 0x0
lih 0x0
eq r0 r1 ; is_sorted == 0
$jrs bubble_sort

; the array is sorted

; busy wait and brk debugger
end:
brk
clf
$jrn end


.bank 0x01
initial_array_len: 0x0A
initial_array:
0x08
0x02
0x05
0x09
0x06
0x07
0x03
0x00
0x01

.bank 0x80  ; on chip ram
.org 0x00
array_len: 0x0
array: .space 10

.org 0x0F ; To make sure we don't go over the on board ram
