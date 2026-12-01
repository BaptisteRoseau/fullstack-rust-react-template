# recurring-line-item

```jsonc
{
  "description": "Gym subscription",  // string, optional, A description of the recurring item. If not present, the main description of the item will be used.
  "interval": "12 months",  // string, required, pattern: "^(\d+) (days?|weeks?|months?)$", Cadence unit of the recurring item. For example: `12 months`, `52 weeks` or `365 days`.  Possible values: `... days`, `... weeks`, `... months`.
  "amount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "times": 1,  // integer, optional, Total number of charges for the subscription to complete. Leave empty for ongoing subscription.
  "startDate": "2024-12-12"  // array[string, null], optional, The start date of the subscription if it does not start right away (format `YYYY-MM-DD`)
}
```
