# POST /v2/checkout/orders/{id}/capture

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/v2/checkout/orders/{id}/capture` |
| **Full URL** | `https://api-m.paypal.com/v2/checkout/orders/{id}/capture` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/payments/payment>, <https://uri.paypal.com/services/payments/orders/deprecating-jssdk-migration-for-limited-merchants>) |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string (max_len:36) | Yes | The ID of the order for which to capture a payment. |

### Payload

```jsonc
{
  "payment_source": {
    "card": {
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
      },
      "vault_id": "string",  // string, optional
      "single_use_token": "string",  // string, optional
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
      "network_token": {
        "number": "string",  // string, required, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", Third party network token number.
        "expiry": "string",  // string, required
        "cryptogram": "string",  // string, optional, minLength: 28, maxLength: 32, pattern: "^.*$", An Encrypted one-time use value that's sent along with Network Token. This field is not required to be present for recurring transactions.
        "eci_flag": "MASTERCARD_NON_3D_SECURE_TRANSACTION",  // string, optional, enum: "MASTERCARD_NON_3D_SECURE_TRANSACTION", "MASTERCARD_ATTEMPTED_AUTHENTICATION_TRANSACTION", "MASTERCARD_FULLY_AUTHENTICATED_TRANSACTION", "FULLY_AUTHENTICATED_TRANSACTION", "ATTEMPTED_AUTHENTICATION_TRANSACTION", "NON_3D_SECURE_TRANSACTION", Electronic Commerce Indicator (ECI). The ECI value is part of the 2 data elements that indicate the transaction was processed electronically. This should be passed on the authorization transaction to the Gateway/Processor.
        "token_requestor_id": "string"  // string, optional, minLength: 1, maxLength: 11, pattern: "^[0-9A-Z_]+$", A TRID, or a Token Requestor ID, is an identifier used by merchants to request network tokens from card networks. A TRID is a precursor to obtaining a network token for a credit card primary account number (PAN), and will aid in enabling secure card on file (COF) payments and reducing fraud.
      },
      "experience_context": {
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "token": {
      "id": "string",  // string, required, minLength: 1, maxLength: 255, pattern: "^[0-9a-zA-Z_-]+$", The PayPal-generated ID for the token.
      "type": "BILLING_AGREEMENT"  // string, required, enum: "BILLING_AGREEMENT", The tokenization method that generated the ID.
    },
    "paypal": {
      "vault_id": "string",  // string, optional
      "email_address": "string",  // string, optional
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
          "store_in_vault": "ON_SUCCESS",  // string, optional, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
          "description": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^[\S\s]*$", The description displayed to PayPal consumer on the approval flow for PayPal, as well as on the PayPal payment token management experience on PayPal.com.
          "usage_pattern": "IMMEDIATE",  // string, optional, enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", "SUBSCRIPTION_PREPAID", "SUBSCRIPTION_POSTPAID", "UNSCHEDULED_PREPAID", "UNSCHEDULED_POSTPAID", "INSTALLMENT_PREPAID", "INSTALLMENT_POSTPAID", Expected business/pricing model for the billing agreement.
          "shipping": {
            "name": {
              "prefix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the party's name.
              "given_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's given, or first, name.
              "surname": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
              "middle_name": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
              "suffix": "string",  // string, optional, minLength: 0, maxLength: 140, pattern: "^[\S\s]*$", The suffix for the party's name.
              "full_name": "string"  // string, optional, minLength: 0, maxLength: 300, pattern: "^[\S\s]*$", When the party is a person, the party's full name.
            },
            "email_address": "string",  // string, optional
            "phone_number": {
              "country_code": "string",  // string, required, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
              "national_number": "string",  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
              "extension_number": "string"  // string, optional, minLength: 1, maxLength: 15, pattern: "^[0-9]{1,15}?$", The extension number.
            },
            "type": "SHIPPING",  // string, optional, enum: "SHIPPING", "PICKUP_IN_PERSON", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment (e.g shipping, in-store pickup, etc). Either `type` or `options` may be present, but not both.
            "options": [  // array of object, optional
              {
                "id": "string",  // string, required, minLength: 0, maxLength: 127, pattern: "^[\S\s]*$", A unique ID that identifies a payer-selected shipping option.
                "label": "string",  // string, required, minLength: 0, maxLength: 127, pattern: "^[\S\s]*$", A description that the payer sees, which helps them choose an appropriate shipping option. For example, `Free Shipping`, `USPS Priority Shipping`, `Expédition prioritaire USPS`, or `USPS yōuxiān fā huò`. Localize this description to the payer's locale.
                "type": "string",  // string, optional
                "amount": {
                  "currency_code": "string",  // string, required, minLength: 3, maxLength: 3, pattern: "^[\S\s]*$", The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
                  "value": "string"  // string, required, minLength: 0, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
                },
                "selected": false  // boolean, required, If the API request sets `selected = true`, it represents the shipping option that the payee or merchant expects to be pre-selected for the payer when they first view the `shipping.options` in the PayPal Checkout experience. As part of the response if a `shipping.option` contains `selected=true`, it represents the shipping option that the payer selected during the course of checkout with PayPal. Only one `shipping.option` can be set to `selected=true`.
              }
            ],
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
          },
          "usage_type": "MERCHANT",  // string, required, enum: "MERCHANT", "PLATFORM", The usage type associated with the PayPal payment token.
          "customer_type": "CONSUMER",  // string, optional, enum: "CONSUMER", "BUSINESS", The customer type associated with the PayPal payment token. This is to indicate whether the customer acting on the merchant / platform is either a business or a consumer.
          "permit_multiple_payment_tokens": false  // boolean, optional, Create multiple payment tokens for the same payer, merchant/platform combination. Use this when the customer has not logged in at merchant/platform. The payment token thus generated, can then also be used to create the customer account at merchant/platform. Use this also when multiple payment tokens are required for the same payer, different customer at merchant/platform. This helps to identify customers distinctly even though they may share the same PayPal account. This only applies to PayPal payment source.
        }
      },
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "contact_preference": "NO_CONTACT_INFO",  // string, optional, enum: "NO_CONTACT_INFO", "UPDATE_CONTACT_INFO", "RETAIN_CONTACT_INFO", The preference to display the contact information (buyer’s shipping email & phone number) on PayPal's checkout for easy merchant-buyer communication.
        "return_url": "string",  // string, optional
        "cancel_url": "string",  // string, optional
        "app_switch_context": {
          "native_app": {
            "os_type": "ANDROID",  // string, optional, enum: "ANDROID", "IOS", "OTHER", Operating System type of the device that the buyer is using.
            "os_version": "string"  // string, optional, minLength: 1, maxLength: 64, pattern: "^.*$", Operating System version of the device that the buyer is using.
          },
          "mobile_web": {
            "return_flow": "AUTO",  // string, optional, enum: "AUTO", "MANUAL", Merchant preference on how the buyer can navigate back to merchant website post approving the transaction on the PayPal App.
            "buyer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 512, pattern: "^.*$", User agent from the request originating from the buyer's device. This will be used to identify the buyer's operating system and browser versions. NOTE: Merchants must not alter or modify the buyer's device user agent.
          }
        },
        "landing_page": "LOGIN",  // string, optional, enum: "LOGIN", "GUEST_CHECKOUT", "NO_PREFERENCE", "BILLING", The type of landing page to show on the PayPal site for customer checkout.
        "user_action": "CONTINUE",  // string, optional, enum: "CONTINUE", "PAY_NOW", Configures a <strong>Continue</strong> or <strong>Pay Now</strong> checkout flow.
        "payment_method_preference": "UNRESTRICTED",  // string, optional, enum: "UNRESTRICTED", "IMMEDIATE_PAYMENT_REQUIRED", The merchant-preferred payment methods.
        "order_update_callback_config": {
          "callback_events": [  // array of string, required
            "SHIPPING_ADDRESS"
          ],
          "callback_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 2040, Merchant provided CallBack url.PayPal/Venmo will use this url to call the merchant back when the events occur .PayPal/Venmo expects a secured url usually in the https format.merchant can append the cart id or other params part of the url as query or path params.
        }
      },
      "billing_agreement_id": "string",  // string, optional, minLength: 2, maxLength: 128, pattern: "^[a-zA-Z0-9-]+$", The PayPal billing agreement ID. References an approved recurring payment for goods or services.
      "stored_credential": {
        "payment_initiator": "CUSTOMER",  // string, required, enum: "CUSTOMER", "MERCHANT", The person or party who initiated or triggered the payment.
        "charge_pattern": "string",  // string, optional
        "usage_pattern": "IMMEDIATE",  // string, optional, enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", "SUBSCRIPTION_PREPAID", "SUBSCRIPTION_POSTPAID", "UNSCHEDULED_PREPAID", "UNSCHEDULED_POSTPAID", "INSTALLMENT_PREPAID", "INSTALLMENT_POSTPAID", Expected business/pricing model for the billing agreement.
        "usage": "FIRST"  // string, optional, enum: "FIRST", "SUBSEQUENT", "DERIVED", Indicates if this is a `first` or `subsequent` payment using a stored payment source (also referred to as stored credential or card on file).
      }
    },
    "bancontact": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "blik": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "email": "string",  // string, optional
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string",  // string, optional
        "consumer_ip": "string",  // string, optional
        "consumer_user_agent": "string"  // string, optional, minLength: 1, maxLength: 256, pattern: "^.*$", The payer's User Agent. For example, Mozilla/5.0 (Macintosh; Intel Mac OS X x.y; rv:42.0).
      },
      "level_0": {
        "auth_code": "string"  // string, required, minLength: 6, maxLength: 6, pattern: "^[0-9]{6}$", The 6-digit code used to authenticate a consumer within BLIK.
      },
      "one_click": {
        "auth_code": "string",  // string, optional, minLength: 6, maxLength: 6, pattern: "^[0-9]{6}$", The 6-digit code used to authenticate a consumer within BLIK.
        "consumer_reference": "string",  // string, required, minLength: 3, maxLength: 64, pattern: "^[ -~]{3,64}$", The merchant generated, unique reference serving as a primary identifier for accounts connected between Blik and a merchant.
        "alias_label": "string",  // string, optional, minLength: 8, maxLength: 35, pattern: "^[ -~]{8,35}$", A bank defined identifier used as a display name to allow the payer to differentiate between multiple registered bank accounts.
        "alias_key": "string"  // string, optional, minLength: 1, maxLength: 19, pattern: "^[0-9]+$", A Blik-defined identifier for a specific Blik-enabled bank account that is associated with a given merchant. Used only in conjunction with a Consumer Reference.
      }
    },
    "eps": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "giropay": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "ideal": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "bic": "string",  // string, optional
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "mybank": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "p24": {
      "name": "string",  // string, required
      "email": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "sofort": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "trustly": {
      "name": "string",  // string, required
      "country_code": "string",  // string, required
      "email": "string",  // string, required
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The label that overrides the business name in the PayPal account on the PayPal site. The pattern is defined by an external party and supports Unicode.
        "locale": "string",  // string, optional
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "return_url": "string",  // string, optional
        "cancel_url": "string"  // string, optional
      }
    },
    "apple_pay": {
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
    },
    "google_pay": {
      "name": "string",  // string, optional
      "email_address": "string",  // string, optional
      "phone_number": {
        "country_code": "string",  // string, optional, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
        "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      },
      "card": {
        "name": "string",  // string, optional, minLength: 1, maxLength: 300, pattern: "^.{1,300}$", The card holder's name as it appears on the card.
        "number": "string",  // string, optional, minLength: 13, maxLength: 19, pattern: "^[0-9]{13,19}$", The primary account number (PAN) for the payment card.
        "expiry": "string",  // string, optional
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
      "decrypted_token": {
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
      },
      "assurance_details": {
        "account_verified": false,  // boolean, optional, If true, indicates that Cardholder possession validation has been performed on returned payment credential.
        "card_holder_authenticated": false  // boolean, optional, If true, indicates that identification and verifications (ID&V) was performed on the returned payment credential.If false, the same risk-based authentication can be performed as you would for card transactions. This risk-based authentication can include, but not limited to, step-up with 3D Secure protocol if applicable.
      },
      "experience_context": {
        "return_url": "string",  // string, required
        "cancel_url": "string"  // string, required
      }
    },
    "venmo": {
      "vault_id": "string",  // string, optional
      "email_address": "string",  // string, optional
      "experience_context": {
        "brand_name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The business name of the merchant. The pattern is defined by an external party and supports Unicode.
        "shipping_preference": "GET_FROM_FILE",  // string, optional, enum: "GET_FROM_FILE", "NO_SHIPPING", "SET_PROVIDED_ADDRESS", The location from which the shipping address is derived.
        "order_update_callback_config": {
          "callback_events": [  // array of string, required
            "SHIPPING_ADDRESS"
          ],
          "callback_url": "string"  // string, format: uri, required, minLength: 10, maxLength: 2040, Merchant provided CallBack url.PayPal/Venmo will use this url to call the merchant back when the events occur .PayPal/Venmo expects a secured url usually in the https format.merchant can append the cart id or other params part of the url as query or path params.
        },
        "user_action": "CONTINUE"  // string, optional, enum: "CONTINUE", "PAY_NOW", Configures a <strong>Continue</strong> or <strong>Pay Now</strong> checkout flow.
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
          }
        },
        "vault": {
          "store_in_vault": "ON_SUCCESS",  // string, required, enum: "ON_SUCCESS", Defines how and when the payment source gets vaulted.
          "description": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^[a-zA-Z0-9_'\-., :;\!?"]*$", The description displayed to Venmo consumer on the approval flow for Venmo, as well as on the Venmo payment token management experience on Venmo.com.
          "usage_pattern": "IMMEDIATE",  // string, optional, enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", Expected business/pricing model for the billing agreement.
          "usage_type": "MERCHANT",  // string, required, enum: "MERCHANT", "PLATFORM", The usage type associated with the Venmo payment token.
          "customer_type": "CONSUMER",  // string, optional, enum: "CONSUMER", "BUSINESS", The customer type associated with the Venmo payment token. This is to indicate whether the customer acting on the merchant / platform is either a business or a consumer.
          "permit_multiple_payment_tokens": false  // boolean, optional, Create multiple payment tokens for the same payer, merchant/platform combination. Use this when the customer has not logged in at merchant/platform. The payment token thus generated, can then also be used to create the customer account at merchant/platform. Use this also when multiple payment tokens are required for the same payer, different customer at merchant/platform. This helps to identify customers distinctly even though they may share the same Venmo account.
        }
      }
    },
    "crypto": {
      "country_code": "string",  // string, required
      "name": {
        "prefix": "string",  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", The prefix, or title, to the account holder's name.
        "given_name": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's given, or first, name.
        "surname": "string",  // string, required, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's surname or family name. Also known as the last name. Required when the account holder is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
        "middle_name": "string"  // string, optional, minLength: 1, maxLength: 140, pattern: "^[\S\s]*$", When the account holder is a person, the account holder's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
      },
      "experience_context": {
        "locale": "string",  // string, optional
        "return_url": "string",  // string, required
        "cancel_url": "string"  // string, required
      }
    }
  }
}
```

## Response 200

**Response Content-Type:** `application/json`

A successful response to an idempotent request returns the HTTP `200 OK` status
code with a JSON response body that shows captured payment details.

See [order](../../schemas/order.md)

## Response 201

**Response Content-Type:** `application/json`

A successful response to a non-idempotent request returns the HTTP `201 Created`
status code with a JSON response body that shows captured payment details. If a
duplicate response is retried, returns the HTTP `200 OK` status code. By
default, the response is minimal. If you need the complete resource
representation, pass the [`Prefer: return=representation` request
header](https://developer.paypal.com/docs/api/orders/v2/#orders-authorize-header-parameters).

See [order](../../schemas/order.md)

## Response 202

**Response Content-Type:** `application/json`

The request has been accepted for processing, but the processing has not been
completed yet. The server returns the HTTP `202 Accepted` status code to
indicate that the request is valid and will be handled asynchronously.

See [order](../../schemas/order.md)

## Response 207

**Response Content-Type:** `application/json`

The request was successfully processed, but the result contains mixed outcomes.
When an order includes multiple purchase units, the server returns the HTTP `207
Multi-Status` code to indicate that one or more purchase units were processed
successfully while others failed. The response body provides the processing
result for each purchase unit.

See [order](../../schemas/order.md)

## Response 400

**Response Content-Type:** `application/json`

Request is not well-formed, syntactically incorrect, or violates schema.

See [error](../../schemas/error.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized.

See [error](../../schemas/error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden.

See [error](../../schemas/error.md)

## Response 404

**Response Content-Type:** `application/json`

Not Found.

See [error](../../schemas/error.md)

## Response 409

**Response Content-Type:** `application/json`

The request could not be completed due to a conflict with the current state of
the resource. The HTTP `409 Conflict` status code is returned when the requested
operation is not allowed because the order or one or more purchase units are in
a state that prevents the operation.

See [error](../../schemas/error.md)

## Response 422

**Response Content-Type:** `application/json`

The requested action could not be performed, semantically incorrect, or failed
business validation.

See [error](../../schemas/error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error.

See [error](../../schemas/error.md)

## Response default

**Response Content-Type:** `application/json`

Default response.

See [error](../../schemas/error.md)
