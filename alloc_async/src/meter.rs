use crate::budget::{Budget, OverBudget};

/// Tracks how many bytes one container has charged to a [`Budget`], and
/// releases them when dropped. Declare it as the *last* field of a container
/// so the memory is freed before the budget hears about it.
pub(crate) struct Meter {
    budget: &'static Budget,
    charged: usize,
}

impl Meter {
    pub fn new(budget: &'static Budget) -> Self {
        Meter { budget, charged: 0 }
    }
    pub fn charged(&self) -> usize {
        self.charged
    }
    pub fn budget(&self) -> &'static Budget {
        &self.budget
    }

    /// Bring the charge in line with the memory really held.
    pub fn settle(&mut self, actual: usize) {
        if actual > self.charged {
            self.budget.force_acquire(actual - self.charged);
        } else {
            self.budget.release(self.charged - actual);
        }
        self.charged = actual;
    }

    /// Charge `n` bytes, suspending until they fit.
    pub async fn charge(&mut self, n: usize) -> Result<(), OverBudget> {
        self.budget.acquire(n).await?;
        self.charged += n;
        Ok(())
    }
    pub fn try_charge(&mut self, n: usize) -> Result<(), OverBudget> {
        self.budget.try_acquire(n)?;
        self.charged += n;
        Ok(())
    }
    pub fn refund(&mut self, n: usize) {
        let n = n.min(self.charged);
        self.charged -= n;
        self.budget.release(n);
    }

    fn want(cap: usize, min_cap: usize, floor: usize) -> usize {
        min_cap.max(cap.saturating_mul(2)).max(floor)
    }

    /// Charge for growing from `cap` to at least `min_cap` elements of `elem`
    /// bytes: the doubled size if it fits now, else just what is needed
    /// (suspending for it). Returns the capacity to allocate. No await
    /// follows the charge, so a cancelled call never leaks.
    pub async fn grow(&mut self, cap: usize, min_cap: usize, elem: usize, floor: usize) -> Result<usize, OverBudget> {
        let want = Self::want(cap, min_cap, floor);
        if self.try_charge((want - cap).saturating_mul(elem)).is_ok() {
            return Ok(want);
        }
        self.charge((min_cap - cap).saturating_mul(elem)).await?;
        Ok(min_cap)
    }

    pub fn try_grow(&mut self, cap: usize, min_cap: usize, elem: usize, floor: usize) -> Result<usize, OverBudget> {
        let want = Self::want(cap, min_cap, floor);
        if self.try_charge((want - cap).saturating_mul(elem)).is_ok() {
            return Ok(want);
        }
        self.try_charge((min_cap - cap).saturating_mul(elem))?;
        Ok(min_cap)
    }

    /// Charge for exactly `cap` -> `need` (no doubling).
    pub async fn grow_exact(&mut self, cap: usize, need: usize, elem: usize) -> Result<(), OverBudget> {
        self.charge((need - cap).saturating_mul(elem)).await
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.budget.release(std::mem::take(&mut self.charged));
    }
}
