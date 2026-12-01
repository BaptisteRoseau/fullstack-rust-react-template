# AdjustmentTaxRatesUsed

List of tax rates applied for this adjustment.

```jsonc
{
  "tax_rate": "string",  // string, required, Rate used to calculate tax for this adjustment.
  "totals": {
    "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
    "tax": "string",  // string, required, Total tax on the subtotal.
    "total": "string"  // string, required, Total after tax.
  }
}
```
