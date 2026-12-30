import Proofs

-- EP-01. The four operands are arbitrary signed contributions on a common scale.
-- This file fixes the exact type independently of the implementation.
example : ∀ d0 d1 d2 d3 : Int,
    (d1 - d0 = (d2 - d0) + (d3 - d2) + (d1 - d3)) ∧
    (d3 - d0 = (d2 - d0) + (d3 - d2)) ∧
    ((d1 - d0) - (d3 - d0) = d1 - d3) :=
  EP01.reconcile

#check EP01.reconcile
#print axioms EP01.reconcile
