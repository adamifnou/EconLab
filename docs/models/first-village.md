# village v1

Engine 0.1.0.

## 1. Purpose and patterns

Not stated in the manifest.

Deliberately not modelled: Information, Demographics, Finance, Ownership, Institutions, ExternalSector.

## 2. Entities, state variables and scales

### household (version 1)

- need: Integer, unit none, fixed
- hours: Integer, unit none, fixed
- wanted: Integer, unit none, changes
- urgent: Integer, unit none, changes
- unmet: Integer, unit none, changes

### bakery (version 1)


### Resources

- labour: unit hour, Renewable, transformable, transferable
- bread: unit loaf, Consumable, storable, transformable, transferable


## 3. Process overview and scheduling

One tick is one day.

Each tick runs the phases in this order, and the processes of a phase in the order listed.

### demographics


### policy


### information


### planning

- subsistence/work
- administrative_allocation/labour

### production

- recipe/produce

### allocation

- administrative_allocation/goods

### settlement


### insolvency


### consumption

- subsistence/eat


## 4. Design concepts

- Background: subsistence: EconLab design; no published source. recipe: EconLab design; no published source. administrative_allocation: Central allocation by rule is the idea behind material-balance planning; this module is EconLab's own design, with no published source.
- Decision-making: subsistence: A household decides how much of the good to want: its need plus a reserve, less what it holds.
- Learning: not modelled
- Sensing: subsistence: Only the household's own properties and stock; it sees no prices and no other agent. recipe: Only the producer's own labour stock. administrative_allocation: A central rule sees every household's wanted and urgent amounts and every producer's stock.
- Prediction: not modelled
- Interaction: not modelled
- Collectives: not modelled
- Heterogeneity: subsistence: The reserve can be set per household.
- Stochasticity: administrative_allocation: The units a shortage cannot share evenly are given by chance.
- Observation: the engine records every event and a summary of the world at each tick (SRS 16.5).

## 5. Initialization

Seed: 1.

### 10 household

- need = 3
- hours = 8
- wanted = 0
- unmet = 0

### 1 bakery



## 6. Input data

None beyond the manifest.

## 7. Submodels

### subsistence v2

- household = household
- labour = labour
- good = bread
- reserve = 0
- plan = null
- plan_period = null
- plan_scale = null

**Inputs.** Each household's need, hours and reserve properties, its stock of the good, and the names of the household type, labour resource and good.

**Outputs.** Labour added to each household each day, and the household's wanted, urgent and unmet properties; the good it eats is removed.

**Constraints.** A household eats no more than it holds, and nothing is created or destroyed except labour made and the good eaten. Labour and the good must be different resources.

**Information.** Only the household's own properties and stock; it sees no prices and no other agent.

**Randomness.** It uses no random streams.

**Failure.** Refuses to install if a type or resource is missing, lacks a needed property, or labour and good are the same resource. Stops the run with an error if an amount overflows.

**Rule.** Each day a household supplies its hours of labour, wants the need it lacks in stock plus a reserve (urgent is the need alone), and later eats as much of the good as it holds up to its need, recording what stays unmet.

**Source.** EconLab design; no published source.

### recipe v1

- producer = bakery
- labour = labour
- good = bread
- labour_per_batch = 8
- good_per_batch = 4

**Inputs.** Each producer's stock of labour, and the labour and good per batch.

**Outputs.** Whole batches of the good made, and the labour they used removed from the producer.

**Constraints.** Only whole batches are made, and the labour used and good made are fixed ratios, so production has constant returns in whole batches.

**Information.** Only the producer's own labour stock.

**Randomness.** It uses no random streams.

**Failure.** Refuses to install if the producer type or a resource is missing, labour cannot be transformed, or labour and good are the same resource. Stops the run with an error if an amount overflows.

**Rule.** Each day a producer turns as many whole batches of labour into the good as its labour allows, using a fixed amount of labour for a fixed amount of good per batch; leftover labour stays unused.

**Source.** EconLab design; no published source.

### administrative_allocation v2

- household = household
- producer = bakery
- labour = labour
- good = bread

**Inputs.** Each household's wanted and urgent properties and labour stock, and the producers' stock of the good.

**Outputs.** Labour moved from households to producers, and the good moved from producers to households.

**Constraints.** No prices or money are used. Total labour and total good are conserved; a household gets at most what it wants, and an urgent need is served before the rest.

**Information.** A central rule sees every household's wanted and urgent amounts and every producer's stock.

**Randomness.** Uses one stream, `rounding`, to decide by chance who gets the units a shortage cannot share evenly.

**Failure.** Refuses to install if a type or resource is missing, a household lacks wanted or urgent, or types or resources clash. Stops the run with an error if urgent is above wanted, or if the producers run out of the good.

**Rule.** Each day every household's labour goes to the producers in turn. The good is then shared by rule: households get all they want if there is enough, else their urgent need first, and any shortage is shared in proportion to claims, with the leftover units given by chance.

**Source.** Central allocation by rule is the idea behind material-balance planning; this module is EconLab's own design, with no published source.


