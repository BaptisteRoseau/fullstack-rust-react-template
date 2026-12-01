# reporting_transactions.checkout_option_list

An array of checkout options. Each option has a name and value.

```jsonc
[
  {
    "checkout_option_name": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option name, such as `color` or `texture`.
    "checkout_option_value": "string"  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option value. For example, the checkout option `color` might be `blue` or `red` while the checkout option `texture` might be `smooth` or `rippled`.
  }
]
```
