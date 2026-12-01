# blik_one_click

Information used to pay using BLIK one-click flow.

```jsonc
{
  "auth_code": "string",  // string, optional, minLength: 6, maxLength: 6, pattern: "^[0-9]{6}$", The 6-digit code used to authenticate a consumer within BLIK.
  "consumer_reference": "string",  // string, required, minLength: 3, maxLength: 64, pattern: "^[ -~]{3,64}$", The merchant generated, unique reference serving as a primary identifier for accounts connected between Blik and a merchant.
  "alias_label": "string",  // string, optional, minLength: 8, maxLength: 35, pattern: "^[ -~]{8,35}$", A bank defined identifier used as a display name to allow the payer to differentiate between multiple registered bank accounts.
  "alias_key": "string"  // string, optional, minLength: 1, maxLength: 19, pattern: "^[0-9]+$", A Blik-defined identifier for a specific Blik-enabled bank account that is associated with a given merchant. Used only in conjunction with a Consumer Reference.
}
```
