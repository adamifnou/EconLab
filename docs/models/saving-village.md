# saving village v1

Engine 0.1.0.

## 1. Purpose and patterns

Not stated in the manifest.

Deliberately not modelled: Demographics, Ownership, Institutions, ExternalSector.

## 2. Entities, state variables and scales

### household (version 1)

- need: Integer, unit none, changes
- hours: Integer, unit none, changes
- wanted: Integer, unit none, changes
- urgent: Integer, unit none, changes
- unmet: Integer, unit none, changes
- money: Integer, unit none, changes
- wage: Integer, unit none, changes
- mean_price: Integer, unit none, changes
- plan: Integer, unit none, changes
- unpriced: Integer, unit none, changes

### bakery (version 1)

- money: Integer, unit none, changes
- price: Integer, unit none, changes

### link (version 1)

- buyer: Reference, unit none, changes
- seller: Reference, unit none, changes

### Resources

- labour: unit hour, Renewable, transformable, transferable
- bread: unit loaf, Consumable, storable, transformable, transferable


## 3. Process overview and scheduling

One tick is one day. A month is 30 ticks. A year is 360 ticks.

Each tick runs the phases in this order, and the processes of a phase in the order listed.

### demographics


### policy


### information

- mean_price/mean_price

### planning

- subsistence/work
- planned_spending/planned_spending
- adjusting_prices/labour

### production

- recipe/produce

### allocation

- adjusting_prices/goods

### settlement


### insolvency


### consumption

- subsistence/eat


## 4. Design concepts

- Background: fixed_money: Conservation of money in exchange with no debt, as in Dragulescu & Yakovenko 2000, Statistical mechanics of money (Eur. Phys. J. B 17); the implementation is EconLab's own. subsistence: EconLab design; no published source. recipe: EconLab design; no published source. mean_price: Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 11 (the mean over the household's known sellers, with `link`); the full-information mode and the whole-number round-half-to-even rounding, in both modes, are EconLab design. Running it in planning after pricing and search follows Lengnick's protocol order (§2.2, A10, Fig 3 p.108). planned_spending: Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 12; the fixed-point arithmetic is the docking spec, docs/docking/lengnick-2013.md 8.1 and 8.2. adjusting_prices: EconLab design; no published source.
- Decision-making: subsistence: A household decides how much of the good to want: its need plus a reserve, less what it holds, or, with a plan, its share of the period's plan. adjusting_prices: Each seller sets its own wage or price and raises it after selling out, lowers it otherwise.
- Learning: not modelled
- Sensing: fixed_money: The money property of every entity, checked after each transaction. subsistence: Only the household's own properties and stock; it sees no prices and no other agent. recipe: Only the producer's own labour stock. mean_price: Without `link`, full information: every agent sees the price of every active seller. With `link`, an agent sees only the active sellers that a living link with it as `buyer` names as `seller`. planned_spending: Reads only the agent's own money and mean price. It never reads need and does not require `subsistence`. adjusting_prices: With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.
- Prediction: mean_price: The mean price is what an agent can expect to pay. planned_spending: A household plans what it expects its money to buy at the mean price.
- Interaction: mean_price: Every agent's information comes from the sellers: all of them, or with `link` the ones it knows. adjusting_prices: Buyers and sellers trade, cheapest price first.
- Collectives: not modelled
- Heterogeneity: subsistence: The reserve can be set per household. adjusting_prices: Price-change percentages can be set per agent.
- Stochasticity: adjusting_prices: The long side of a market is rationed by chance.
- Observation: the engine records every event and a summary of the world at each tick (SRS 16.5).

## 5. Initialization

Seed: 41.

### 100 household

- hours = 8
- money = 100000
- wage = 1000
- need = 0
- mean_price = 2000

### 5 bakery

- price = 2000
- money = 18000000
- holds 200 bread


## 6. Input data

None beyond the manifest.

## 7. Submodels

### fixed_money v1

- property = money

**Inputs.** The named money property on every type that holds it.

**Outputs.** No change to money; it adds a guard and a check on the supply.

**Constraints.** No transaction may create or destroy money, create a debt, or end an entity that holds money; rules may read money but not change it.

**Information.** The money property of every entity, checked after each transaction.

**Randomness.** It uses no random streams.

**Failure.** Refuses to install if no type has the property, it is not a required mutable whole number (a declared minimum must be exactly 0), or the total exceeds the largest whole number. A transaction that changes the supply or makes a debt is refused, which stops the run with an error.

**Rule.** The money supply is fixed: money moves between holders but its total never changes, and no holder may go below zero.

**Source.** Conservation of money in exchange with no debt, as in Dragulescu & Yakovenko 2000, Statistical mechanics of money (Eur. Phys. J. B 17); the implementation is EconLab's own.

### subsistence v2

- household = household
- labour = labour
- good = bread
- reserve = 0
- plan = null
- fixed_plan = null
- plan_period = null
- plan_scale = null

**Inputs.** Each household's need, hours and reserve properties, its stock of the good, and the names of the household type, labour resource and good. Optional `plan` names a required whole-number household property with the period's planned goods (in sub-units of `plan_scale`, whole, at least 1, 1 if absent), and `fixed_plan` (required with `plan`) names a mutable whole-number household property that keeps the plan fixed for the period, and `plan_period` (required with `plan`) the unit or period of the calendar it covers. When the plan comes from `planned_spending`, `plan_scale` is 65536 times its `plan_unit`.

**Outputs.** Labour added to each household each day, and the household's wanted, urgent and unmet properties; the good it eats is removed.

**Constraints.** A household eats no more than it holds (with a plan, everything it holds), and nothing is created or destroyed except labour made and the good eaten. Labour and the good must be different resources. With a plan `reserve` must be 0. The plan is not neutral to the size of the good unit: the share of money spent is z^(alpha-1) with z in goods (docking protocol A11), so the unit of the good matters. The plan comes from `planned_spending`, which should run with the same period as `plan_period` and `at`: start, so the plan written on the period's first tick is the one copied; with `at`: end the plan uses money one tick earlier, and the first period splits the starting value of `fixed_plan` (nothing if 0). A household created mid-period wants from the value its `fixed_plan` was created with, so nothing if 0.

**Information.** Only the household's own properties and stock; it sees no prices and no other agent.

**Randomness.** Without a plan it draws nothing. With a plan it uses one stream, `plan`, with one draw for each household on the period's first tick, which fixes which days get the extra unit.

**Failure.** Refuses to install if a type or resource is missing, lacks a needed property, or labour and good are the same resource. Also refuses `plan` with a `reserve` other than 0 or without `plan_period` or `fixed_plan`, a `fixed_plan` that is `plan` or a property the module sets (`wanted`, `urgent`, `unmet`, or the need property), `plan_period`, `fixed_plan` or `plan_scale` without `plan`, and a `plan_period` that is not a unit or period of the calendar. Stops the run with an error if an amount overflows.

**Rule.** Each day a household supplies its hours of labour, wants the need it lacks in stock plus a reserve (urgent is the need alone), and later eats as much of the good as it holds up to its need, recording what stays unmet. With a plan, `wanted` is instead the day's share of the period's plan c, copied into `fixed_plan` on the period's first tick so a change waits for the next period, over T ticks with scale S: floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) on day d from 0, u a draw from 0 to T S - 1 made on the period's first tick; what it holds is not subtracted and need does not cap it. Urgent is then the need it lacks, at most the want, never below 0. It eats everything it holds, and unmet is the need not eaten, never below 0.

**Source.** EconLab design; no published source.

### recipe v1

- producer = bakery
- labour = labour
- good = bread
- labour_per_batch = 2
- good_per_batch = 1

**Inputs.** Each producer's stock of labour, and the labour and good per batch.

**Outputs.** Whole batches of the good made, and the labour they used removed from the producer.

**Constraints.** Only whole batches are made, and the labour used and good made are fixed ratios, so production has constant returns in whole batches.

**Information.** Only the producer's own labour stock.

**Randomness.** It uses no random streams.

**Failure.** Refuses to install if the producer type or a resource is missing, labour cannot be transformed, or labour and good are the same resource. Stops the run with an error if an amount overflows.

**Rule.** Each day a producer turns as many whole batches of labour into the good as its labour allows, using a fixed amount of labour for a fixed amount of good per batch; leftover labour stays unused.

**Source.** EconLab design; no published source.

### mean_price v1

- agent = household
- seller = bakery
- price = price
- mean = mean_price
- every = month
- at = start
- link = link
- phase = null

**Inputs.** The names of the agent and seller types, the seller property `price`, the agent property `mean`, the period `every`, and optionally `at` (`start` or `end`, default `end`), `phase` (`information` or `planning`, default `information`) and `link`, a link type with Reference properties `buyer` and `seller`.

**Outputs.** Each active agent's `mean`, set once each period.

**Constraints.** The price must be a whole number from 0 and the mean a mutable whole number from 0 with no maximum. The mean is a whole number of the price's unit.

**Information.** Without `link`, full information: every agent sees the price of every active seller. With `link`, an agent sees only the active sellers that a living link with it as `buyer` names as `seller`.

**Randomness.** Uses no random streams.

**Failure.** Refuses to install if a type or property (including the `link` type's `buyer` and `seller`) is missing or invalid, `every` is omitted or not a unit or period of the calendar, `at` is not valid, or `phase` is not `information` or `planning`. Stops the run with an error if an amount overflows.

**Rule.** Each period, over all active sellers (with `link`, over each agent's known active sellers), the mean is the sum of their prices divided by their number, rounded to the nearest whole unit with ties going to the even number. Every active agent takes its mean. With no such sellers an agent keeps its value. With `phase` = `planning` it runs in the planning phase in manifest order, so listed after this month's pricing and search it uses their prices and sellers.

**Source.** Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 11 (the mean over the household's known sellers, with `link`); the full-information mode and the whole-number round-half-to-even rounding, in both modes, are EconLab design. Running it in planning after pricing and search follows Lengnick's protocol order (§2.2, A10, Fig 3 p.108).

### planned_spending v1

- agent = household
- money = money
- price = mean_price
- plan = plan
- unpriced = unpriced
- every = month
- at = start
- alpha_num = 9
- alpha_den = 10
- price_unit = 1
- plan_unit = 1

**Inputs.** The agent type and its properties `money` (a whole number of money sub-units), `price` (the mean price P, money sub-units per 1/`price_unit` of a good), the outputs `plan` and `unpriced`, the period `every`, optionally `at` (`start` or `end`, default `end`), the exponent alpha as `alpha_num` / `alpha_den` (0 < num <= den), `price_unit` (goods sub-units per price unit, 1000 for milli-goods) and `plan_unit` (the plan is in 1/`plan_unit` goods with 16 fraction bits, 1000 for docking).

**Outputs.** Each active agent's `plan`, set once each period, and `unpriced`, which counts the periods in which its price was 0 or less.

**Constraints.** `money`, `plan` and `unpriced` must be whole numbers from 0, and `price` any whole number; `plan` and `unpriced` must be mutable with no maximum. The parameters `alpha_num`, `alpha_den`, `price_unit` and `plan_unit` are whole numbers of 1 or more, with `alpha_num` no more than `alpha_den`. Alpha is not neutral to the good unit: the share of money spent is z^(alpha-1) with z in goods (docking protocol A11), so `price_unit` fixes what a good is. A market that reads the plan, such as `adjusting_prices` with `visits` (ticket 63) or `planned_shopping`, whose inventory unit is 1/k of a good reads it with plan_scale = 65536 * `plan_unit` / k (65536 in the docking, where both are 1000); `subsistence` and `random_need` with `plan` read it the same way, with plan_scale = 65536 * `plan_unit` (their goods are whole); `market` and `posted_prices` cannot read it. With a reader that copies the plan at the period's start (`subsistence`, `random_need`) this module should run with `at: start` and the same period as the reader's `plan_period`; with `at: end` the plan uses money one tick earlier, and the first period splits the starting value of `fixed_plan` (nothing if 0). With `adjusting_prices` it should run with `at: start`.

**Information.** Reads only the agent's own money and mean price. It never reads need and does not require `subsistence`.

**Randomness.** Uses no random streams.

**Failure.** Refuses to install if a type or property is missing or invalid, `every` is omitted or not a unit or period of the calendar, `at` is not valid, alpha is not in (0, 1], or a unit is below 1. Stops the run with an error if z is above 2^20 goods or an amount overflows.

**Rule.** Each period, for each active agent with price P above 0, z = money / (`price_unit` * P) goods, rounded down at 32 fraction bits. If z is below 1 good the plan is z; otherwise it is z^alpha, never more than z, rounded down in 1/`plan_unit` goods with 16 fraction bits, so the planned cost never exceeds the money. With P of 0 or less the plan is 0 and `unpriced` rises by 1.

**Source.** Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 12; the fixed-point arithmetic is the docking spec, docs/docking/lengnick-2013.md 8.1 and 8.2.

### adjusting_prices v1

- household = household
- producer = bakery
- labour = labour
- good = bread
- money = money
- wage_change = 1
- price_change = 1
- hiring = null
- link = link
- switch_ppm = null
- quantity_search_ppm = null
- price_search_ppm = null
- switch_percent = null
- known = 3
- visits = 3
- plan = plan
- plan_period = month
- search_period = null
- shortfall_sum = null
- requested = null
- shortfall = null
- search_weight = null
- search_weight_offset = null
- fallbacks = null
- uniform_replacement = null
- eat = true
- replacement = null
- plan_scale = 65536
- stop_percent = null

**Inputs.** As posted_prices, plus each household's wage and each producer's price, and the percentage each moves by. Optional `link` names a link entity type with mutable optional Reference properties `buyer` and `seller`, and `known` (whole, at least 1, per agent) is how many sellers each household keeps links to; `switch_ppm` (0 to 1,000,000, 0 if absent) is how far below its known seller's price, in parts per million, an unknown seller's price must be for a household to switch. Optional `search_period` (needs `link`) names a unit or period of the calendar: the switch, price search and quantity search then run only on the first tick of each such period, while the top-up of links runs every tick. Optional `visits` (whole, at least 1; needs `link`, `plan` and `plan_period`) turns on sequential shopping: `plan` is a household property (required whole number, 0 or more) with the period's planned quantity in sub-units of `plan_scale` (whole, at least 1, default 1) per good, `plan_period` the plan's period (day 0 is its first tick), and `stop_percent` (1 to 100, default 100) the share of the day's plan after which a household stops. Optional `requested` (needs `visits`) names a mutable required whole-number producer property that records the units asked of the producer this tick. Optional `shortfall` (needs `visits`) names a mutable required whole-number property of the `link` type that records, for each link of an active household, the units asked at that seller this tick and not got. Optional `shortfall_sum` (needs `search_period` and `shortfall`) names a mutable required whole-number property of the `link` type, other than `shortfall`'s, that each tick adds that tick's `shortfall` to, and that each search sets to 0 after it has read it. Optional `replacement` (true or false, false if absent; needs `visits`) makes each visit an independent draw among the household's linked active sellers. Optional `quantity_search_ppm` (0 to 1,000,000; needs `shortfall`) is the chance, in parts per million, that a household drops a seller picked in proportion to its shortfall for an unknown one. Optional `search_weight` (needs `quantity_search_ppm` or `price_search_ppm`) names a required whole-number producer property, 0 or more, that weights the replacement draw. Optional `search_weight_offset` (whole, 0 or more, 0 if absent; needs `search_weight`) is added to every such weight in the draw. Optional `fallbacks` (needs `search_weight`) names a mutable required whole-number household property that counts the weighted draws that fell back to uniform. Optional `uniform_replacement` (true or false, false if absent; needs `quantity_search_ppm`) makes the replacement uniform even with `search_weight`, counting no fallback. Optional `price_search_ppm` (0 to 1,000,000; needs `link`) is the chance, in parts per million, that a household looks at one unknown seller, and `switch_percent` (0 to 100, 0 if absent; needs `price_search_ppm`) how far below its known seller's price, in percent, that seller's price must be at most. Optional `eat` (true or false, false if absent; needs `visits`) makes households consume what they buy. `wanted` is then neither read nor required.

**Outputs.** Labour and the good traded for money, and each seller's own wage or price moved after the market. With `link`, link entities, created with status Active, and the `seller` of an existing link rewritten when a household replaces or switches a seller, and links ended when a household has more than `known` links to active sellers.

**Constraints.** Money is conserved. With `eat`, the goods a household bought are removed from the world, and only by a `consume` event. A price never falls below 1. Each seller changes its price by a percentage from 0 to 100.

**Information.** With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.

**Randomness.** Uses the stream `rationing` to decide by chance who is rationed on the long side of each price group, and, with `link`, the stream `search`, keyed by household, to pick the sellers a household links to (the top-up draws on the household's stream, the switch on its split 1, quantity search on split 2, price search on split 3 and the ending of surplus links on split 4). With `visits`, the stream `plan`, keyed by household and by the first tick of the plan period, for the phase of its plan, `service` for the order of households and `visits`, keyed by household, for the order or the draws of its visits.

**Failure.** Refuses to install if a type or property is missing, a needed interface is not provided, the money parameter names a property the module sets, or `known`, `switch_ppm`, `price_search_ppm`, `switch_percent` or `visits` or `search_period` is given without `link`, `search_period` is not a unit or period of the calendar, `shortfall_sum` is given without `search_period` or `shortfall`, names `shortfall`'s property, or is not a mutable required whole number of the link type, `search_period` and `quantity_search_ppm` are given without `shortfall_sum`, `switch_ppm` is given together with `price_search_ppm`, `visits` is given without `plan` or `plan_period` or `plan_period` is not a unit or period of the calendar, or `plan`, `plan_period`, `plan_scale`, `stop_percent`, `requested`, `shortfall`, `replacement` (true) or `eat` (true) is given without `visits`, `quantity_search_ppm` is given without `shortfall`, `switch_percent` is given without `price_search_ppm`, `uniform_replacement` (true) is given without `quantity_search_ppm`, `fallbacks` is given without `search_weight`, names the household's money, wage, `wanted` or `plan` property, or is not a mutable required whole number of the household type, `search_weight_offset` is given without `search_weight` or is negative, `search_weight` is given without `quantity_search_ppm` or `price_search_ppm` or is not a required whole number, 0 or more, of the producer type, `shortfall` is not a mutable required whole number of the link type, `requested` is not a mutable required whole number of the producer type or names its money, price or `hiring` property, or `plan` is not a required whole number of the household type, or the link type lacks a mutable optional Reference `buyer` or `seller`. Stops the run with an error if an amount overflows.

**Rule.** With `link`, before trade each household with more than `known` links to active sellers keeps `known` of them, drawn by a shuffle of its links in seller identifier order, and ends the rest; each household with fewer than `known` links to active sellers gets new links to distinct sellers it does not know until it has `known` or knows every active seller (links to closed sellers are reused, their `seller` rewritten, before new links are created); then, on every tick or, with `search_period`, only the first tick of each period, each household draws one unknown active seller and one known seller and moves that link to the new seller if new price x 1,000,000 < old price x (1,000,000 - `switch_ppm`), or, with `price_search_ppm`, which replaces that step, only with chance `price_search_ppm` / 1,000,000 (drawn first, the unknown seller drawn as with `quantity_search_ppm` below, in proportion to `search_weight` plus `search_weight_offset` if given) and if 100 x new price <= (100 - `switch_percent`) x old price; with `quantity_search_ppm`, each household whose links to active sellers, not moved by that step, carry a positive `shortfall` as it stood at the start of the tick picks one in proportion to its `shortfall` (a draw from 0 to the total less 1, walked over the cumulative `shortfall` in seller identifier order) and with chance `quantity_search_ppm` / 1,000,000 moves that link to an unknown active seller, drawn equally likely or, with `search_weight` and unless `uniform_replacement` is true, in proportion to that property plus `search_weight_offset` by the same walk (equally likely if every weight, offset included, is 0, which, here and in price search, adds 1 to the household's `fallbacks` property, if named, in the same transaction as the moves); with `shortfall_sum`, that weight is the link's `shortfall_sum` as it stood at the start of the tick instead of its `shortfall`, and the search (which runs only on the first tick of each `search_period`, if given) then sets the `shortfall_sum` of every link, those of inactive households included, to 0 (a dead link reused by the daily top-up also restarts its sum at 0), so each tick's `shortfall` adds to it after the market and the sum holds the shortfalls since the last search; households are then served one at a time in a random order, new each day, each buying from its linked sellers, cheapest first (ties by identifier), instead of the price groups below. With `visits`, a household's goods for the day are floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) for its plan c, day d (from 0) of a period of T ticks, scale S and a draw u from 0 to T S - 1 made once per household and plan period, from the stream `plan`; it visits its linked active sellers in a fresh random order, each once and at most `visits` (with `replacement`, `visits` times, each visit to a seller drawn equally likely among them, so a seller may be visited more than once and its asks add up), buying at each the least of what it still wants, what its money buys and the seller's stock, and stops once 100 x bought is at least `stop_percent` x the day's goods; what it did not buy lapses. With `requested`, each tick every active producer's property is overwritten with the sum, over the visits to it, of the least of what its buyer still wants and what the buyer's money buys at its price, whether or not the producer could supply it, and 0 if not visited. With `shortfall`, each tick every link of an active household is overwritten with what the household asked of that seller (as above) less what it bought there, 0 if not visited. With `eat`, right after the day's trades (in the allocation phase, not the consumption phase) each household's goods bought that day are removed from it and recorded in a `consume` event; goods it held before stay, and a later consumption-phase module such as `subsistence` finds the bought goods gone, so pairing `eat` with `subsistence` is not useful. Each seller sets its own price. Sellers with something to offer are grouped by price and trade from the cheapest group up; within a group the longer side is rationed by chance. After the market, a seller that sold out raises its price by its percentage and one that did not lowers it (never below 1); sellers with nothing to offer keep their price.

**Source.** EconLab design; no published source.


