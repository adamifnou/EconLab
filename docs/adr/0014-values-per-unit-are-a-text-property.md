# Values per unit are a text property

In an induced-value market (Smith 1962) each trader holds several units, each with its own redemption value or cost, traded in a fixed order. Gode and Sunder (1993) give a buyer values such as 102, 97, 92, 87, 82, 77. The kernel has no list type, so the manifest needs a way to give each trader such a list.

Each trader keeps its list in one ordinary, immutable text property that the module names, such as `limits`. The text is whole numbers separated by single spaces, in trading order: `"102 97 92 87 82 77"`. The number of numbers is the number of units the trader may trade in a period. An empty text means none. A starting group gives every member the same list, so traders with different lists are separate groups (market 5 of the paper needs twelve).

The module parses the text once, at install, and refuses to install if any trader's text is not such a list, or, under a rule whose order range depends on the value (`zi_constrained`), if a value lies outside the market's price bounds. After install the text is never read again.

Rejected:

- **A list value in the kernel.** It would change `Value` and every place that reads, checks or saves one, for one module's need. ADR 0003's whole numbers stay the only amounts.
- **Numbered properties** (`value_1`, `value_2`, ...). The number of units would be fixed by the type, and traders with fewer units would need placeholders.
- **One entity per unit**, holding a value and a reference to its trader. It is the most kernel-native, but it multiplies entities by the units per trader, needs references in starting groups for every unit, and makes the trading order a second property to keep in step.
- **A list in the module's parameters.** ADR 0011 rejected per-agent lists in parameters: they tie a setting to entity numbers.

## Consequences

- The kernel learns nothing new.
- Numbers in the text are not type-checked by the kernel, so the module's install check is the only guard. It must reject anything it cannot parse.
- Rules see the list as text and cannot do arithmetic on it. Nothing needs that yet.
- If another module needs lists, it should read the same format, and this ADR becomes the shared convention.
