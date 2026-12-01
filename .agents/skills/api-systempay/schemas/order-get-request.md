# OrderGetRequest

Get a transaction list from an orderId

```jsonc
{
  "orderId": "string",  // string, required, maxLength: 64, order reference defined by the merchant
  "operationType": "CREDIT"  // string, optional, minLength: 5, maxLength: 12, enum: "CREDIT", "DEBIT", "VERIFICATION", accounting operation type
}
```
