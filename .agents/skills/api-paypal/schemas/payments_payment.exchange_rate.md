# payments_payment.exchange_rate

The exchange rate that determines the amount to convert from one currency to
another currency.

```jsonc
{
  "source_currency": "string",  // string, optional
  "target_currency": "string",  // string, optional
  "value": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The target currency amount. Equivalent to one unit of the source currency. Formatted as integer or decimal value with one to 15 digits to the right of the decimal point.
}
```
