use crate::error::observe;
use cosmos_foundation::{CancellationToken, Result};

/// 同批索引域的临时连通关系。按组大小合并，路径深度不超过 log₂(n+1)。
pub(super) struct UnionFind<'w> {
    parent: &'w mut [u64],
    size: &'w mut [u64],
}

impl<'w> UnionFind<'w> {
    pub(super) fn new(
        parent: &'w mut [u64],
        size: &'w mut [u64],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        for (i, (parent, size)) in parent.iter_mut().zip(size.iter_mut()).enumerate() {
            observe(cancel)?;
            *parent = i as u64;
            *size = 1;
        }
        Ok(Self { parent, size })
    }

    pub(super) fn root(&self, mut index: usize) -> usize {
        while self.parent[index] as usize != index {
            index = self.parent[index] as usize;
        }
        index
    }

    pub(super) fn join(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            core::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a as u64;
        self.size[a] += self.size[b];
    }
}
