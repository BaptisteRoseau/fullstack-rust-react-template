# AdjustmentTaxMode

Whether the amounts to be adjusted are inclusive or exclusive of tax. If
`internal`, adjusted amounts are considered to be inclusive of tax. If
`external`, Paddle calculates the tax and adds it to the amounts provided.

Only valid for adjustments where the `type` is `partial`.

If omitted, defaults to `internal`.

```jsonc
"external"  // string, enum: "external", "internal", Whether the amounts to be adjusted are inclusive or exclusive of tax. If `internal`, adjusted amounts are considered to be inclusive of tax. If `external`, Paddle calculates the tax and adds it to the amounts provided.  Only valid for adjustments where the `type` is `partial`.  If omitted, defaults to `internal`.
```
