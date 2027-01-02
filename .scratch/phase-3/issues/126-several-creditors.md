# 126: Several creditors: pro rata shares and secured ranking at resolution

**Status:** needs-triage
**Level:** Critical
**Blocked by:** 110
**SRS:** 6.5, 8.5; ADR 0015, "Insolvency (ticket 110)" and its 2027-01-02 amendment

## Goal

When a closing debtor owes more than one creditor, pay the secured creditor first from the sale of its pledged units, then share what is left among the unsecured pro rata by largest remainder (ties by a named random stream, creditors sorted by id), as ADR 0015 orders. Includes the option of a bank taking pledged units in kind. Deferred from 110 by the user (2027-01-02) because one bank is today the only creditor; 110 stops the run when a debtor has two.
