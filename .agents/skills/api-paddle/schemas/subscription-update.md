# SubscriptionUpdate

Represents a subscription entity when updating subscriptions.

```jsonc
{
  "customer_id": "string",  // string, optional, Paddle ID of the customer that this subscription is for, prefixed with `ctm_`. Include to change the customer for a subscription.
  "address_id": "string",  // string, optional, Paddle ID of the address that this subscription is for, prefixed with `add_`. Include to change the address for a subscription.
  "business_id": null,  // any, optional, Paddle ID of the business that this subscription is for, prefixed with `biz_`. Include to change the business for a subscription.
  "currency_code": "string",  // string, optional, Supported three-letter ISO 4217 currency code. Include to change the currency that a subscription bills in. When changing `collection_mode` to `manual`, you may need to change currency code to `USD`, `EUR`, or `GBP`.
  "next_billed_at": "string",  // string, optional, RFC 3339 datetime string of when this subscription is next scheduled to be billed. Include to change the next billing date.
  "discount": null,  // any, optional, Details of the discount applied to this subscription. Include to add a discount to a subscription. `null` to remove a discount.
  "collection_mode": "string",  // string, optional, How payment is collected for transactions created for this subscription. `automatic` for checkout, `manual` for invoices.
  "billing_details": null,  // any, optional, Details for invoicing. Required if `collection_mode` is `manual`. `null` if changing `collection_mode` to `automatic`.
  "scheduled_change": null,  // null, optional, Change that's scheduled to be applied to a subscription. When updating, you may only set to `null` to remove a scheduled change. Use the pause subscription, cancel subscription, and resume subscription operations to create scheduled changes.
  "items": [  // array of SubscriptionUpdateItems, optional
    null
  ],
  "custom_data": null,  // any, optional, Your own structured key-value data.
  "proration_billing_mode": "prorated_immediately",  // string, optional, enum: "prorated_immediately", "prorated_next_billing_period", "full_immediately", "full_next_billing_period", "do_not_bill", How Paddle should handle proration calculation for changes made to a subscription or its items. Required when making changes that impact billing.  For automatically-collected subscriptions, responses may take longer than usual if a proration billing mode that collects for payment immediately is used.
  "on_payment_failure": "prevent_change"  // string, optional
}
```
