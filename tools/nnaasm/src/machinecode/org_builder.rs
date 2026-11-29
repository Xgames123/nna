use starryparse::{Span, Spanned};

use crate::{
    machinecode::{error::MachineCodeError, memory::Bank, org::Org},
    parse::utils::AsSpanned,
};

pub struct OrgBuilder {
    span: Span,
    start_addr: u8,
    bank: u8,
    data: Vec<u8>,
}
impl OrgBuilder {
    pub fn new(span: Span, bank: u8, start_addr: u8) -> Self {
        Self {
            span,
            bank,
            start_addr,
            data: Vec::new(),
        }
    }
    pub fn bank(&self) -> u8 {
        self.bank
    }
    pub fn start_addr(&self) -> u8 {
        self.start_addr
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }

    pub fn write(
        &mut self,
        bin: &mut Bank,
        orgs: &[Spanned<Org>],
    ) -> Result<Spanned<Org>, Spanned<MachineCodeError>> {
        if self.start_addr as usize + self.data.len() >= bin.len() {
            return Err(Spanned::new(
                MachineCodeError::OrgOutOfBounds(self.data.len()),
                self.span.clone(),
            ));
        }

        let org = Org::new(self.start_addr, self.bank, self.data.len() as u8);

        for other_org in orgs {
            if other_org.bank() != self.bank {
                continue;
            }
            if other_org.overlap(org) {
                return Err(Spanned::new(
                    MachineCodeError::OrgOverlap(org, other_org.clone()),
                    self.span.clone(),
                ));
            }
        }

        for (i, nib) in self.data.iter().enumerate() {
            bin[org.start_addr() as usize + i] = *nib;
        }
        Ok(org.spanned(self.span))
    }
}
