//! 复用有理工作区，动态大小按真实规范幅值规划。
use super::{Arena, Binary, Id, Kind};
use cosmos_foundation::Result;
use cosmos_intersection::{RationalInputLimbs, check_rational_input};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, NaturalCapacity, RationalRef,
    field_integer, rational_arithmetic_capacity, rational_sqrt_capacity,
};
use crate::error::{capacity_error, rejected};
use core::cmp::Ordering;

impl Arena<'_, '_> {
    pub(super) fn rational_binary(&mut self, op: Binary, a: Id, b: Id) -> Result<Id> {
        let a = self.rational_parts(a)?;
        let b = self.rational_parts(b)?;
        let ledger = self.ledger;
        let cancel = self.cancel;
        let mut validation = super::super::work::Work::new(ledger)?;
        let width = a.numerator.len().max(a.denominator.len()).max(b.numerator.len()).max(b.denominator.len()).max(1).checked_add(1).ok_or_else(capacity_error)?;
        let mut fixed = [0; 128];
        let count = width.checked_mul(12).ok_or_else(capacity_error)?;
        let scratch = if count <= fixed.len() { &mut fixed[..count] }
            else {
                for _ in 0..count { validation.push(0, cancel)?; }
                validation.slice_mut()
            };
        let x = reference(a, scratch, width, cancel)?;
        let y = reference(b, scratch, width, cancel)?;
        let cap = rational_arithmetic_capacity(&x, &y)?;
        let [out, work] = [cap.result_capacity().limb_capacity(), cap.workspace_capacity().limb_capacity()];
        let count = FieldStorage::<1>::words([out], work)?;
        let mut fixed = [0; 128];
        let mut dynamic = None;
        let room = if count <= fixed.len() { &mut fixed[..count] }
            else {
                dynamic.insert(super::super::super::buffer::filled(ledger, count, 0, cancel)?).as_mut_slice()
            };
        let FieldStorage { slots: [slot], mut arithmetic } = FieldStorage::from_buffer(room, [out], work)?;
        let mut math = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let value = match op {
            Binary::Add => math.add(&x, &y, slot)?,
            Binary::Sub => math.sub(&x, &y, slot)?,
            Binary::Mul => math.mul(&x, &y, slot)?,
        };
        self.rational(parts(&value))
    }

    pub(super) fn rational_sqrt(&mut self, a: Id) -> Result<Option<Id>> {
        let input = self.rational_parts(a)?;
        let width = input.numerator.len().max(input.denominator.len()).max(1).checked_add(1).ok_or_else(capacity_error)?;
        let count = width.checked_mul(12).ok_or_else(capacity_error)?;
        let (ledger, cancel) = (self.ledger, self.cancel);
        let mut fixed = [0; 128];
        let mut dynamic = None;
        let scratch = if count <= fixed.len() { &mut fixed[..count] }
            else {
                dynamic.insert(super::super::super::buffer::filled(ledger, count, 0, cancel)?).as_mut_slice()
            };
        let source = reference(input, scratch, width, cancel)?;
        let cap = rational_sqrt_capacity(&source)?;
        let [out, work] = [cap.result_capacity().limb_capacity(), cap.workspace_capacity().limb_capacity()];
        let count = FieldStorage::<1>::words([out], work)?;
        let mut fixed = [0; 128];
        let mut dynamic = None;
        let room = if count <= fixed.len() { &mut fixed[..count] }
            else {
                dynamic.insert(super::super::super::buffer::filled(ledger, count, 0, cancel)?).as_mut_slice()
            };
        let FieldStorage { slots: [slot], mut arithmetic } = FieldStorage::from_buffer(room, [out], work)?;
        let mut math = FieldArithmetic { workspace: &mut arithmetic, cancel };
        math.sqrt(&source, slot)?.map(|value| self.rational(parts(&value))).transpose()
    }

    pub(super) fn rational_parts(&self, id: Id) -> Result<RationalInputLimbs<'_>> {
        let Kind::Rational { start, length } = self.node(id).kind else { return Err(rejected()); };
        read_parts(self.words.slice(), start, length)
    }
}

pub(in crate::algebraic::general::metric) fn read_parts(words: &[u32], start: u32, length: u32) -> Result<RationalInputLimbs<'_>> {
    let [sign, n, d, parts @ ..] = words.get(start as usize..).and_then(|tail| tail.get(..length as usize))
        .ok_or_else(rejected)? else { return Err(rejected()); };
    let sign = match sign { 0 => IntegerSign::Zero, 1 => IntegerSign::Positive, 2 => IntegerSign::Negative, _ => return Err(rejected()) };
    let (numerator, denominator) = parts.split_at_checked(*n as usize).ok_or_else(rejected)?;
    crate::error::require(denominator.len() == *d as usize)?;
    Ok(RationalInputLimbs { sign, numerator, denominator })
}

pub(super) fn order(sign: IntegerSign) -> Ordering {
    match sign { IntegerSign::Negative => Ordering::Less, IntegerSign::Zero => Ordering::Equal, IntegerSign::Positive => Ordering::Greater }
}

fn reference<'a>(
    value: RationalInputLimbs<'a>, scratch: &mut [u32], width: usize, cancel: cosmos_foundation::CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    if value.denominator == [1] { return field_integer(value.sign, value.numerator, cancel); }
    let bits = (width as u64).checked_mul(32).ok_or_else(capacity_error)?;
    let cap = NaturalCapacity::for_max_bits(bits)?;
    check_rational_input(value, scratch, &cap, &cap, cancel)
}

fn parts<'a>(value: &'a RationalRef<'_, '_>) -> RationalInputLimbs<'a> {
    RationalInputLimbs { sign: value.numerator().sign(), numerator: value.numerator().magnitude().limbs(),
        denominator: value.denominator().limbs() }
}
