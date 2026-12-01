# vault_payment_tokens.card_verification_details

Card Verification details including the authorization details and 3D SECURE
details.

```jsonc
{
  "network_transaction_id": "string",  // string, optional, minLength: 1, maxLength: 1024, pattern: "^[a-zA-Z0-9-_@.:&+=*^'~#!$%()]+$", DEPRECATED. This field is DEPRECATED. Please find the network transaction id data in the 'id' field under the 'network_transaction_reference' object instead of the 'verification' object.
  "date": "string",  // string, optional, minLength: 4, maxLength: 4, pattern: "^[0-9]+$", DEPRECATED. This field is DEPRECATED. Please find the date data in the 'date' field under the 'network_transaction_reference' object instead of the 'verification' object.
  "network": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "EFTPOS", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
  "time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "amount": {
    "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "processor_response": {
    "avs_code": "A",  // string, optional, enum: "A", "B", "C", "D", "E", "F", "G", "I", "M", "N", "P", "R", "S", "U", "W", "X", "Y", "Z", "Null", "0", "1", "2", "3", "4", The address verification code for Visa, Discover, Mastercard, or American Express transactions.
    "cvv_code": "E"  // string, optional, enum: "E", "I", "M", "N", "P", "S", "U", "X", "All others", "0", "1", "2", "3", "4", The card verification value code for for Visa, Discover, Mastercard, or American Express.
  },
  "three_d_secure": null  // any, optional, DEPRECATED. This field is DEPRECATED. Please find the 3D secure authentication data in the 'three_d_secure' object under the 'authentication_result' object instead of the 'verification' object.
}
```
