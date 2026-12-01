# vault_payment_tokens.definitions-payment_source

The payment method to vault with the instrument details.

```jsonc
{
  "card": {
    "name": "string",  // string, optional, minLength: 1, maxLength: 300, pattern: "^.{1,300}$", The card holder's name as it appears on the card.
    "number": "string",  // string, optional, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", The primary account number (PAN) for the payment card.
    "expiry": "string",  // string, optional, minLength: 7, maxLength: 7, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])$", The year and month, in ISO-8601 `YYYY-MM` date format. See [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
    "security_code": "string",  // string, optional, minLength: 3, maxLength: 4, pattern: "^[0-9]{3,4}$", The three- or four-digit security code of the card. Also known as the CVV, CVC, CVN, CVE, or CID. This parameter cannot be present in the request when `payment_initiator=MERCHANT`.
    "brand": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "EFTPOS", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
    "billing_address": {
      "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
      "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
      "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
      "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
      "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
      "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
    },
    "network_transaction_reference": null  // any, optional
  },
  "token": {
    "id": "string",  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9A-Za-z_-]+$", The PayPal-generated ID for the token.
    "type": "SETUP_TOKEN"  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_-]+$", enum: "SETUP_TOKEN", The tokenization method that generated the ID.
  }
}
```
