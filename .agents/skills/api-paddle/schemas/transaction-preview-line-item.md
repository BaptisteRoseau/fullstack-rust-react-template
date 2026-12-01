# TransactionPreviewLineItem

Information about line items for this transaction preview. Different from
transaction preview `items` as they include totals calculated by Paddle.
Considered the source of truth for line item totals.

```jsonc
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
```
