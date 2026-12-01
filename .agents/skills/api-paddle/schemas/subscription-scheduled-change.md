# SubscriptionScheduledChange

Change that's scheduled to be applied to a subscription. Use the pause
subscription, cancel subscription, and resume subscription operations to create
scheduled changes. `null` if no scheduled changes.

```jsonc
{
  "action": "string",  // string, required, Kind of change that's scheduled to be applied to this subscription.
  "effective_at": "string",  // string, required, RFC 3339 datetime string of when this scheduled change takes effect.
  "resume_at": null  // any, required, RFC 3339 datetime string of when a paused subscription should resume. Only used for `pause` scheduled changes.
}
```
