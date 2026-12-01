# TransactionDetails

Calculated totals for a transaction, including proration, discounts, tax, and
currency conversion. Considered the source of truth for totals on a transaction.

```jsonc
{
  "tax_rates_used": [  // array of TransactionDetailsTaxRatesUsedItem, required
    {
      "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction.
      "totals": {
        "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
        "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string"  // string, required, Total after discount and tax.
      }
    }
  ],
  "totals": {
    "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
    "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
    "tax": "string",  // string, required, Total tax on the subtotal.
    "total": "string",  // string, required, Total after discount and tax.
    "credit": "string",  // string, required, Total credit applied to this transaction. This includes credits applied using a customer's credit balance and adjustments to a `billed` transaction.
    "credit_to_balance": "string",  // string, required, Additional credit generated from negative `details.line_items`. This credit is added to the customer balance.
    "balance": "string",  // string, required, Total due on a transaction after credits and any payments.
    "grand_total": "string",  // string, required, Total due on a transaction after credits but before any payments.
    "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
    "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
    "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the Paddle fee. `null` until the transaction is `completed` and the fee is processed.
    "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
  },
  "adjusted_totals": {
    "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
    "tax": "string",  // string, required, Total tax on the subtotal.
    "total": "string",  // string, required, Total after tax.
    "grand_total": "string",  // string, required, Total due after credits but before any payments.
    "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
    "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
    "retained_fee": "string",  // string, required, Total Paddle fees retained for this adjustment.
    "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the fee. `null` until the transaction is `completed` and the fee is processed.
    "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
  },
  "payout_totals": null,  // any, required, Breakdown of the payout total for a transaction. `null` until the transaction is `completed`. Returned in your payout currency.
  "adjusted_payout_totals": null,  // any, required, Breakdown of the payout total for a transaction after adjustments. `null` until the transaction is `completed`.
  "line_items": [  // array of TransactionDetailsLineItem, required
    {
      "price_id": "string",  // string, required, Paddle ID for the price related to this transaction line item, prefixed with `pri_`.
      "quantity": 0,  // integer, required, Quantity of this transaction line item.
      "proration": null,  // any, required, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
      "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction line item.
      "unit_totals": {
        "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
        "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string"  // string, required, Total after discount and tax.
      },
      "totals": {
        "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
        "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string"  // string, required, Total after discount and tax.
      },
      "product": {
        "id": "string",  // string, required
        "name": "string",  // string, required, minLength: 1, maxLength: 200, Name of this product.
        "description": null,  // any, required, maxLength: 2048, Short description for this product.
        "type": "standard",  // string, required
        "tax_category": "digital-goods",  // string, required, enum: "digital-goods", "ebooks", "implementation-services", "professional-services", "saas", "software-programming-services", "standard", "training-services", "website-hosting", Tax category for this product. Used for charging the correct rate of tax. Selected tax category must be enabled on your Paddle account.
        "image_url": null,  // any, required, Image for this product. Included in the checkout and on some customer documents.
        "custom_data": null,  // any, required, Your own structured key-value data.
        "status": "active",  // string, required
        "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
        "created_at": "string",  // string, required
        "updated_at": "string"  // string, required
      },
      "id": "string"  // string, required
    }
  ]
}
```
