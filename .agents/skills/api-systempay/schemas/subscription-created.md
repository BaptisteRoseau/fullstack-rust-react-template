# SubscriptionCreated

a SubscriptionCreated object

```jsonc
{
  "subscriptionId": "string",  // string, required, maxLength: 64, subscription reference defined by the merchant
  "rrule": "string",  // string, optional, maxLength: 255, Description of the subscription rule.
  "amount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, amount. should be a positive integer (1234 for 12.34 euro)
  "currency": "string",  // string, format: currency, optional, minLength: 3, maxLength: 3, currency in ISO 4217 uppercase format. (EUR for euro, ...)
  "effectDate": "string",  // string, format: date-time, optional, minLength: 25, maxLength: 25, When the subscription starts
  "initialAmount": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 12, Amount of the first installments (in the smallest currency unit) if different from amount attribute
  "initialAmountNumber": 0,  // integer, optional, min: 0, minLength: 1, maxLength: 3, Installment number applied to initialAmount
  "_type": "string"  // string, required, maxLength: 255, object type name
}
```
