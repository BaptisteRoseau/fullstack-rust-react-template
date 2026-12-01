# blik

Information used to pay using BLIK.

```jsonc
{
  "name": "string",  // string, optional
  "country_code": "string",  // string, optional
  "email": "string",  // string, optional
  "one_click": {
    "consumer_reference": "string"  // string, optional, minLength: 3, maxLength: 64, pattern: "^[ -~]{3,64}$", The merchant generated, unique reference serving as a primary identifier for accounts connected between Blik and a merchant.
  }
}
```
