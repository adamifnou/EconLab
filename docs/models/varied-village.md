# varied village v1

Engine 0.1.0.

## 1. Purpose and patterns

A bread village whose households and bakeries differ in their own settings, and whose households spend each month from a plan of what to buy. Starting money per household is M = 150 × 90^(1/0.9) ≈ 22,257, so that the plan (M/P0)^0.9 buys 90 loaves a month, 3 a day, at the founding price P0 = 150. 3 a day is the founding output (75 capital × 8 hours × 10 bakeries = 6,000 hours = 3,000 loaves, 3 per household) and equals need.

Deliberately not modelled: ExternalSector.

## 2. Entities, state variables and scales

### household (version 1)

- need: Integer, unit none, changes
- hours: Integer, unit none, changes
- wanted: Integer, unit none, changes
- urgent: Integer, unit none, changes
- unmet: Integer, unit none, changes
- money: Integer, unit none, changes
- wage: Integer, unit none, changes
- need_today: Integer, unit none, changes
- need_swing: Integer, unit none, changes
- reserve_own: Integer, unit none, changes
- wage_change_own: Integer, unit none, changes
- mean_price: Integer, unit none, changes
- plan: Integer, unit none, changes
- unpriced: Integer, unit none, changes
- fixed_plan: Integer, unit none, changes

### bakery (version 1)

- money: Integer, unit none, changes
- price: Integer, unit none, changes
- owner: Reference, unit none, changes
- hiring: Integer, unit none, changes
- price_change_own: Integer, unit none, changes
- idle: Integer, unit none, changes

### bank (version 1)

- issued: Integer, unit none, changes
- destroyed: Integer, unit none, changes

### state (version 1)

- money: Integer, unit none, changes

### ages (version 1)

- from: Integer, unit none, fixed
- births: Integer, unit none, fixed
- deaths: Integer, unit none, fixed
- need: Integer, unit none, fixed
- hours: Integer, unit none, fixed

### person (version 1)

- born: Integer, unit none, fixed
- home: Reference, unit none, changes
- parent: Reference, unit none, changes

### Resources

- labour: unit hour, Renewable, transformable, transferable
- bread: unit loaf, Consumable, storable, transformable, transferable
- capital: unit unit, Consumable, storable, transformable, transferable


## 3. Process overview and scheduling

One tick is one day. A month is 30 ticks. A year is 360 ticks.

Each tick runs the phases in this order, and the processes of a phase in the order listed.

### demographics

- population/life

### policy

- issued_money/policy
- business/plan

### information

- mean_price/mean_price

### planning

- random_need/draw
- random_need/work
- planned_spending/planned_spending
- adjusting_prices/labour
- business/build

### production

- random_need/plan
- recipe/produce

### allocation

- adjusting_prices/goods

### settlement

- business/run

### insolvency


### consumption

- random_need/eat


## 4. Design concepts

- Background: random_need: EconLab design; no published source. mean_price: Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 11 (the mean over the household's known sellers, with `link`); the full-information mode and the whole-number round-half-to-even rounding, in both modes, are EconLab design. Running it in planning after pricing and search follows Lengnick's protocol order (§2.2, A10, Fig 3 p.108). planned_spending: Lengnick, M. (2013), "Agent-based macroeconomics: A baseline model", Journal of Economic Behavior & Organization 86, p.108, eq 12; the fixed-point arithmetic is the docking spec, docs/docking/lengnick-2013.md 8.1 and 8.2. issued_money: EconLab design; no published source. recipe: EconLab design; no published source. adjusting_prices: EconLab design; no published source. business: EconLab design; no published source. population: Age-specific birth and death rates are the standard demographic life-table approach; this module is EconLab's own implementation, with no single published source.
- Decision-making: random_need: As in subsistence, a household decides how much of the good to want: today's need plus a reserve, less what it holds, or, with a plan, its share of the period's plan. adjusting_prices: Each seller sets its own wage or price and raises it after selling out, lowers it otherwise. business: A business plans its hiring from its capital and invests when it sells out.
- Learning: not modelled
- Sensing: random_need: Each household sees only its own need and its own random draw; the shocks are independent between households. mean_price: Without `link`, full information: every agent sees the price of every active seller. With `link`, an agent sees only the active sellers that a living link with it as `buyer` names as `seller`. planned_spending: Reads only the agent's own money and mean price. It never reads need and does not require `subsistence`. issued_money: The policy sees every holder's money and the issuer's totals. recipe: Only the producer's own labour stock. adjusting_prices: With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price. business: A business sees its own capital, money and sales; a household sees only its own money. With `claim` set, a business sees its own open claims and what each still owes. With `idle_days` set, a business also sees the posted wages of workers holding labour. With `liquidation` set, it sees the same wages. With `entry_price` set, a founder uses only its own value of that property, and no other prices, though that value may itself come from prices the founder has observed. population: Each person's age and age row, and who lives in each household.
- Prediction: mean_price: The mean price is what an agent can expect to pay. planned_spending: A household plans what it expects its money to buy at the mean price.
- Interaction: mean_price: Every agent's information comes from the sellers: all of them, or with `link` the ones it knows. adjusting_prices: Buyers and sellers trade, cheapest price first.
- Collectives: population: People live in households, which close when no adult remains.
- Heterogeneity: random_need: Reserve and variation can be set per household. adjusting_prices: Price-change percentages can be set per agent. population: People differ by age, and their chances follow their age row.
- Stochasticity: random_need: Each household's need is shocked by an independent random draw every day. issued_money: Who gets the units that do not divide evenly is drawn by chance. adjusting_prices: The long side of a market is rationed by chance. business: Wear of capital and the founding of businesses are drawn by chance. population: Births, deaths and the homes of orphans are drawn by chance.
- Observation: the engine records every event and a summary of the world at each tick (SRS 16.5).

## 5. Initialization

Seed: 18.

### 1000 household

- hours = 8
- wanted = 0
- unmet = 0
- money = 22257
- wage = 75
- need = 3
- need_swing = each drawn at random from 0 to 2, both included, every whole number equally likely
- reserve_own = each drawn at random from 0 to 6, both included, every whole number equally likely
- wage_change_own = each drawn at random from 1 to 10, both included, every whole number equally likely

### 10 bakery

- price = 150
- money = 45000
- owner = the household numbered 0 onward, member i taking number 0 + (i mod 10)
- price_change_own = each drawn at random from 1 to 10, both included, every whole number equally likely
- holds 75 capital

### 1 bank

- issued = 0
- destroyed = 0

### 1 state

- money = 0

### 1 ages

- from = 0
- births = 0
- deaths = 200
- need = 2
- hours = 0

### 1 ages

- from = 20
- births = 1500
- deaths = 500
- need = 3
- hours = 8

### 1 ages

- from = 65
- births = 0
- deaths = 6000
- need = 2
- hours = 0

### 1000 person

- born = -9000
- home = the household numbered 0 onward, member i taking number 0 + (i mod 1000)


## 6. Input data

None beyond the manifest.

## 7. Submodels

### random_need v1

- household = household
- labour = labour
- good = bread
- reserve = 0
- variation = need_swing
- plan = plan
- fixed_plan = fixed_plan
- plan_period = month
- plan_scale = 65536

**Inputs.** As subsistence, plus each household's variation, and the optional `plan`, `fixed_plan`, `plan_scale` and `plan_period`, which work as in subsistence. When the plan comes from `planned_spending`, `plan_scale` is 65536 times its `plan_unit`.

**Outputs.** The household's need for today, then labour, wanted, urgent and unmet as in subsistence.

**Constraints.** Today's need is never below 0. Clipping at 0 raises the mean when the variation exceeds the need. With a plan `reserve` must be 0.

**Information.** Each household sees only its own need and its own random draw; the shocks are independent between households.

**Randomness.** Uses one stream, `need`, with one draw for each household, so results do not depend on visiting order. With a plan it also uses the stream `plan`, as in subsistence.

**Failure.** As subsistence: refuses to install on a missing type, resource or property, or if labour and good are the same resource, including the plan refusals: `plan` with a `reserve` other than 0 or without `plan_period` or `fixed_plan`, a `fixed_plan` that is `plan` or a property the module sets (`wanted`, `urgent`, `unmet` or `need_today`), `plan_period`, `fixed_plan` or `plan_scale` without `plan`, or a `plan_period` that is not a unit or period of the calendar. Stops the run with an error on an overflow or an invalid draw range.

**Rule.** Each day a household's need is its normal need plus a random whole number from minus to plus its variation, clipped at 0; it then works and eats as in subsistence, so demand moves with the shock. With a plan it wants its share of the plan as in subsistence, whatever the shock, and eats everything it holds.

**Source.** EconLab design; no published source.

### mean_price v1

- agent = household
- seller = bakery
- price = price
- mean = mean_price
- every = month
- at = start
- link = null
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

### issued_money v1

- property = money
- issuer = bank
- holder = bakery
- amount = 10
- every = day
- at = null
- scale_ppm = null
- once = null

**Inputs.** The money property of holders, the issuer's issued and destroyed totals, and the amount or scale, the period and the tick of a single run.

**Outputs.** Money created for or withdrawn from holders each period or once, and the issuer's running totals.

**Constraints.** Money changes only by the issuer's policy, and the totals only rise and must equal the change in supply. Holders never go into debt.

**Information.** The policy sees every holder's money and the issuer's totals.

**Randomness.** Uses the streams `issue` and `withdraw` to decide by chance who gets the units that do not divide evenly; none when everything is withdrawn, and none for `scale_ppm`.

**Failure.** Refuses to install if the property name is a reserved total, a type or property is missing, the starting money is invalid, an issuer type (`issuer` may list several, separated by commas) does not have exactly one active entity, a total does not start at 0, `amount` and `scale_ppm` are both non-zero, a holder type is listed twice, or `once` is not a tick the policy runs on. A change that does not match the issuer's totals is refused, which stops the run with an error. An `at` that is not `start`, `end` or null is refused.

**Rule.** At each period an institution creates a fixed amount of money, shared equally among holders, or destroys one, taken in proportion to what each holds, and records the amount in its running totals. With `scale_ppm` above 0 it instead gives each holder its balance times `scale_ppm` per million, rounded down; the remainders are not created, and `issued` records the exact sum. `holder` may list several types separated by commas, taken in the order listed. With `once` set, it acts only on that tick. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.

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

### adjusting_prices v1

- household = household
- producer = bakery
- labour = labour
- good = bread
- money = money
- wage_change = wage_change_own
- price_change = price_change_own
- hiring = hiring
- link = null
- switch_ppm = null
- quantity_search_ppm = null
- price_search_ppm = null
- switch_percent = null
- known = null
- visits = null
- plan = null
- plan_period = null
- search_period = null
- shortfall_sum = null
- requested = null
- shortfall = null
- search_weight = null
- search_weight_offset = null
- fallbacks = null
- uniform_replacement = null
- eat = null
- replacement = null
- plan_scale = null
- stop_percent = null

**Inputs.** As posted_prices, plus each household's wage and each producer's price, and the percentage each moves by. Optional `link` names a link entity type with mutable optional Reference properties `buyer` and `seller`, and `known` (whole, at least 1, per agent) is how many sellers each household keeps links to; `switch_ppm` (0 to 1,000,000, 0 if absent) is how far below its known seller's price, in parts per million, an unknown seller's price must be for a household to switch. Optional `search_period` (needs `link`) names a unit or period of the calendar: the switch, price search and quantity search then run only on the first tick of each such period, while the top-up of links runs every tick. Optional `visits` (whole, at least 1; needs `link`, `plan` and `plan_period`) turns on sequential shopping: `plan` is a household property (required whole number, 0 or more) with the period's planned quantity in sub-units of `plan_scale` (whole, at least 1, default 1) per good, `plan_period` the plan's period (day 0 is its first tick), and `stop_percent` (1 to 100, default 100) the share of the day's plan after which a household stops. Optional `requested` (needs `visits`) names a mutable required whole-number producer property that records the units asked of the producer this tick. Optional `shortfall` (needs `visits`) names a mutable required whole-number property of the `link` type that records, for each link of an active household, the units asked at that seller this tick and not got. Optional `shortfall_sum` (needs `search_period` and `shortfall`) names a mutable required whole-number property of the `link` type, other than `shortfall`'s, that each tick adds that tick's `shortfall` to, and that each search sets to 0 after it has read it. Optional `replacement` (true or false, false if absent; needs `visits`) makes each visit an independent draw among the household's linked active sellers. Optional `quantity_search_ppm` (0 to 1,000,000; needs `shortfall`) is the chance, in parts per million, that a household drops a seller picked in proportion to its shortfall for an unknown one. Optional `search_weight` (needs `quantity_search_ppm` or `price_search_ppm`) names a required whole-number producer property, 0 or more, that weights the replacement draw. Optional `search_weight_offset` (whole, 0 or more, 0 if absent; needs `search_weight`) is added to every such weight in the draw. Optional `fallbacks` (needs `search_weight`) names a mutable required whole-number household property that counts the weighted draws that fell back to uniform. Optional `uniform_replacement` (true or false, false if absent; needs `quantity_search_ppm`) makes the replacement uniform even with `search_weight`, counting no fallback. Optional `price_search_ppm` (0 to 1,000,000; needs `link`) is the chance, in parts per million, that a household looks at one unknown seller, and `switch_percent` (0 to 100, 0 if absent; needs `price_search_ppm`) how far below its known seller's price, in percent, that seller's price must be at most. Optional `eat` (true or false, false if absent; needs `visits`) makes households consume what they buy. `wanted` is then neither read nor required.

**Outputs.** Labour and the good traded for money, and each seller's own wage or price moved after the market. With `link`, link entities, created with status Active, and the `seller` of an existing link rewritten when a household replaces or switches a seller, and links ended when a household has more than `known` links to active sellers.

**Constraints.** Money is conserved. With `eat`, the goods a household bought are removed from the world, and only by a `consume` event. A price never falls below 1. Each seller changes its price by a percentage from 0 to 100.

**Information.** With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.

**Randomness.** Uses the stream `rationing` to decide by chance who is rationed on the long side of each price group, and, with `link`, the stream `search`, keyed by household, to pick the sellers a household links to (the top-up draws on the household's stream, the switch on its split 1, quantity search on split 2, price search on split 3 and the ending of surplus links on split 4). With `visits`, the stream `plan`, keyed by household and by the first tick of the plan period, for the phase of its plan, `service` for the order of households and `visits`, keyed by household, for the order or the draws of its visits.

**Failure.** Refuses to install if a type or property is missing, a needed interface is not provided, the money parameter names a property the module sets, or `known`, `switch_ppm`, `price_search_ppm`, `switch_percent` or `visits` or `search_period` is given without `link`, `search_period` is not a unit or period of the calendar, `shortfall_sum` is given without `search_period` or `shortfall`, names `shortfall`'s property, or is not a mutable required whole number of the link type, `search_period` and `quantity_search_ppm` are given without `shortfall_sum`, `switch_ppm` is given together with `price_search_ppm`, `visits` is given without `plan` or `plan_period` or `plan_period` is not a unit or period of the calendar, or `plan`, `plan_period`, `plan_scale`, `stop_percent`, `requested`, `shortfall`, `replacement` (true) or `eat` (true) is given without `visits`, `quantity_search_ppm` is given without `shortfall`, `switch_percent` is given without `price_search_ppm`, `uniform_replacement` (true) is given without `quantity_search_ppm`, `fallbacks` is given without `search_weight`, names the household's money, wage, `wanted` or `plan` property, or is not a mutable required whole number of the household type, `search_weight_offset` is given without `search_weight` or is negative, `search_weight` is given without `quantity_search_ppm` or `price_search_ppm` or is not a required whole number, 0 or more, of the producer type, `shortfall` is not a mutable required whole number of the link type, `requested` is not a mutable required whole number of the producer type or names its money, price or `hiring` property, or `plan` is not a required whole number of the household type, or the link type lacks a mutable optional Reference `buyer` or `seller`. Stops the run with an error if an amount overflows.

**Rule.** With `link`, before trade each household with more than `known` links to active sellers keeps `known` of them, drawn by a shuffle of its links in seller identifier order, and ends the rest; each household with fewer than `known` links to active sellers gets new links to distinct sellers it does not know until it has `known` or knows every active seller (links to closed sellers are reused, their `seller` rewritten, before new links are created); then, on every tick or, with `search_period`, only the first tick of each period, each household draws one unknown active seller and one known seller and moves that link to the new seller if new price x 1,000,000 < old price x (1,000,000 - `switch_ppm`), or, with `price_search_ppm`, which replaces that step, only with chance `price_search_ppm` / 1,000,000 (drawn first, the unknown seller drawn as with `quantity_search_ppm` below, in proportion to `search_weight` plus `search_weight_offset` if given) and if 100 x new price <= (100 - `switch_percent`) x old price; with `quantity_search_ppm`, each household whose links to active sellers, not moved by that step, carry a positive `shortfall` as it stood at the start of the tick picks one in proportion to its `shortfall` (a draw from 0 to the total less 1, walked over the cumulative `shortfall` in seller identifier order) and with chance `quantity_search_ppm` / 1,000,000 moves that link to an unknown active seller, drawn equally likely or, with `search_weight` and unless `uniform_replacement` is true, in proportion to that property plus `search_weight_offset` by the same walk (equally likely if every weight, offset included, is 0, which, here and in price search, adds 1 to the household's `fallbacks` property, if named, in the same transaction as the moves); with `shortfall_sum`, that weight is the link's `shortfall_sum` as it stood at the start of the tick instead of its `shortfall`, and the search (which runs only on the first tick of each `search_period`, if given) then sets the `shortfall_sum` of every link, those of inactive households included, to 0 (a dead link reused by the daily top-up also restarts its sum at 0), so each tick's `shortfall` adds to it after the market and the sum holds the shortfalls since the last search; households are then served one at a time in a random order, new each day, each buying from its linked sellers, cheapest first (ties by identifier), instead of the price groups below. With `visits`, a household's goods for the day are floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) for its plan c, day d (from 0) of a period of T ticks, scale S and a draw u from 0 to T S - 1 made once per household and plan period, from the stream `plan`; it visits its linked active sellers in a fresh random order, each once and at most `visits` (with `replacement`, `visits` times, each visit to a seller drawn equally likely among them, so a seller may be visited more than once and its asks add up), buying at each the least of what it still wants, what its money buys and the seller's stock, and stops once 100 x bought is at least `stop_percent` x the day's goods; what it did not buy lapses. With `requested`, each tick every active producer's property is overwritten with the sum, over the visits to it, of the least of what its buyer still wants and what the buyer's money buys at its price, whether or not the producer could supply it, and 0 if not visited. With `shortfall`, each tick every link of an active household is overwritten with what the household asked of that seller (as above) less what it bought there, 0 if not visited. With `eat`, right after the day's trades (in the allocation phase, not the consumption phase) each household's goods bought that day are removed from it and recorded in a `consume` event; goods it held before stay, and a later consumption-phase module such as `subsistence` finds the bought goods gone, so pairing `eat` with `subsistence` is not useful. Each seller sets its own price. Sellers with something to offer are grouped by price and trade from the cheapest group up; within a group the longer side is rationed by chance. After the market, a seller that sold out raises its price by its percentage and one that did not lowers it (never below 1); sellers with nothing to offer keep their price.

**Source.** EconLab design; no published source.

### business v1

- producer = bakery
- owner = household
- recipient = state
- labour = labour
- good = bread
- capital = capital
- money = money
- hours_per_capital = 8
- labour_per_capital = 40
- invest = 25
- wear = 100
- keep_per_hour = 75
- close_below = 1
- stake = 750
- founding = 100
- every = day
- at = null
- worker = household
- wage = wage
- idle = idle
- entry_price = mean_price
- claim = null
- idle_days = 30
- liquidation = null

**Inputs.** Each producer's capital, hiring and money, its owner, and the parameters for wear, hiring, stake, closing and founding. With `idle_days` set, also the wage each worker asks. With `liquidation` set, also `worker` and `wage`. With `entry_price` set, also the founder's value of that property. With `claim` set to a claim type, also the open claims on each business.

**Outputs.** Hiring set for each producer, capital worn out or built, businesses closed and founded, a count of idle runs in a row for each producer, and money paid to owners or the recipient. With `entry_price` set, also the price of each new business. With `claim` set, also the payments of arrears and principal by each closing business to its creditor, and the amounts written off. Their event kinds are `resolve` and `write_off`, declared only with `claim` set.

**Constraints.** Money is conserved, except that with `claim` set the payments to creditors are destroyed; a business closes when its money falls below a threshold, and all it holds goes to its owner or the recipient. With `idle_days` above 0, a business also closes after that many runs in a row with no good and less money than the lowest wage asked by a worker still holding labour; null or 0 means never. With `liquidation` set, a closing business first sells its capital at that percent of replacement cost (`labour_per_capital` times the lowest wage asked by a worker holding labour) to active businesses holding no good. The proceeds go to the heir (with `claim` set, to the business itself) and the unsold units to the recipient. Capital is conserved. A buyer spends only money above what tomorrow's hiring needed before the purchase, judged before buying, so its money does not go below 0. Nothing is sold if no worker holds labour. A buyer left short of money closes next run at the earliest. With `claim` set, a closing business first pays its open claims from its money, arrears first, then principal. Each payment is destroyed, since the creditor is an issuer. What is not paid is written off: the claim ends and the creditor's equity falls, with no money destroyed. Interest accrued since the last servicing is forgiven, remainder included, so a business that closes the day before servicing escapes up to one period's interest (about 20 on 5,000 at 5% over 30 days). With `liquidation` set, each sale lowers each claim's `pledged` to the units still held. If anything is written off, the heir gets no money, good or labour: they go to the recipient. A closing business whose open claims have more than one creditor stops the run, naming the claims, until ticket 126 handles several creditors.

**Information.** A business sees its own capital, money and sales; a household sees only its own money. With `claim` set, a business sees its own open claims and what each still owes. With `idle_days` set, a business also sees the posted wages of workers holding labour. With `liquidation` set, it sees the same wages. With `entry_price` set, a founder uses only its own value of that property, and no other prices, though that value may itself come from prices the founder has observed.

**Randomness.** Uses the streams `wear` and `found`, each keyed by the business or household, so results do not depend on visiting order. With `liquidation` set, the stream `liquidation` puts the closing businesses in random order, and the buyers for each in an order keyed by that closing business.

**Failure.** Refuses to install if types or resources clash, a property is missing or not a valid minimum, or there is not exactly one recipient. With `claim` set, it also refuses an unknown claim type or one without `creditor`, `debtor`, `principal`, `arrears` or `remainder`. Stops the run with an error if an amount overflows or no single active recipient exists when one is needed. With `claim` set, it stops the run, naming the claims, if a closing business owes more than one creditor, and with an error if a claim's creditor is not a reference. With `idle_days` above 0, also refuses if `worker`, `wage` or `idle` is missing, the worker type is unknown, `wage` is not a whole property of it, or `idle` is not a changeable whole number from 0 on the producer. With `liquidation` set, also refuses a value outside 1 to 100, or a missing `worker` or `wage`. An `at` that is not `start`, `end` or null is refused. With `entry_price` set, it also refuses if the owner's property is not a required whole number or the producer has no changeable whole-number `price`.

**Rule.** A business hires according to the capital it holds and invests more when it sells out. Each period capital wears out by chance, then (when `idle_days` is set) each idle business counts another run in a row and closes at `idle_days`, a business short of money closes and passes everything on (with `liquidation` set, after selling its capital to businesses that hold no good; with `claim` set, after paying its open claims and writing off what they do not cover), it pays out what it holds above what tomorrow's hiring needs, and a rich household may found a new one. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it. It moves only this periodic run (wear, closing, paying out and founding), not the daily plan and build. With `entry_price` set, a new business opens with its `price` at its founder's value of that property, and a founder whose value is 0 or less does not found that period and keeps its money.

**Source.** EconLab design; no published source.

### population v1

- person = person
- household = household
- ages = ages
- recipient = state
- good = bread
- money = money
- year = year
- every = day
- at = null
- adult_age = 20

**Inputs.** The person, household, age table and recipient types, each person's born date and home, the age table's chances of birth and death, and the calendar's year and period.

**Outputs.** New people, deaths, new households and closed households; household need and hours totals, and the goods and money of closed households passed to heirs or the recipient.

**Constraints.** Every person lives in a household; a household with no adult closes. The age table must have a row starting at 0 and no two with the same start.

**Information.** Each person's age and age row, and who lives in each household.

**Randomness.** Uses the streams `death`, `birth` and `orphans`, each keyed by the person or household concerned, so results do not depend on visiting order.

**Failure.** Refuses to install if types clash or are missing a property, the year is not a whole number of periods, the age table is wrong, there is not exactly one recipient, or a person has no valid home. Stops the run with an error if an amount overflows or no age row applies. An `at` that is not `start`, `end` or null is refused.

**Rule.** Each period new adults found households, people die with the chance of their age row, and each living person may give birth with the chance of theirs. A household left with no adult closes and its people, goods and money pass to heirs or the recipient. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.

**Source.** Age-specific birth and death rates are the standard demographic life-table approach; this module is EconLab's own implementation, with no single published source.


