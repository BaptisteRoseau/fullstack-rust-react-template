# TransactionPreviewDetailsTaxRatesUsedItem

```jsonc
{
  "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction preview.
  "totals": {
    "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
    "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
    "tax": "string",  // string, required, Total tax on the subtotal.
    "total": "string"  // string, required, Total after discount and tax.
  }
}
```
