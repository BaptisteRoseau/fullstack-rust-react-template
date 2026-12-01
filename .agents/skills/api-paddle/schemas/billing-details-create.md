# BillingDetailsCreate

Details for invoicing. Required if `collection_mode` is `manual`.

```jsonc
{
  "enable_checkout": false,  // boolean, optional, Whether the related transaction may be paid using Paddle Checkout. If omitted when creating a transaction, defaults to `false`.
  "purchase_order_number": "string",  // string, optional, maxLength: 100, Customer purchase order number. Appears on invoice documents.
  "additional_information": null,  // any, optional, maxLength: 1500, Notes or other information to include on this invoice. Appears on invoice documents.
  "payment_terms": {
    "interval": "string",  // string, required, Unit of time.
    "frequency": 0  // integer, required, min: 1, Amount of time.
  }
}
```
