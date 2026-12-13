# Smarter agents, still reliable

**Status:** agreed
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

## Emergence, not imposition

The user's principle (2026-12-13): **don't impose behaviour on agents to make a pattern appear. Build the right world, and let the patterns emerge on their own.**

So:

- **Behaviour comes from how people act, not from the pattern wanted.** Each behaviour is justified by how real people and firms behave (with a source where there is one), never by "this makes the chart look right".
- **No rule aims at an aggregate.** No agent or rule may target or read a population-wide outcome it is meant to produce. For example, no "keep inequality at X" and no "start a cycle every N years".
- **Patterns are observations, not tuning targets.** Runs are checked to see whether the patterns appear. If one doesn't, the question is what is missing or unrealistic in the world or the behaviours. The answer is never a rule that forces the pattern.
- **Parameters are not fitted to the patterns.** Behaviour settings are set from plausible human ranges, not searched until a pattern shows up. Matching real data is Phase 5 calibration, and even then it is kept apart from tests and checked on years the model was not fitted to (SRS 22, Phase 5).

## Human-like behaviours to build

All four, chosen by the user (2026-12-13):

| Behaviour | What it means | Mainly through |
|---|---|---|
| Habits and inertia | People stick to the shop, job and spending they know, and change only when the gap is big enough. Firms don't reprice every day. | parts 2, 4 |
| Learning from the past | Expectations from what happened before (moving averages, trends), with errors that get corrected. | part 3 |
| Imitation of others | Copying what neighbours or successful firms do: prices, saving, starting a business. | parts 2, 3 |
| Caution and loss aversion | Saving more after bad times, cutting spending faster than raising it, hiring slowly and firing fast. | parts 3, 4 |

## Patterns to watch for

These are what we observe to judge whether the world is right. They are not targets to tune to:

| Pattern | What would show it |
|---|---|
| Prices | The same good sells at different prices at the same time, and prices change in occasional steps. |
| Booms and busts | Output and jobs rise and fall in cycles, with no outside shock. |
| Inequality | Wealth ends up much more unequal than income. |
| Firm sizes and lifetimes | Many small firms and few large ones; young firms close more often. |

Each pattern gets a measurement in the results, so a run can be inspected for it. A pattern that doesn't appear is reported, not hidden.

## Where each part lands

Phase 3 opens with expectations, before banking and loans (user, 2026-12-13).

| Part | Where | Ticket |
|---|---|---|
| 1. Different agents | Phase 2 | 25 (widened) |
| 3. Memory and expectations | Phase 3, first | to write |
| 2. Limited information and search | Phase 3, right after 3 | to write |
| 4. Real choices | Phase 3 for saving and hours; several goods with the business-to-business market | to write |
| 5. Rules that see more | after 3, extending ticket 26 | to write |
| Pattern measurements | alongside parts 2 to 4, in the results | to write |
| Banking, loans, interest | Phase 3, after the above | to write |

## Answered questions

- Should expectations come before banking and loans? **Yes, expectations first** (user, 2026-12-13).
- What counts as "smarter"? **More human-like behaviour that leads to known patterns, with the patterns emerging rather than being imposed** (user, 2026-12-13). See "Emergence, not imposition".
