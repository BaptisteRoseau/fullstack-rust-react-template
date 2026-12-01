# CheckoutSessionThreeDS2RequestData

```jsonc
{
  "homePhone": {
    "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
    "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
  },
  "mobilePhone": {
    "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
    "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
  },
  "threeDSRequestorChallengeInd": "01",  // string, optional, enum: "01", "02", "03", "04", "05", "06", Indicates whether a challenge is requested for this transaction. Possible values: \* **01** — No preference \* **02** — No challenge requested \* **03** — Challenge requested (3DS Requestor preference) \* **04** — Challenge requested (Mandate) \* **05** — No challenge (transactional risk analysis is already performed) \* **06** — Data Only
  "workPhone": {
    "cc": "string",  // string, optional, minLength: 1, maxLength: 3, Country code. Length: 1–3 digits.
    "subscriber": "string"  // string, optional, maxLength: 15, Subscriber number. Length: 4-15  digits.
  }
}
```
