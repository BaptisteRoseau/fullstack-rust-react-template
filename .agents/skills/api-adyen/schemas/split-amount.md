# SplitAmount

```jsonc
{
  "currency": "string",  // string, optional, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes). By default, this is the original payment currency.
  "value": 0  // integer (int64), required, The value of the split amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes).
}
```
