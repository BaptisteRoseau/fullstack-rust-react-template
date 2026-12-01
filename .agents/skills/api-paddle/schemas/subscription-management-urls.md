# SubscriptionManagementUrls

Customer portal deep links for this subscription.

Authenticated links are only returned when your API key has Customer portal
session (Write) permission. For security, the `token` appended to authenticated
links is temporary. You shouldn't store them.

```jsonc
{
  "update_payment_method": null,  // any, format: uri, required, Link to the page for this subscription in the customer portal with the payment method update form pre-opened. Use as part of workflows to let customers update their payment details. `null` for manually-collected subscriptions.
  "cancel": "string",  // string, format: uri, required, Link to the page for this subscription in the customer portal with the subscription cancellation form pre-opened. Use as part of cancel subscription workflows.
  "view_subscription": "string"  // string, format: uri, required, Link to the page for this subscription in the customer portal, with no form pre-opened. Use to let customers manage the subscription themselves rather than sending them into one specific action.
}
```
