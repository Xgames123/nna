pub mod error;
pub mod labels;
pub mod memory;
pub mod org;
mod org_builder;

use std::collections::HashMap;

use starryparse::{Span, Spanned};

use crate::{
    machinecode::{
        error::MachineCodeError,
        labels::{LabelRef, resolve_label, resolve_labels},
        memory::{Bank, alloc_bank},
        org_builder::OrgBuilder,
    },
    parse::{
        instruction::InstructionToken, item::Item, source_code::CodeModule, utils::AsSpanned,
        value::ValueToken8,
    },
};

fn check_reachable(end: Spanned<u8>, start: u8) -> Result<(), Spanned<MachineCodeError>> {
    //sat_sub here because we want this compiler directive to apply to the previous instruction instead
    //of the next
    if end.inner.saturating_sub(1) & 0xF0 != start & 0xF0 {
        Err(MachineCodeError::ReachableAssertionFailed.spanned(end.span))
    } else {
        Ok(())
    }
}

pub fn generate(source: CodeModule) -> Result<Vec<Bank>, Spanned<MachineCodeError>> {
    let mut mem = Vec::new();
    let mut label_refs = Vec::new();
    let mut reachable_checks = Vec::new();
    let mut labels = HashMap::new();

    let mut cur_bank_num = 0;
    let mut cur_bank = alloc_bank(&mut mem, 0);
    let mut orgs = Vec::new();
    let mut cur_org: Option<OrgBuilder> = None;

    /// Gets the org builder or returns an error if we aren't inside an org
    fn get_org_builder(
        org: &mut Option<OrgBuilder>,
        span: Span,
    ) -> Result<&mut OrgBuilder, Spanned<MachineCodeError>> {
        match org {
            Some(org) => return Ok(org),
            None => return Err(Spanned::new(MachineCodeError::NoOrg, span)),
        }
    }

    for item in source.into_item_iter() {
        match item.inner {
            Item::Instruction(InstructionToken::Full(byte)) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                org.extend_from_slice(&[byte]);
            }
            Item::Instruction(InstructionToken::LabelRef(instruct, label, ref_type)) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                label_refs.push(
                    LabelRef {
                        label,
                        bank: cur_bank_num,
                        addr: org.start_addr() + org.len() as u8,
                        ty: ref_type,
                    }
                    .spanned(item.span),
                );
                org.extend_from_slice(&[instruct]);
            }
            Item::Value(ValueToken8::Const(value)) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                org.extend_from_slice(&[value.0]);
            }
            Item::Value(ValueToken8::LabelRef(label, ref_type)) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                label_refs.push(
                    LabelRef {
                        label,
                        bank: cur_bank_num,
                        addr: org.start_addr() + org.len() as u8,
                        ty: ref_type,
                    }
                    .spanned(item.span),
                );
                org.extend_from_slice(&[0]);
            }
            Item::LabelDef(name) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                labels.insert(name, org.start_addr() + org.len() as u8);
            }
            Item::Org(addr) => {
                if let Some(org) = &mut cur_org {
                    orgs.push(org.write(&mut cur_bank, &orgs)?);
                }
                cur_org = Some(OrgBuilder::new(item.span, cur_bank_num, addr));
            }
            Item::Bank(addr) => {
                if let Some(org) = &mut cur_org {
                    orgs.push(org.write(&mut cur_bank, &orgs)?);
                }
                cur_org = None;
                cur_bank_num = addr;
                cur_bank = alloc_bank(&mut mem, addr);
            }
            Item::Reachable(start) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                let end = Spanned::new(org.start_addr().saturating_add(org.len() as u8), item.span);
                match start {
                    ValueToken8::Const(start) => check_reachable(end, start.0)?,
                    ValueToken8::LabelRef(label, ref_type) => {
                        reachable_checks.push((end, label, ref_type));
                    }
                }
            }
            Item::Bytes(bytes) => {
                let org = get_org_builder(&mut cur_org, item.span)?;
                org.extend_from_slice(&bytes);
            }
            Item::IncludeBytes(_) => {}
            Item::Arch(_) => {}
        }
    }
    //write last org
    if let Some(org) = &mut cur_org {
        org.write(&mut cur_bank, &orgs)?;
    }

    for (end, label, ref_type) in reachable_checks.drain(..) {
        let resolved = resolve_label(&labels, (label, ref_type).spanned(end.span))?;
        check_reachable(end, resolved)?;
    }

    resolve_labels(&mut mem, labels, label_refs)?;

    Ok(mem)
}
