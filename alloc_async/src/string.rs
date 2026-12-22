use crate::budget::{Budget, OverBudget};
use crate::meter::Meter;
use std::fmt;
use std::ops::Deref;

const FLOOR: usize = 8;

/// A `String` whose capacity is charged to a [`Budget`].
pub struct AString {
    s: String,
    meter: Meter, // last: drops after `s`
}

impl AString {
    /// Charge the process-wide budget (see [`crate::global`]).
    pub fn new() -> Self {
        Self::new_in(crate::global())
    }

    /// Charge a specific budget.
    pub fn new_in(budget: &'static Budget) -> Self {
        AString { s: String::new(), meter: Meter::new(budget) }
    }

    pub fn capacity(&self) -> usize {
        self.s.capacity()
    }

    fn commit(&mut self, new_cap: usize) {
        self.s.reserve_exact(new_cap - self.s.len());
        self.meter.settle(self.s.capacity());
    }

    async fn grow_to(&mut self, min_cap: usize) -> Result<(), OverBudget> {
        if min_cap <= self.s.capacity() {
            return Ok(());
        }
        let cap = self.meter.grow(self.s.capacity(), min_cap, 1, FLOOR).await?;
        self.commit(cap);
        Ok(())
    }

    /// Make room for `additional` more bytes (exactly).
    pub async fn reserve(&mut self, additional: usize) -> Result<(), OverBudget> {
        let need = self.s.len().saturating_add(additional);
        if need <= self.s.capacity() {
            return Ok(());
        }
        self.meter.grow_exact(self.s.capacity(), need, 1).await?;
        self.commit(need);
        Ok(())
    }

    pub async fn push_str(&mut self, t: &str) -> Result<(), OverBudget> {
        self.grow_to(self.s.len() + t.len()).await?;
        self.s.push_str(t);
        Ok(())
    }

    pub async fn push(&mut self, c: char) -> Result<(), OverBudget<char>> {
        if self.grow_to(self.s.len() + c.len_utf8()).await.is_err() {
            return Err(OverBudget(c));
        }
        self.s.push(c);
        Ok(())
    }

    /// Never suspends.
    pub fn try_push_str(&mut self, t: &str) -> Result<(), OverBudget> {
        let min = self.s.len() + t.len();
        if min > self.s.capacity() {
            let cap = self.meter.try_grow(self.s.capacity(), min, 1, FLOOR)?;
            self.commit(cap);
        }
        self.s.push_str(t);
        Ok(())
    }

    // Synchronous.

    pub fn pop(&mut self) -> Option<char> {
        self.s.pop()
    }
    pub fn truncate(&mut self, len: usize) {
        self.s.truncate(len)
    }
    pub fn clear(&mut self) {
        self.s.clear()
    }
    pub fn as_str(&self) -> &str {
        &self.s
    }
    /// Give unused capacity back to the budget (waking waiters).
    pub fn shrink_to_fit(&mut self) {
        self.s.shrink_to_fit();
        self.meter.settle(self.s.capacity());
    }
}

impl Deref for AString {
    type Target = str;
    fn deref(&self) -> &str {
        &self.s
    }
}
impl fmt::Display for AString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.s)
    }
}
impl fmt::Debug for AString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.s, f)
    }
}
