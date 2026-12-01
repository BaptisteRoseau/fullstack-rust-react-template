# google_pay_decrypted_token_data

Details shared by Google for the merchant to be shared with PayPal. This is
required to process the transaction using the Google Pay payment method.

```jsonc
{
  "message_id": "string",  // string, optional, minLength: 1, maxLength: 250, pattern: "^.*$", A unique ID that identifies the message in case it needs to be revoked or located at a later time.
  "message_expiration": "string",  // string, optional, minLength: 13, maxLength: 13, pattern: "^\d{13}$", Date and time at which the message expires as UTC milliseconds since epoch. Integrators should reject any message that's expired.
  "payment_method": "CARD",  // string, required, enum: "CARD", The type of the payment credential. Currently, only CARD is supported.
  "card": {
    "name": "string",  // string, optional, minLength: 1, maxLength: 300, pattern: "^.{1,300}$", The card holder's name as it appears on the card.
    "number": "string",  // string, required, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", The primary account number (PAN) for the payment card.
    "expiry": "string",  // string, required
    "last_digits": "string",  // string, optional, minLength: 2, maxLength: 4, pattern: "^[0-9]{2,4}$", The last digits of the payment card.
    "type": "string",  // string, optional
    "brand": "string",  // string, optional
    "billing_address": {
      "address_line_1": "string",  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
      "address_line_2": "string",  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", The second line of the address, for example, a suite or apartment number.
      "address_line_3": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The third line of the address, if needed. Examples include a street complement for Brazil, direction text, such as `next to Walmart`, or a landmark in an Indian address.
      "admin_area_4": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The neighborhood, ward, or district. This is smaller than `admin_area_level_3` or `sub_locality`. Value is:<ul><li>The postal sorting code that is used in Guernsey and many French territories, such as French Guiana.</li><li>The fine-grained administrative levels in China.</li></ul>
      "admin_area_3": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The sub-locality, suburb, neighborhood, or district. This is smaller than `admin_area_level_2`. Value is:<ul><li>Brazil. Suburb, *bairro*, or neighborhood.</li><li>India. Sub-locality or district. Street name information isn't always available, but a sub-locality or district can be a very small area.</li></ul>
      "admin_area_2": "string",  // string, optional, minLength: 0, maxLength: 120, pattern: "^[\S\s]*$", A city, town, or village. Smaller than `admin_area_level_1`.
      "admin_area_1": "string",  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
      "postal_code": "string",  // string, optional, minLength: 0, maxLength: 60, pattern: "^[\S\s]*$", The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
      "country_code": "string",  // string, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      "address_details": {
        "street_number": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The street number.
        "street_name": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The street name. Just `Drury` in `Drury Lane`.
        "street_type": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The street type. For example, avenue, boulevard, road, or expressway.
        "delivery_service": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The delivery service. Post office box, bag number, or post office name.
        "building_name": "string",  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", A named locations that represents the premise. Usually a building name or number or collection of buildings with a common name or number. For example, <code>Craven House</code>.
        "sub_building": "string"  // string, optional, minLength: 0, maxLength: 100, pattern: "^[\S\s]*$", The first-order entity below a named building or location that represents the sub-premise. Usually a single building within a collection of buildings with a common name. Can be a flat, story, floor, room, or apartment.
      }
    }
  },
  "authentication_method": "PAN_ONLY",  // string, required, enum: "PAN_ONLY", "CRYPTOGRAM_3DS", Authentication Method which is used for the card transaction.
  "cryptogram": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^[\S\s]*$", Base-64 cryptographic identifier used by card schemes to validate the token verification result. This is a conditionally required field if authentication_method is CRYPTOGRAM_3DS.
  "eci_indicator": "string"  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", Electronic Commerce Indicator may not always be present. It is only returned for tokens on the Visa card network. This value is passed through in the payment authorization request.
}
```
