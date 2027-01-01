//! `docs/reference/extensible-data/casts/index.md`, *Rules for the group*: the boxes hold two
//! types.

use cgp::prelude::*;

use cgp::core::field::impls::CanUpcast;

#[derive(CgpData)]
pub enum KeyExpr {
    Key(char),
    Not(Box<KeyExpr>),
}

#[derive(CgpData)]
pub enum Expr {
    Key(char),
    Not(Box<Expr>),
    Click(u16),
}

pub fn widen(expr: KeyExpr) -> Expr {
    expr.upcast(PhantomData::<Expr>)
}

fn main() {}
