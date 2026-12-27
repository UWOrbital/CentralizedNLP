---
title: "Finance Tracking Spreadsheet"
notion_id: "4228a26d7677800bb072c254d692a532"
notion_url: "https://app.notion.com/p/uworbital/4228a26d7677800bb072c254d692a532"
section: "Business"
path: "Business/Finance Tracking Spreadsheet.md"
---

[https://docs.google.com/spreadsheets/d/1fplMuVtxgtgznuJoB2NimCfGJ9O\_G-wy2NaCFMjON9s/edit?gid=1483687906#gid=1483687906](https://docs.google.com/spreadsheets/d/1fplMuVtxgtgznuJoB2NimCfGJ9O_G-wy2NaCFMjON9s/edit?gid=1483687906#gid=1483687906)

# UW Orbital Financial Tracker — Instructions

This spreadsheet tracks UW Orbital's income, expenses, WEEF allocations, and remaining funding. All transactions should be recorded promptly and updated when new information becomes available.

## 1. Recording Purchases — Expense Sheet

When making a purchase, add a new row to the <b>Expense sheet</b> and record:

- <b>Item:</b> What was purchased.
- <b>Price and Quantity:</b> The initial estimated cost and number of items. Total cost calculates automatically.
- <b>Date:</b> Date of the transaction.
- <b>Account:</b> Select the appropriate Funding ID from the dropdown, such as <code>S26-216-1</code> or <code>BANK</code>.
- <b>Status:</b> Indicate whether the purchase is ordered or complete.
- <b>Subteam and Project:</b> Identify who the purchase supports.
- <b>Estimate?:</b> Select <code>Yes</code> for new purchases until the final cost is confirmed.

### Estimates and reimbursements

<b>Every new purchase should initially be recorded as an estimate.</b>

The initial purchase amount may differ from the final reimbursed or confirmed amount. Once the reimbursement is processed and the final cost is known:

1. Return to the original expense entry.
2. Replace the estimated price with the confirmed amount.
3. Update the transaction status as appropriate.
4. Change <b>Estimate?</b> from <code>Yes</code> to <code>No</code>.

<b>Do not leave estimates unresolved.</b> Anyone recording a purchase is responsible for updating its information when the final amount becomes available.

## 2. Recording Income — Income Sheet

When UW Orbital receives new funding, add a row to the <b>Income sheet</b> for each allocation.

Record the funding source, allocation purpose, amount awarded, date received, income type, monetary status, Funding ID, and expiry date.

The <b>Expiry Status</b> and <b>Funds Remaining</b> columns update automatically. Do not manually overwrite their formulas.

### Naming WEEF funding in column A

Column A, labelled <b>Source</b>, uses a shortened name for each WEEF grant.

Use this format:

<code>WEEF [Term][Year]</code>

Examples:

| Source (Column A) | Proposal Number | Funding ID (Column G) |
| --- | --- | --- |
| WEEF F24 | F24-645 | F24-645-1 |
| WEEF W26 | W26-148 | W26-148-1 |
| WEEF S26 | S26-216 | S26-216-1 |

For example, all three allocations of proposal <code>S26-216</code> have <code>WEEF S26</code> in column A, while their individual Funding IDs differ.

<b>The Source name must be consistent across every allocation belonging to the same grant.</b> The Overview dashboard groups allocations using this name.

If two separate proposals would have identical Source names, give them distinct names, such as <code>WEEF S25</code> and <code>WEEF S25R</code>. Otherwise, the Overview may combine them incorrectly.

The actual proposal number and allocation ID belong in column G.

## 3. Adding New WEEF Grants — WEEF funds remaining Sheet

When a new WEEF proposal is awarded, it must be recorded in both the <b>Income sheet</b> and the <b>WEEF funds remaining</b> sheet.

### Step 1 — Add allocations to Income

Create a separate Income row for each approved allocation. Enter the same shorthand Source for every allocation within the proposal.

Each allocation needs its own Funding ID, matching the official WEEF documentation.

For example, a new proposal with three allocations might have IDs:

- <code>F26-300-1</code>
- <code>F26-300-2</code>
- <code>F26-300-3</code>

<i>These are illustrative IDs; use the actual IDs supplied by WEEF.</i>

### Step 2 — Create a new WEEF box

In <b>WEEF funds remaining</b>, copy the layout of an existing grant box, including its formatting.

Each box contains:

1. A title with the proposal number.
2. The funding expiry date.
3. Column headings.
4. One row for each allocation.
5. A Total row.

Use the following columns:

| Column | Contents |
| --- | --- |
| A | Item name |
| B | Received (original allocated amount) |
| C | Used (automatically calculated) |
| D | Remaining (automatically calculated) |
| E | Proposal Number / Funding ID |

The Funding IDs in column E must match those in the Income and Expense sheets exactly.

### Step 3 — Add the Used formula

Column C calculates how much has been spent from each allocation by searching the <b>Expense sheet</b>.

Suppose the new grant's allocation rows are <b>64–66</b>.

Enter this formula into <code>C64</code>:

```txt
=ARRAYFORMULA(IF(E64:E66="","",SUMIF('Expense sheet'!$G$2:$G,E64:E66,'Expense sheet'!$E$2:$E)))
```

This checks the Funding IDs in E64:E66, finds matching transactions in Expense column G, and sums their costs from Expense column E.

<b>Only enter this formula in the first allocation row.</b> It automatically fills the remaining Used cells in the box.

For a different grant, replace <code>64:66</code> with that grant's actual allocation row range.

### Step 4 — Add the Remaining formula

In the same example, enter this formula into <code>D64</code>:

```txt
=ARRAYFORMULA(IF(E64:E66="","",B64:B66-C64:C66))
```

This calculates:

<b>Remaining = Received − Used</b>

The formula automatically calculates the remaining balance for each allocation in the box.

Again, replace <code>64:66</code> with the actual allocation rows. Do not include headings or the Total row in either array formula.

### Step 5 — Add the Total row

Suppose the Total row is row 67, immediately beneath the three allocations.

Use:

<b>B67 — Total Received</b>

```txt
=SUM(B64:B66)
```

<b>C67 — Total Used</b>

```txt
=SUM(C64:C66)
```

<b>D67 — Total Remaining</b>

```txt
=B67-C67
```

These totals show the grant's overall financial position.

If an allocation is overspent, its Remaining balance may be negative. Do not manually change this value to zero.

### Step 6 — Verify the new grant

After adding the box:

1. Check that all allocation Funding IDs match the Income sheet.
2. Confirm that the Received amounts match the official WEEF record.
3. Verify that a recorded expense appears in the appropriate Used column.
4. Confirm that the Total row adds every allocation in the box.
5. Check that the new Source appears correctly in the Overview dashboard.

<b>Important:</b> Each WEEF box uses its own formulas. Creating a new box does not automatically copy formulas into it. The Used, Remaining, and Total formulas must be added or adjusted for every new grant.

Also ensure any relevant chart ranges and dashboard dropdowns include the new grant.

## 4. Official WEEF Records and Reconciliation

The spreadsheet <b>"WEEF Allocation Public Balances - Updated Weekly"</b> is UW Orbital's official record of WEEF allocations and expenditures.

Despite its name, it is <b>not actually updated weekly</b>.

Our internal tracker may sometimes disagree with this document because of missing historical expenses, estimates, or delays in recording transactions.

<b>Whenever the two records disagree, the official WEEF record takes priority.</b>

The internal spreadsheet should be updated to agree with the official WEEF figures, particularly the amounts spent and remaining.

When correcting a discrepancy:

1. Identify which allocation differs.
2. Check whether transactions are missing, estimated, duplicated, or incorrectly assigned.
3. Correct the relevant expense records where possible.
4. If an adjustment is necessary, document its reason clearly.
5. Verify that the updated allocation and grant totals match the official record.

Do not simply overwrite automated Used or Remaining formulas with fixed numbers, as doing so will prevent future purchases from updating the balances correctly.

## 5. Updating the Bank Account

When the monthly university balance email arrives:

1. Open <b>Historical bank balance</b>.
2. Enter the statement date in column A.
3. Enter the reported balance in column B.

The spreadsheet automatically retrieves the latest balance and subtracts subsequent expenses assigned to <code>BANK</code>.

The corresponding Bank account row in the Income sheet updates automatically.

<b>Do not record the monthly bank balance as new income.</b> The balance represents money already held, not additional funding received.

## 6. Using the Overview Dashboard

The Overview sheet summarizes funding availability, approaching expiry dates, WEEF allocations, and overall financial activity.

Charts and calculations update automatically based on entries in the Income and Expense sheets.

When viewing a WEEF grant, select the appropriate shorthand Source from the dropdown.

Do not manually overwrite chart calculations or their supporting formulas.

---

## Additional Notes and Limitations

- <b>Historical records:</b> Some historical transactions are incomplete or missing. Older spending and remaining balances may therefore be unreliable.
- <b>Estimates:</b> Always flag new purchases as estimates, then replace them with confirmed amounts when reimbursements or final charges are processed. Do not leave estimates lying around.
- <b>Official WEEF records:</b> The official WEEF balance sheet is authoritative. Reconcile discrepancies rather than assuming the internal tracker is correct.
- <b>Funding restrictions:</b> Money remaining in a grant is not necessarily available for any purchase. Verify eligibility before assigning an expense.
- <b>Overspending:</b> Individual WEEF allocations may show negative balances when spending exceeds their allocation. Overall grant limits and WEEF restrictions still apply.
- <b>Bank balances:</b> The estimated bank balance deducts recorded purchases after the latest statement but does not automatically include new deposits between statements.
- <b>Formula protection:</b> Do not overwrite calculated cells, modify existing Funding IDs without checking associated expenses, or delete supporting dashboard formulas.

<b>The three most important responsibilities are to record purchases promptly, resolve estimates once final amounts are confirmed, and keep WEEF balances consistent with the official records.</b>