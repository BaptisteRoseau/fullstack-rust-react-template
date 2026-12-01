# billing_subscriptions.subscription_status

The subscription status details.

```jsonc
{
  "status": "APPROVAL_PENDING",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "APPROVAL_PENDING", "APPROVED", "ACTIVE", "SUSPENDED", "CANCELLED", "EXPIRED", The status of the subscription.
  "status_change_note": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^.*$", The reason or notes for the status of the subscription.
  "status_update_time": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
}
```
