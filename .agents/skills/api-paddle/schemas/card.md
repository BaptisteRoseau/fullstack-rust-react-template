# Card

Card metadata

```jsonc
{
  "type": "american_express",  // string, required, enum: "american_express", "diners_club", "discover", "jcb", "mada", "maestro", "mastercard", "union_pay", "unknown", "visa", Type of credit or debit card used to pay.
  "last4": "string",  // string, required, Last four digits of the card used to pay.
  "expiry_month": 0,  // integer, required, Month of the expiry date of the card used to pay.
  "expiry_year": 0,  // integer, required, Year of the expiry date of the card used to pay.
  "cardholder_name": "string"  // string, required, The name on the card used to pay.
}
```
