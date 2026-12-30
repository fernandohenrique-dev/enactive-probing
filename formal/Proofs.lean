import Std

-- Each contrast is defined from its own two operands. No sign restrictions.
theorem EP01.reconcile (d0 d1 d2 d3 : Int) :
    (d1 - d0 = (d2 - d0) + (d3 - d2) + (d1 - d3)) ∧
    (d3 - d0 = (d2 - d0) + (d3 - d2)) ∧
    ((d1 - d0) - (d3 - d0) = d1 - d3) := by
  have chain (x y z : Int) : (y - x) + (z - y) = z - x := by
    rw [Int.add_comm, ← Int.add_sub_assoc, Int.sub_add_cancel]
  constructor
  · rw [chain d0 d2 d3, chain d0 d3 d1]
  constructor
  · exact (chain d0 d2 d3).symm
  · rw [← chain d0 d3 d1, Int.add_comm, Int.add_sub_cancel]
