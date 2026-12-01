# SubscriptionNextTransaction

Preview of the next transaction for this subscription. May include prorated
charges that aren't yet billed and one-time charges. `null` if the subscription
is scheduled to cancel or pause.

```jsonc
{
  "billing_period": {
    "starts_at": "string",  // string, format: date-time, required, RFC 3339 datetime string of when this period starts.
    "ends_at": "string"  // string, format: date-time, required, RFC 3339 datetime string of when this period ends.
  },
  "details": {
    "tax_rates_used": [  // array of TransactionPreviewDetailsTaxRatesUsedItem, required
      {
        "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction preview.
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
    "line_items": [  // array of TransactionPreviewLineItem, required
      {
        "price_id": null,  // any, required, Paddle ID for the price related to this transaction line item, prefixed with `pri_`. The value is null for custom prices being previewed.
        "quantity": 0,  // integer, required, Quantity of this transaction line item.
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
          "id": null,  // any, required, Unique Paddle ID for this product, prefixed with `pro_`. The value is null for custom products being previewed.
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
        "proration": null  // any, required, How proration was calculated for this item.
      }
    ]
  },
  "adjustments": [  // array of AdjustmentPreview, required
    {
      "transaction_id": "string",  // string, required, Paddle ID for this transaction entity that this adjustment relates to, prefixed with `txn_`.
      "items": [  // array of AdjustmentItem, required
        {
          "item_id": "string",  // string, required, Paddle ID for the transaction item that this adjustment item relates to, prefixed with `txnitm_`.
          "type": "string",  // string, required, Type of adjustment for this transaction item. `tax` adjustments are automatically created by Paddle. Include `amount` when creating a `partial` adjustment.
          "amount": null,  // any, required, Amount adjusted for this transaction item. Required when item `type` is `partial`.
          "proration": null,  // any, required, How proration was calculated for this adjustment item.
          "totals": {
            "subtotal": "string",  // string, required, Amount multiplied by quantity.
            "tax": "string",  // string, required, Total tax on the subtotal.
            "total": "string"  // string, required, Total after tax.
          }
        }
      ],
      "totals": {
        "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string",  // string, required, Total after tax.
        "fee": "string",  // string, required, Total fee taken by Paddle for this adjustment.
        "retained_fee": "string",  // string, optional, Paddle fees retained for this adjustment.
        "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned.
        "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for this adjustment.
      }
    }
  ]
}
```
