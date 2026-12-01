# billing_subscriptions.bin_details

Bank Identification Number (BIN) details used to fund a payment.

```jsonc
{
  "bin": "string",  // string, optional, minLength: 1, maxLength: 25, pattern: "^[0-9]+$", The Bank Identification Number (BIN) signifies the number that is being used to identify the granular level details (except the PII information) of the card.
  "issuing_bank": "string",  // string, optional, minLength: 1, maxLength: 64, The issuer of the card instrument.
  "bin_country_code": "string",  // string, format: ppaas_common_country_code_v2, optional, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
  "products": [  // array of billing_subscriptions.products, optional
    "string"
  ]
}
```
