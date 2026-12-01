# SubscriptionConsentRequirement

Represents a specific condition under which explicit customer consent is, or
was, mandated for a subscription renewal.

```jsonc
{
  "id": "string",  // string, required, pattern: "^subconreq_[a-z\d]{26}$", Unique Paddle ID for this subscription consent requirement entity, prefixed with `subconreq_`.
  "requirement": "string",  // string, required, Type of consent required for successful renewal.
  "status": "string",  // string, required, Status of this consent requirement.
  "created_at": "string",  // string, required
  "consent_period": null,  // any, required, Period during which consent for this subscription can be granted. `null` if there is no `next_billed_at` or the consent requirement does not apply to the current billing period.
  "granted_at": null,  // any, required, RFC 3339 datetime string of when the customer granted their consent. `null` if not yet granted.
  "voided_at": null  // any, required, RFC 3339 datetime string of when consent was voided or no longer required. `null` if not voided.
}
```
