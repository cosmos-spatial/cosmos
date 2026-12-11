use crate::{NONE, capacity, invariant};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// Quad-edge 的旋转槽为 0、1、2、3。0 和 2 是原图有向边，另两槽属于对偶。
/// 活槽只存同一 arena 的索引。删除双向解绑之后才可回收，调用者不得保有已删句柄。
pub(super) struct Arena<'l> {
    slots: BudgetedScratch<'l, Quad>,
    free: u32,
    pub live: usize,
    pub created: u64,
    pub removed: u64,
}

#[derive(Clone, Copy)]
struct Quad {
    next: [u32; 4],
    origin: [u32; 2],
    source: u32,
    source_side: u32,
}

impl<'l> Arena<'l> {
    pub fn new(ledger: &'l ResourceLedger, vertices: usize) -> Result<Self> {
        let limit = Self::capacity_for(vertices)?;
        let slots = BudgetedScratch::try_allocate(ledger, limit)?;
        Ok(Self { slots, free: NONE, live: 0, created: 0, removed: 0 })
    }

    pub fn capacity_for(vertices: usize) -> Result<usize> {
        vertices.checked_mul(3).filter(|&limit| limit <= (u32::MAX / 4) as usize).ok_or_else(capacity)
    }

    pub fn slots(&self) -> usize { self.slots.as_slice().len() }
    pub fn active(&self, slot: usize) -> bool { self.slots.as_slice()[slot].origin[0] != NONE }
    pub fn edge(slot: usize) -> u32 { (slot as u32) << 2 }
    pub const fn slot(edge: u32) -> usize { (edge >> 2) as usize }
    pub const fn sym(edge: u32) -> u32 { edge ^ 2 }
    const fn rot(edge: u32) -> u32 { (edge & !3) | ((edge + 1) & 3) }
    const fn invrot(edge: u32) -> u32 { (edge & !3) | ((edge + 3) & 3) }
    pub fn onext(&self, edge: u32) -> u32 { self.slots.as_slice()[Self::slot(edge)].next[(edge & 3) as usize] }
    pub fn oprev(&self, edge: u32) -> u32 { Self::rot(self.onext(Self::rot(edge))) }
    pub fn lnext(&self, edge: u32) -> u32 { Self::rot(self.onext(Self::invrot(edge))) }
    pub fn org(&self, edge: u32) -> u32 { self.slots.as_slice()[Self::slot(edge)].origin[((edge >> 1) & 1) as usize] }
    pub fn dst(&self, edge: u32) -> u32 { self.org(Self::sym(edge)) }
    pub fn constraint(&self, edge: u32) -> (u32, bool) {
        let quad = self.slots.as_slice()[Self::slot(edge)];
        (quad.source, quad.source != NONE && quad.source_side == edge)
    }

    pub fn set_constraint(&mut self, edge: u32, source: u32) {
        let quad = &mut self.slots.as_mut_slice()[Self::slot(edge)];
        quad.source = source;
        quad.source_side = edge;
    }

    pub fn make(&mut self, a: u32, b: u32) -> Result<u32> {
        let fresh = self.free == NONE;
        let edge = if fresh { Self::edge(self.slots()) } else { self.free };
        let quad = Quad { next: [edge, edge + 3, edge + 2, edge + 1], origin: [a, b], source: NONE, source_side: NONE };
        if fresh {
            self.slots.push(quad)?;
        } else {
            self.free = self.onext(edge);
            self.slots.as_mut_slice()[Self::slot(edge)] = quad;
        }
        self.live += 1;
        self.created += 1;
        Ok(edge)
    }

    fn set_next(&mut self, edge: u32, next: u32) {
        self.slots.as_mut_slice()[Self::slot(edge)].next[(edge & 3) as usize] = next;
    }

    /// 同时连接原图出边环与对偶环，保留两者一致的置换。
    pub fn splice(&mut self, a: u32, b: u32) {
        let [an, bn] = [self.onext(a), self.onext(b)];
        let [alpha, beta] = [Self::rot(an), Self::rot(bn)];
        let [alpha_next, beta_next] = [self.onext(alpha), self.onext(beta)];
        self.set_next(a, bn);
        self.set_next(b, an);
        self.set_next(alpha, beta_next);
        self.set_next(beta, alpha_next);
    }

    pub fn connect(&mut self, a: u32, b: u32) -> Result<u32> {
        let edge = self.make(self.dst(a), self.org(b))?;
        self.splice(edge, self.lnext(a));
        self.splice(Self::sym(edge), b);
        Ok(edge)
    }

    pub fn remove(&mut self, edge: u32) -> Result<()> {
        let slot = Self::slot(edge);
        if !self.active(slot) { return Err(invariant()); }
        let opposite = Self::sym(edge);
        self.splice(edge, self.oprev(edge));
        self.splice(opposite, self.oprev(opposite));
        self.slots.as_mut_slice()[slot].origin[0] = NONE;
        self.set_next(Self::edge(slot), self.free);
        self.free = Self::edge(slot);
        self.live -= 1;
        self.removed += 1;
        Ok(())
    }

    /// 在严格凸的两三角形上翻边，槽号不变；只改动两旧端点和两新端点的出边入口。
    pub fn flip(&mut self, edge: u32, anchor: &mut [u32]) -> [u32; 4] {
        let opposite = Self::sym(edge);
        let [a, b] = [self.oprev(edge), self.oprev(opposite)];
        let [old_a, old_b] = [self.org(edge), self.org(opposite)];
        let [new_a, new_b] = [self.dst(a), self.dst(b)];
        self.splice(edge, a);
        self.splice(opposite, b);
        self.splice(edge, self.lnext(a));
        self.splice(opposite, self.lnext(b));
        let origin = if edge & 2 == 0 { [new_a, new_b] } else { [new_b, new_a] };
        self.slots.as_mut_slice()[Self::slot(edge)].origin = origin;
        anchor[old_a as usize] = a;
        anchor[old_b as usize] = b;
        anchor[new_a as usize] = edge;
        anchor[new_b as usize] = opposite;
        let [a, b] = [self.lnext(edge), self.lnext(opposite)];
        [a, self.lnext(a), b, self.lnext(b)]
    }
}
