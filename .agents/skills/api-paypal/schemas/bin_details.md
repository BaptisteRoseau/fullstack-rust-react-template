# bin_details

Bank Identification Number (BIN) details used to fund a payment.

```jsonc
{
  "bin": "string",  // string, optional, minLength: 1, maxLength: 25, pattern: "^[0-9]+$", The Bank Identification Number (BIN) signifies the number that is being used to identify the granular level details (except the PII information) of the card.
  "issuing_bank": "string",  // string, optional, minLength: 1, maxLength: 64, pattern: "^[\S\s]*$", The issuer of the card instrument.
  "bin_country_code": "string",  // string, optional
  "products": [  // array of string, optional
    "string"
  ]
}
```
