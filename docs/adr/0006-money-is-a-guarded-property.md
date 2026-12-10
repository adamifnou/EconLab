# Money is a property guarded by an invariant, not a resource

Money is an ordinary whole-number property, such as `money`, on every entity type that can hold it. A payment changes two properties in one transaction: less for the payer, more for the payee. The module `fixed_money` registers an invariant that the kernel checks before every commit, so no transaction can change the total.

Making money a resource was rejected. It would mix money with physical goods, which SRS 2.3 keeps apart, and the kernel would let any module add or remove it as freely as bread. Reversing this choice later would change every module that pays.

## Consequences

- Physical checks cover goods, and the money module's own check covers money, so either can be used without the other.
- The kernel runs invariants without knowing what they mean, so a model without money pays nothing for it, and another monetary rule is another module.
- Money has no automatic flow totals such as `stock_flow`: what was paid is read from the property changes in events.
- With a fixed supply and no debt, an entity's equity is its money. Separate accounts for assets, debts and income come with the first debts, in Phase 3.
