# payments_payment.supplementary_data

The supplementary data.

```jsonc
{
  "related_ids": {
    "order_id": "string",  // string, optional, minLength: 1, maxLength: 20, pattern: "^[A-Z0-9]+$", Order ID related to the resource.
    "authorization_id": "string",  // string, optional, minLength: 1, maxLength: 20, pattern: "^[A-Z0-9]+$", Authorization ID related to the resource.
    "capture_id": "string"  // string, optional, minLength: 1, maxLength: 20, pattern: "^[A-Z0-9]+$", Capture ID related to the resource.
  }
}
```
