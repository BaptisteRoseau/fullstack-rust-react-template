# CustomerPaymentMethod

Represents a customer payment method entity.

```jsonc
{
  "id": "string",  // string, required
  "customer_id": "string",  // string, required, Paddle ID of the customer that this payment method is saved for, prefixed with `ctm_`.
  "address_id": "string",  // string, required, Paddle ID of the address for this payment method, prefixed with `add_`.
  "type": "string",  // string, required, Type of payment method saved.
  "card": null,  // any, required, Information about the credit or debit card saved. `null` unless `type` is `card`.
  "paypal": null,  // any, required, Information about the PayPal payment method saved. `null` unless `type` is `paypal`.
  "underlying_details": null,  // any, optional
  "south_korea_local_card": null,  // any, required, Information about the Korean payment method used to pay. `null` unless `type` is `south_korea_local_card`.
  "origin": "string",  // string, required, Describes how this payment method was saved.
  "saved_at": "string",  // string, required
  "updated_at": "string"  // string, required
}
```
