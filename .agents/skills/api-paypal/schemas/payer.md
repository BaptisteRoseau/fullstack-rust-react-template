# payer

The customer who approves and pays for the order. The customer is also known as
the payer.

```jsonc
{
  "email_address": "string",  // string, optional
  "payer_id": "string",  // string, optional
  "name": {
    "prefix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the party's name.
    "given_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's given, or first, name.
    "surname": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
    "middle_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
    "suffix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The suffix for the party's name.
    "full_name": "string"  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", When the party is a person, the party's full name.
  },
  "phone": {
    "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
    "phone_number": {
      "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
    }
  },
  "birth_date": "string",  // string, optional
  "tax_info": {
    "tax_id": "string",  // string, required, minLength: 1, maxLength: 14, pattern: "^.*([a-zA-Z0-9]).*$", The customer's tax ID value.
    "tax_id_type": "BR_CPF"  // string, required, enum: "BR_CPF", "BR_CNPJ", The customer's tax ID type.
  },
  "address": {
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
}
```
