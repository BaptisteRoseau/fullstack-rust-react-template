# billing_subscriptions.card_verification

The API caller can opt in to verify the card through PayPal offered verification
services (e.g. Smart Dollar Auth, 3DS).

```jsonc
{
  "method": "SCA_ALWAYS"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "SCA_ALWAYS", "SCA_WHEN_REQUIRED", "3D_SECURE", "AVS_CVV", The method used for card verification.
}
```
