# Smarter agents, still reliable

**Status:** needs-info
**Raised:** 2026-12-13, from the economist's review of whether EconLab is agent-based.

## The need

EconLab must be a **reliable** simulator and a **smarter** one. Both, not one at the cost of the other.

The economist's verdict was "partly, leaning yes". EconLab is built as an agent-based model: individual agents, local rules, real exchanges, chance, firms and people coming and going, aggregates that emerge. But today it runs a minimal, "zero-intelligence" version of one. Agents differ in what they hold, not in how they decide. Left as it is, EconLab can show that an economy runs, but not much about why it behaves as it does. That is the question people use agent-based models to answer.

## The weaknesses

| # | Weakness | Evidence |
|---|---|---|
| W1 | Agents of a type are copies: same starting values, same rule, same numbers. | `examples/growth-village.json`: 1,000 identical households, 10 identical bakeries. |
| W2 | The market is a central auctioneer that knows everything: every buyer reaches the cheapest seller first. Nobody searches, and nobody prefers a seller. | `crates/mechanisms/src/market.rs` sorts all sellers by price. |
| W3 | No memory and no expectations: prices react only to today's sales, and nobody forecasts. | `market.rs` price step; manifest marks `Information` absent; SRS 7.3 not built. |
| W4 | Households decide very little: fixed hours, no saving choice, one good, so nothing to substitute. | `subsistence.rs`; one good per model. |
| W5 | Rules (ticket 26) can only see an agent's own values, so they can't react to prices, neighbours or history. | ticket 26 scope. |

## What "smarter" means here

1. **Different agents (W1):** each agent can have its own starting values and its own behaviour settings.
2. **Limited information and search (W2):** a buyer sees only some sellers' prices, chosen at random, and buys from the best of those. The order in which buyers are served is random too. SRS 7.3 information views.
3. **Memory and expectations (W3):** firms plan prices and hiring from expected demand (moving averages, trends). Households base spending and saving on their income history. SRS 7.3 expectations.
4. **Real choices (W4):** households choose hours, saving and, once there are several goods, what to buy. SRS 7.4 needs, preferences, budgets, substitution.
5. **Rules that see more (W5):** rules can read information views, such as a local price or a moving average, not only the agent's own values.

## What "reliable" means here, and must stay true

Every step toward smarter agents keeps these:

- **Reproducible:** the same manifest, seed and engine version give identical runs. Every draw comes from the seed, per entity, independent of visiting order.
- **Exact:** whole numbers with checked arithmetic. No value or money appears or vanishes; the daily physical and financial checks pass.
- **Explained:** each behaviour states its inputs, outputs, information used, randomness and failure behaviour (SRS 7.2). A new behaviour comes with an economist review.
- **Tested:** each behaviour has tests that show it changes outcomes in the expected direction, for example that buyers who see fewer prices leave more spread in prices.
- **Opt-in:** a manifest that doesn't ask for a new behaviour runs exactly as before.
- **Measured:** performance claims rest on the benchmark (SRS 19.1). Smarter agents must not quietly break the 50-year target.

## Where each part lands

| Part | Where | Ticket |
|---|---|---|
| 1. Different agents | Phase 2 | 25 (widened) |
| 2. Limited information and search | Phase 3, with advanced markets | to write |
| 3. Memory and expectations | Phase 3, with information views (SRS 7.3) | to write |
| 4. Real choices | Phase 3 for saving and hours; several goods with the business-to-business market | to write |
| 5. Rules that see more | after 3, extending ticket 26 | to write |

## Open questions for the user

- Should parts 2 and 3 open Phase 3, before banking and loans? Credit decisions are much more meaningful when agents have expectations.
- What evidence counts as "smarter"? For example, reproducing known patterns (price dispersion, business cycles, a firm-size distribution) as Phase 5 calibration targets.
