pub type Bank = [u8; 256];

pub fn alloc_bank(mem: &mut Vec<Bank>, bank: u8) -> &mut Bank {
    mem.extend((mem.len()..=bank as usize).map(|_| [0; 256]));
    //SAFETY: just extended above
    unsafe { mem.get_unchecked_mut(bank as usize) }
}

#[cfg(test)]
mod test {

    #[test]
    fn alloc_bank() {
        let mut mem = Vec::new();
        assert_eq!(super::alloc_bank(&mut mem, 0), &[0; 256]);
        assert_eq!(mem, vec![[0; 256]]);

        assert_eq!(super::alloc_bank(&mut mem, 3), &[0; 256]);
        assert_eq!(mem, vec![[0; 256], [0; 256], [0; 256], [0; 256]]);

        assert_eq!(super::alloc_bank(&mut mem, 3), &[0; 256]);
        assert_eq!(mem, vec![[0; 256], [0; 256], [0; 256], [0; 256]]);
    }
}
