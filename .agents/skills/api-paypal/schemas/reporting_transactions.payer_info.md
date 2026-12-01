# reporting_transactions.payer_info

The payer information.

```jsonc
{
  "account_id": "string",  // string, optional, minLength: 1, maxLength: 13, pattern: "^[a-zA-Z0-9]*$", The PayPal` customer account ID.
  "email_address": "string",  // string, format: ppaas_common_email_address_v2, optional, minLength: 3, maxLength: 254, pattern: "^.+@[^"\-].+$", The internationalized email address.<blockquote><strong>Note:</strong> Up to 64 characters are allowed before and 255 characters are allowed after the <code>@</code> sign. However, the generally accepted maximum length for an email address is 254 characters. The pattern verifies that an unquoted <code>@</code> sign exists.</blockquote>
  "phone_number": {
    "country_code": "string",  // string, required, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
    "national_number": "string",  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
    "extension_number": "string"  // string, optional, minLength: 1, maxLength: 15, pattern: "^[0-9]{1,15}?$", The extension number.
  },
  "address_status": "string",  // string, optional, minLength: 1, maxLength: 1, pattern: "^[N|Y]$", The address status of the payer. Value is either:<ul><li><code>Y</code>. Verified.</li><li><code>N</code>. Not verified.</li></ul>
  "payer_status": "string",  // string, optional, minLength: 1, maxLength: 1, pattern: "^[N|Y]$", The status of the payer. Value is `Y` or `N`.
  "payer_name": {
    "prefix": "string",  // string, optional, maxLength: 140, The prefix, or title, to the party's name.
    "given_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's given, or first, name.
    "surname": "string",  // string, optional, maxLength: 140, When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
    "middle_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
    "suffix": "string",  // string, optional, maxLength: 140, The suffix for the party's name.
    "alternate_full_name": "string",  // string, optional, maxLength: 300, DEPRECATED. The party's alternate name. Can be a business name, nickname, or any other name that cannot be split into first, last name. Required when the party is a business.
    "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
  },
  "country_code": "string",  // string, format: ppaas_common_country_code_v2, optional, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/docs/integration/direct/rest/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
  "address": {
    "line1": "string",  // string, required, The first line of the address. For example, number or street.
    "line2": "string",  // string, optional, The second line of the address. For example, suite or apartment number.
    "city": "string",  // string, required, The city name.
    "state": "string",  // string, optional, The [code](/docs/api/reference/state-codes/) for a US state or the equivalent for other countries. Required for transactions if the address is in one of these countries: [Argentina](/docs/api/reference/state-codes/#argentina), [Brazil](/docs/api/reference/state-codes/#brazil), [Canada](/docs/api/reference/state-codes/#canada), [China](/docs/api/reference/state-codes/#china), [India](/docs/api/reference/state-codes/#india), [Italy](/docs/api/reference/state-codes/#italy), [Japan](/docs/api/reference/state-codes/#japan), [Mexico](/docs/api/reference/state-codes/#mexico), [Thailand](/docs/api/reference/state-codes/#thailand), or [United States](/docs/api/reference/state-codes/#usa). Maximum length is 40 single-byte characters.
    "country_code": "string",  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/docs/integration/direct/rest/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
    "postal_code": "string"  // string, optional, The postal code, which is the zip code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
  }
}
```
