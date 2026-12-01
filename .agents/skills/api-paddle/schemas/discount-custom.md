# DiscountCustom

Represents a discount entity for a custom, non-catalog discount.

```jsonc
{
  "description": "string",  // string, required, minLength: 1, maxLength: 500, Short description for this discount for your reference. Not shown to customers.
  "type": "string",  // string, required, Type of discount. Determines how this discount impacts the checkout or transaction total.
  "amount": "string",  // string, required, Amount to discount by. For `percentage` discounts, must be an amount between `0.01` and `100`. For `flat` and `flat_per_seat` discounts, amount in the lowest denomination for a currency.
  "recur": false,  // boolean, optional, Whether this discount applies for multiple subscription billing periods (`true`) or not (`false`). If omitted, defaults to `false`.
  "maximum_recurring_intervals": null,  // any, optional, min: 1, Number of subscription billing periods that this discount recurs for. Requires `recur`. `null` if this discount recurs forever.  Subscription renewals, midcycle changes, and one-time charges billed to a subscription aren't considered a redemption. `times_used` is not incremented in these cases.
  "custom_data": null,  // any, optional, Your own structured key-value data.
  "restrict_to": null  // any, optional, Product or price IDs that this discount is for. When including a product ID, all prices for that product can be discounted. `null` if this discount applies to all products and prices.
}
```
