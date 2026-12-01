# Amount

```jsonc
{
  "currency": "string",  // string, required, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes#currency-codes) of the amount.
  "value": 0  // integer (int64), required, The numeric value of the amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes#minor-units).
}
```
