use crate::parse::{
    ctx::ParseContext,
    error::{ParseError, Result},
    item::Item,
};
use starryparse::{Parser, Spanned};

#[derive(PartialEq, Eq, Debug)]
pub struct CodeModule {
    items: Vec<Spanned<Item>>,
}
impl CodeModule {
    pub fn parse_from_str(str: &str, ctx: &mut ParseContext) -> Result<Self> {
        Self::parse(&mut Parser::new(str), ctx)
    }

    pub fn parse(parser: &mut Parser<'_>, ctx: &mut ParseContext) -> Result<Self> {
        let mut items = Vec::new();

        let mut parsed_instructions = false;
        while let Some(item) = Item::parse(parser, ctx)? {
            match item.inner {
                Item::Arch(arch) => {
                    if parsed_instructions {
                        return Err(Spanned::new(ParseError::ArchAfterInstruction, item.span));
                    } else {
                        ctx.current_arch = arch;
                    }
                }
                Item::Instruction(_) => {
                    parsed_instructions = true;
                }
                _ => {}
            };
            items.push(item);
        }
        Ok(Self { items })
    }

    pub fn into_item_iter(self) -> impl Iterator<Item = Spanned<Item>> {
        self.items.into_iter()
    }

    pub fn iter_items_mut(&mut self) -> impl Iterator<Item = &mut Spanned<Item>> {
        self.items.iter_mut()
    }
}
