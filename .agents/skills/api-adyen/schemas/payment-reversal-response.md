# PaymentReversalResponse

```jsonc
{
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "paymentPspReference": "string",  // string, required, The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment to reverse.
  "pspReference": "string",  // string, required, Adyen's 16-character reference associated with the reversal request.
  "reference": "string",  // string, optional, Your reference for the reversal request.
  "status": "received"  // string, required, enum: "received", The status of your request. This will always have the value **received**.
}
```
