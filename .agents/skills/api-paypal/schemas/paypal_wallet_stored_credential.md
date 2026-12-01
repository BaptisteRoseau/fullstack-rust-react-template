# paypal_wallet_stored_credential

Provides additional details to process a payment using the PayPal wallet billing
agreement or a vaulted payment method that has been stored or is intended to be
stored.

```jsonc
{
  "payment_initiator": "CUSTOMER",  // string, required, enum: "CUSTOMER", "MERCHANT", The person or party who initiated or triggered the payment.
  "charge_pattern": "string",  // string, optional
  "usage_pattern": "IMMEDIATE",  // string, optional, enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", "SUBSCRIPTION_PREPAID", "SUBSCRIPTION_POSTPAID", "UNSCHEDULED_PREPAID", "UNSCHEDULED_POSTPAID", "INSTALLMENT_PREPAID", "INSTALLMENT_POSTPAID", Expected business/pricing model for the billing agreement.
  "usage": "FIRST"  // string, optional, enum: "FIRST", "SUBSEQUENT", "DERIVED", Indicates if this is a `first` or `subsequent` payment using a stored payment source (also referred to as stored credential or card on file).
}
```
