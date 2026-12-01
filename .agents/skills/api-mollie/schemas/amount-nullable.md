# amount-nullable

In v2 endpoints, monetary amounts are represented as objects with a `currency`
and `value` field.

```jsonc
{
  "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
  "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
}
```
