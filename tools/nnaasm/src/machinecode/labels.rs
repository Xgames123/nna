use std::collections::HashMap;

use starryparse::Spanned;

use crate::{
    machinecode::{
        error::MachineCodeError,
        memory::{alloc_bank, Bank},
    },
    parse::{utils::AsSpanned, value::RefType},
};

pub struct LabelRef {
    pub ty: RefType,
    pub label: Box<str>,
    pub addr: u8,
    pub bank: u8,
}

pub fn resolve_labels(
    mem: &mut Vec<Bank>,
    labels: HashMap<Box<str>, u8>,
    mut label_refs: Vec<Spanned<LabelRef>>,
) -> Result<(), Spanned<MachineCodeError>> {
    for lref in label_refs.drain(..) {
        let bank = lref.inner.bank;
        let bank = alloc_bank(mem, bank);
        let addr = lref.inner.addr;

        // |= with the output because it could be a ref on the end of an instruction.
        // cases:
        // output[addr] = 0x00 => or is fine because or(0,0) = 0 and or(0,1)=1
        // output[addr] = 0x30 => or is fine because bits are masked
        bank[addr as usize] |= resolve_label(
            &labels,
            (lref.inner.label, lref.inner.ty).spanned(lref.span),
        )?;
    }

    Ok(())
}

pub fn resolve_label(
    labels: &HashMap<Box<str>, u8>,
    label: Spanned<(Box<str>, RefType)>,
) -> Result<u8, Spanned<MachineCodeError>> {
    let resolved_label_addr = labels.get(&label.inner.0).ok_or_else(|| {
        Spanned::new(MachineCodeError::LabelNotDefined(label.inner.0), label.span)
    })?;

    Ok(label.inner.1.mask_low(*resolved_label_addr))
}
