use super::RadicalWorkspace;
use crate::{FieldArithmetic,field_arithmetic::sign};
use cosmos_foundation::{Error,ErrorCode,Result};
use core::cmp::Ordering;

impl RadicalWorkspace<'_, '_, '_> {
    /// @brief 在至多一源根的底域判定实际商是否有理。成功行只有有理常数项。
    /// @pre 除数真实非零。允许源根恰为有理平方。
    /// @complexity 固定个有理运算及一次精确平方检验，保守 O(L³) 位时间与 O(L) 幅值。
    pub fn rational_quotient(&mut self,n:usize,d:usize) -> Result<Option<usize>> {
        self.require_row(n)?;
        self.require_row(d)?;
        if self.roots.len()>1 || self.sign(d)?==Ordering::Equal {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        if self.roots.is_empty() { return self.div_rational(n,d).map(Some); }
        let output = self.reserve()?;
        let [root,m1,m2,t1,t2,result, ..] = &mut self.storage.slots;
        let mut ops = FieldArithmetic { workspace:&mut self.storage.arithmetic,cancel:self.cancel };
        let [a,b,c,e] = [
            self.table.get(n,self.cancel)?,self.table.get(n+1,self.cancel)?,
            self.table.get(d,self.cancel)?,self.table.get(d+1,self.cancel)?,
        ];
        let q = if let Some(s) = ops.sqrt(self.roots[0],root.reborrow())? {
            let bs = ops.mul(&b,&s,m1.reborrow())?;
            let es = ops.mul(&e,&s,m2.reborrow())?;
            let u = ops.add(&a,&bs,t1.reborrow())?;
            let v = ops.add(&c,&es,t2.reborrow())?;
            ops.div(&u,&v,result.reborrow())?
        } else {
            let lhs = ops.mul(&a,&e,m1.reborrow())?;
            let rhs = ops.mul(&b,&c,m2.reborrow())?;
            let det = ops.sub(&lhs,&rhs,t1.reborrow())?;
            if sign(&det)!=Ordering::Equal { return Ok(None); }
            if sign(&c)==Ordering::Equal {
                ops.div(&b,&e,result.reborrow())?
            } else {
                ops.div(&a,&c,result.reborrow())?
            }
        };
        self.table.set(output,&q,self.cancel)?;
        Ok(Some(output))
    }

    /// @brief 在当前底域上开一个已知有理常数的非负有理平方根。
    pub fn sqrt_rational_row(&mut self,row:usize) -> Result<Option<usize>> {
        self.require_row(row)?;
        for mask in 1..self.width() {
            if sign(&self.table.get(row+mask,self.cancel)?)!=Ordering::Equal {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
        }
        let out = self.reserve()?;
        let [slot,..] = &mut self.storage.slots;
        let mut ops = FieldArithmetic { workspace:&mut self.storage.arithmetic,cancel:self.cancel };
        let value = self.table.get(row,self.cancel)?;
        let Some(root) = ops.sqrt(&value,slot.reborrow())? else { return Ok(None); };
        self.table.set(out,&root,self.cancel)?;
        Ok(Some(out))
    }
}
