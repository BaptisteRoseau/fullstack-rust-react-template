# Discount

Represents a discount entity.

```jsonc
{
  "id": "string",  // string, required
  "status": "active",  // string, required
  "description": "string",  // string, required, minLength: 1, maxLength: 500, Short description for this discount for your reference. Not shown to customers.
  "enabled_for_checkout": true,  // boolean, required, Whether this discount can be redeemed by customers at checkout (`true`) or not (`false`).
  "code": null,  // any, required, Unique code that customers can use to redeem this discount at checkout. Not case-sensitive.
  "type": "flat",  // string, required, enum: "flat", "flat_per_seat", "percentage", Type of discount. Determines how this discount impacts the checkout or transaction total.
  "mode": "standard",  // string, required
  "amount": "string",  // string, required, Amount to discount by. For `percentage` discounts, must be an amount between `0.01` and `100`. For `flat` and `flat_per_seat` discounts, amount in the lowest denomination for a currency.
  "currency_code": null,  // any, required, Supported three-letter ISO 4217 currency code. Required where discount type is `flat` or `flat_per_seat`.
  "recur": false,  // boolean, required, Whether this discount applies for multiple subscription billing periods (`true`) or not (`false`).
  "maximum_recurring_intervals": null,  // any, required, min: 1, Number of subscription billing periods that this discount recurs for. Requires `recur`. `null` if this discount recurs forever.  Subscription renewals, midcycle changes, and one-time charges billed to a subscription aren't considered a redemption. `times_used` is not incremented in these cases.
  "usage_limit": null,  // any, required, min: 1, Maximum number of times this discount can be redeemed. This is an overall limit for this discount, rather than a per-customer limit. `null` if this discount can be redeemed an unlimited amount of times.  Paddle counts a usage as a redemption on a checkout, transaction, or the initial application against a subscription. Transactions created for subscription renewals, midcycle changes, and one-time charges aren't considered a redemption.  Paddle checks this limit when a discount is applied to a checkout or transaction, comparing it against `times_used` at that moment. As `times_used` only increments when a transaction completes, checkouts that are open at the same time can each pass this check, so in some cases a discount may be redeemed more times than this limit allows.
  "restrict_to": null,  // any, required, Product or price IDs that this discount is for. When including a product ID, all prices for that product can be discounted. `null` if this discount applies to all products and prices.
  "expires_at": null,  // any, required, RFC 3339 datetime string of when this discount expires. Discount can no longer be redeemed after this date has elapsed. `null` if this discount can be redeemed forever.  Expired discounts can't be redeemed against transactions or checkouts, but can be applied when updating subscriptions.
  "custom_data": null,  // any, required
  "times_used": 0,  // integer, required, How many times this discount has been redeemed. Automatically incremented by Paddle.  Paddle counts a usage as a redemption on a checkout, transaction, or subscription. Transactions created for subscription renewals, midcycle changes, and one-time charges aren't considered a redemption.  Incremented when a transaction completes, rather than when a discount is applied to a checkout. See `usage_limit` for how this affects enforcement of the limit.
  "discount_group_id": null,  // any, required, Paddle ID for the discount group related to this discount, prefixed with `dsg_`. `null` if not in a discount group.
  "created_at": "string",  // string, required
  "updated_at": "string",  // string, required
  "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
}
```
