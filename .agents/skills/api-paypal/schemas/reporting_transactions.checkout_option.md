# reporting_transactions.checkout_option

A checkout option as a name-and-value pair.

```jsonc
{
  "checkout_option_name": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option name, such as `color` or `texture`.
  "checkout_option_value": "string"  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option value. For example, the checkout option `color` might be `blue` or `red` while the checkout option `texture` might be `smooth` or `rippled`.
}
```
