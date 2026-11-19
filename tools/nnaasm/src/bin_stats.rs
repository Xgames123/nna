use std::range::Range;

use crate::machinecode::memory::Bank;

pub fn calc_mem_usage(data: &Vec<Bank>, mem_size: u16) -> Vec<Range<usize>> {
    let mut banks = Vec::new();
    let mut lefover_size = mem_size as usize;

    for bank in data {
        let bank_size = if lefover_size < size_of::<Bank>() {
            let bank_size = size_of::<Bank>() - lefover_size;
            lefover_size = 0;
            bank_size
        } else {
            lefover_size -= size_of::<Bank>();
            size_of::<Bank>()
        };

        banks.push(calc_bank_usage(bank, bank_size));
    }
    banks
}

fn calc_bank_usage(bank: &Bank, usable_size: usize) -> Range<usize> {
    let mut zero_bytes = 0;
    for byte in &bank[..usable_size] {
        if *byte != 0 {
            zero_bytes = 0;
            continue;
        }
        zero_bytes += 1;
    }
    ((usable_size - zero_bytes)..usable_size).into()
}
