# Amounts that must balance are whole numbers

Decimals drift (`0.1 + 0.2` is not `0.3`), which would break the exact check that closing stock equals opening stock plus inflows minus outflows. Goods, money and any other amount that must balance are stored as 64-bit signed integers (`i64`) counting a smallest unit. Ratios, probabilities and behaviour calculations use `f64`.

## Consequences

- Each resource definition declares its smallest unit, such as grams or cents.
- Every division of an amount needs an explicit rounding rule that loses nothing unaccounted for.
- Arithmetic on amounts is checked in release builds too: overflow (beyond about 9.2 quintillion) is an error, never a wraparound.
- JavaScript numbers are exact only to about 9 quadrillion, so amounts cross into the UI as `BigInt` or strings.
