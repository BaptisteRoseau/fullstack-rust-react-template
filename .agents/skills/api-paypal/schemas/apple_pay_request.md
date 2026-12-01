# apple_pay_request

Information needed to pay using ApplePay.

```jsonc
{
  "id": "string",  // string, optional, minLength: 1, maxLength: 250, pattern: "^.*$", ApplePay transaction identifier, this will be the unique identifier for this transaction provided by Apple. The pattern is defined by an external party and supports Unicode.
  "name": "string",  // string, optional
  "email_address": "string",  // string, optional
  "phone_number": {
    "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
  },
  "decrypted_token": {
    "transaction_amount": {
      "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
    },
    "tokenized_card": {
      "id": "string",  // string, optional
      "name": "string",  // string, optional, minLength: 1, maxLength: 300, pattern: "^.{1,300}$", The card holder's name as it appears on the card.
      "number": "string",  // string, optional, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", The primary account number (PAN) for the payment card.
      "expiry": "string",  // string, optional
      "security_code": "string",  // string, optional, minLength: 3, maxLength: 4, pattern: "^[0-9]{3,4}$", The three- or four-digit security code of the card. Also known as the CVV, CVC, CVN, CVE, or CID. This parameter cannot be present in the request when `payment_initiator=MERCHANT`.
      "last_digits": "string",  // string, optional, minLength: 2, maxLength: 4, pattern: "^[0-9]{2,4}$", The last digits of the payment card.
      "card_type": "string",  // string, optional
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
      },
      "attributes": {
        "customer": {
          "id": "string",  // string, optional, minLength: 1, maxLength: 22, pattern: "^[0-9a-zA-Z_-]+$", The unique ID for a customer generated by PayPal.
          "email_address": "string",  // string, optional
          "phone": {
            "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
            "phone_number": {
              "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
            }
          },
          "name": {
            "prefix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the party's name.
            "given_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's given, or first, name.
            "surname": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
            "middle_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
            "suffix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The suffix for the party's name.
            "full_name": "string"  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", When the party is a person, the party's full name.
          },
          "merchant_customer_id": "string"  // string, optional, minLength: 1, maxLength: 64, pattern: "^[0-9a-zA-Z-_.^*$@#]+$", Merchants and partners may already have a data-store where their customer information is persisted. Use merchant_customer_id to associate the PayPal-generated customer.id to your representation of a customer.
        },
        "vault": {
          "store_in_vault": "ON_SUCCESS"  // string, optional, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
        },
        "verification": {
          "method": "SCA_ALWAYS"  // string, optional, enum: "SCA_ALWAYS", "SCA_WHEN_REQUIRED", "3D_SECURE", "AVS_CVV", The method used for card verification.
        }
      }
    },
    "device_manufacturer_id": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Apple Pay Hex-encoded device manufacturer identifier. The pattern is defined by an external party and supports Unicode.
    "payment_data_type": "3DSECURE",  // string, optional, enum: "3DSECURE", "EMV", Indicates the type of payment data passed, in case of Non China the payment data is 3DSECURE and for China it is EMV.
    "payment_data": {
      "cryptogram": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Online payment cryptogram, as defined by 3D Secure. The pattern is defined by an external party and supports Unicode.
      "eci_indicator": "string",  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", ECI indicator, as defined by 3- Secure. The pattern is defined by an external party and supports Unicode.
      "emv_data": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Encoded Apple Pay EMV Payment Structure used for payments in China. The pattern is defined by an external party and supports Unicode.
      "pin": "string"  // string, optional, minLength: 1, maxLength: 2000, pattern: "^.*$", Bank Key encrypted Apple Pay PIN. The pattern is defined by an external party and supports Unicode.
    }
  },
  "stored_credential": {
    "payment_initiator": "CUSTOMER",  // string, required, enum: "CUSTOMER", "MERCHANT", The person or party who initiated or triggered the payment.
    "payment_type": "ONE_TIME",  // string, required, enum: "ONE_TIME", "RECURRING", "UNSCHEDULED", Indicates the type of the stored payment_source payment.
    "usage": "FIRST",  // string, optional, enum: "FIRST", "SUBSEQUENT", "DERIVED", Indicates if this is a `first` or `subsequent` payment using a stored payment source (also referred to as stored credential or card on file).
    "previous_network_transaction_reference": {
      "id": "string",  // string, required, minLength: 9, maxLength: 36, pattern: "^[a-zA-Z0-9-_@.:&+=*^'~#!$%()]+$", Transaction reference id returned by the scheme. For Visa and Amex, this is the "Tran id" field in response. For MasterCard, this is the "BankNet reference id" field in response. For Discover, this is the "NRID" field in response. The pattern we expect for this field from Visa/Amex/CB/Discover is numeric, Mastercard/BNPP is alphanumeric and Paysecure is alphanumeric with special character -.
      "date": "string",  // string, optional, minLength: 4, maxLength: 4, pattern: "^[0-9]+$", The date that the transaction was authorized by the scheme. This field may not be returned for all networks. MasterCard refers to this field as "BankNet reference date". For some specific networks, such as MasterCard and Discover, this date field is mandatory when the `previous_network_transaction_reference_id` is passed.
      "network": "string",  // string, optional
      "acquirer_reference_number": "string"  // string, optional, minLength: 1, maxLength: 36, pattern: "^[a-zA-Z0-9]+$", Reference ID issued for the card transaction. This ID can be used to track the transaction across processors, card brands and issuing banks.
    }
  },
  "vault_id": "string",  // string, optional
  "attributes": {
    "customer": {
      "id": "string",  // string, optional, minLength: 1, maxLength: 22, pattern: "^[0-9a-zA-Z_-]+$", The unique ID for a customer generated by PayPal.
      "email_address": "string",  // string, optional
      "phone": {
        "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
        "phone_number": {
          "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
        }
      },
      "name": {
        "prefix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the party's name.
        "given_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's given, or first, name.
        "surname": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
        "middle_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
        "suffix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The suffix for the party's name.
        "full_name": "string"  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", When the party is a person, the party's full name.
      }
    },
    "vault": {
      "store_in_vault": "ON_SUCCESS"  // string, required, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
    }
  },
  "experience_context": {
    "return_url": "string",  // string, required
    "cancel_url": "string"  // string, required
  }
}
```
