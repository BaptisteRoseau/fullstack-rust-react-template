# vault_payment_tokens.payment_source

The vaulted payment method details.

```jsonc
{
  "card": {
    "name": "string",  // string, optional, minLength: 2, maxLength: 300, pattern: "^[A-Za-z ]+$", The card holder's name as it appears on the card.
    "last_digits": "string",  // string, optional, minLength: 2, maxLength: 4, pattern: "[0-9]{2,}", The last digits of the payment card.
    "brand": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "EFTPOS", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
    "expiry": "string",  // string, optional, minLength: 7, maxLength: 7, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])$", The year and month, in ISO-8601 `YYYY-MM` date format. See [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
    "billing_address": {
      "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
      "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
      "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
      "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
      "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
      "country_code": "string",  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      "id": "string"  // string, optional, minLength: 1, maxLength: 36, pattern: "^[0-9A-Za-z-_]+$", The resource ID of the address.
    },
    "verification_status": "VERIFIED",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "VERIFIED", "FAILED", Verification status of Card.
    "verification": {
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
    },
    "network_transaction_reference": {
      "id": "string",  // string, required, minLength: 9, maxLength: 36, pattern: "^[a-zA-Z0-9-_@.:&+=*^'~#!$%()]+$", Transaction reference id returned by the scheme. For Visa and Amex, this is the "Tran id" field in response. For MasterCard, this is the "BankNet reference id" field in response. For Discover, this is the "NRID" field in response. The pattern we expect for this field from Visa/Amex/CB/Discover is numeric, Mastercard/BNPP is alphanumeric and Paysecure is alphanumeric with special character -.
      "date": "string",  // string, optional, minLength: 4, maxLength: 4, pattern: "^[0-9]+$", The date that the transaction was authorized by the scheme. This field may not be returned for all networks. MasterCard refers to this field as "BankNet reference date.
      "network": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "EFTPOS", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
      "time": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
    },
    "authentication_result": {
      "three_d_secure": {
        "authentication_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "A", "C", "R", "D", "I", Transactions status result identifier. The outcome of the issuer's authentication.
        "enrollment_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "B", Status of Authentication eligibility.
        "authentication_id": "string"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9a-zA-Z_-]+$", The externally received 3ds authentication id, to be returned in card detokenization response.
      }
    },
    "bin_details": {
      "bin": "string",  // string, optional, minLength: 1, maxLength: 25, pattern: "^[0-9]+$", The Bank Identification Number (BIN) signifies the number that is being used to identify the granular level details (except the PII information) of the card.
      "issuing_bank": "string",  // string, optional, minLength: 1, maxLength: 64, The issuer of the card instrument.
      "bin_country_code": "string",  // string, format: ppaas_common_country_code_v2, optional, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      "products": [  // array of vault_payment_tokens.products, optional
        "string"
      ]
    },
    "type": "CREDIT",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "CREDIT", "DEBIT", "PREPAID", "STORE", "UNKNOWN", Type of card. i.e Credit, Debit and so on.
    "network_token": null  // any, optional
  },
  "paypal": {
    "description": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^.*$", The description displayed to the consumer on the approval flow for a digital wallet, as well as on the merchant view of the payment token management experience. exp: PayPal.com.
    "usage_pattern": "IMMEDIATE",  // string, optional, minLength: 1, maxLength: 30, pattern: "^[0-9A-Z_]+$", enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", "UNSCHEDULED_POSTPAID", "UNSCHEDULED_PREPAID", "SUBSCRIPTION_PREPAID", "SUBSCRIPTION_POSTPAID", "INSTALLMENT_POSTPAID", "INSTALLMENT_PREPAID", Expected business/charge model for the billing agreement.
    "shipping": {
      "name": {
        "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
      },
      "phone_number": {
        "country_code": "string",  // string, required, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
        "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      },
      "type": "SHIPPING",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "SHIPPING", "PICKUP_IN_PERSON", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment (e.g shipping, in-store pickup, etc). Either `type` or `options` may be present, but not both.
      "address": {
        "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
        "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
        "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
        "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
        "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      }
    },
    "permit_multiple_payment_tokens": false,  // boolean, optional, Create multiple payment tokens for the same payer, merchant/platform combination. Use this when the customer has not logged in at merchant/platform. The payment token thus generated, can then also be used to create the customer account at merchant/platform. Use this also when multiple payment tokens are required for the same payer, different customer at merchant/platform. This helps to identify customers distinctly even though they may share the same PayPal account. This only applies to PayPal payment source.
    "usage_type": "MERCHANT",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "MERCHANT", "PLATFORM", The usage type associated with a digital wallet payment token.
    "customer_type": "CONSUMER",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "CONSUMER", "BUSINESS", The customer type associated with a digital wallet payment token. This is to indicate whether the customer acting on the merchant / platform is either a business or a consumer.
    "email_address": "string",  // string, format: merchant_common_email_address_v2, optional, minLength: 3, maxLength: 254, pattern: "(?:[a-zA-Z0-9!#$%&'*+/=?^_`{|}~-]+(?:\.[a-zA-Z0-9!#$%&'*+/=?^_`{|}~-]+)*|(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21\x23-\x5b\x5d-\x7f]|\[\x01-\x09\x0b\x0c\x0e-\x7f])*")@(?:(?:[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?\.)+[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?|\[(?:(?:(2(5[0-5]|[0-4][0-9])|1[0-9][0-9]|[1-9]?[0-9]))\.){3}(?:(2(5[0-5]|[0-4][0-9])|1[0-9][0-9]|[1-9]?[0-9])|[a-zA-Z0-9-]*[a-zA-Z0-9]:(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21-\x5a\x53-\x7f]|\[\x01-\x09\x0b\x0c\x0e-\x7f])+)\])", The internationalized email address.<blockquote><strong>Note:</strong> Up to 64 characters are allowed before and 255 characters are allowed after the <code>@</code> sign. However, the generally accepted maximum length for an email address is 254 characters. The pattern verifies that an unquoted <code>@</code> sign exists.</blockquote>
    "payer_id": "string",  // string, format: ppaas_payer_id_v3, optional, minLength: 13, maxLength: 13, pattern: "^[2-9A-HJ-NP-Z]{13}$", The account identifier for a PayPal account.
    "name": {
      "given_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's given, or first, name.
      "surname": "string"  // string, optional, maxLength: 140, When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
    },
    "phone": {
      "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
      "phone_number": {
        "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      }
    },
    "address": {
      "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
      "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
      "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
      "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
      "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
      "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
    },
    "account_id": "string",  // string, format: ppaas_payer_id_v3, optional, minLength: 13, maxLength: 13, pattern: "^[2-9A-HJ-NP-Z]{13}$", The account identifier for a PayPal account.
    "phone_number": {
      "country_code": "string",  // string, required, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      "national_number": "string",  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      "extension_number": "string"  // string, optional, minLength: 1, maxLength: 15, pattern: "^[0-9]{1,15}?$", The extension number.
    }
  },
  "venmo": {
    "description": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^.*$", The description displayed to the consumer on the approval flow for a digital wallet, as well as on the merchant view of the payment token management experience. exp: PayPal.com.
    "usage_pattern": "IMMEDIATE",  // string, optional, minLength: 1, maxLength: 30, pattern: "^[0-9A-Z_]+$", enum: "IMMEDIATE", "DEFERRED", "RECURRING_PREPAID", "RECURRING_POSTPAID", "THRESHOLD_PREPAID", "THRESHOLD_POSTPAID", "UNSCHEDULED_POSTPAID", "UNSCHEDULED_PREPAID", "SUBSCRIPTION_PREPAID", "SUBSCRIPTION_POSTPAID", "INSTALLMENT_POSTPAID", "INSTALLMENT_PREPAID", Expected business/charge model for the billing agreement.
    "shipping": {
      "name": {
        "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
      },
      "phone_number": {
        "country_code": "string",  // string, required, minLength: 1, maxLength: 3, pattern: "^[0-9]{1,3}?$", The country calling code (CC), in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the CC and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
        "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      },
      "type": "SHIPPING",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "SHIPPING", "PICKUP_IN_PERSON", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment (e.g shipping, in-store pickup, etc). Either `type` or `options` may be present, but not both.
      "address": {
        "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
        "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
        "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
        "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
        "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      }
    },
    "permit_multiple_payment_tokens": false,  // boolean, optional, Create multiple payment tokens for the same payer, merchant/platform combination. Use this when the customer has not logged in at merchant/platform. The payment token thus generated, can then also be used to create the customer account at merchant/platform. Use this also when multiple payment tokens are required for the same payer, different customer at merchant/platform. This helps to identify customers distinctly even though they may share the same PayPal account. This only applies to PayPal payment source.
    "usage_type": "MERCHANT",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "MERCHANT", "PLATFORM", The usage type associated with a digital wallet payment token.
    "customer_type": "CONSUMER",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "CONSUMER", "BUSINESS", The customer type associated with a digital wallet payment token. This is to indicate whether the customer acting on the merchant / platform is either a business or a consumer.
    "email_address": "string",  // string, format: merchant_common_email_address_v2, optional, minLength: 3, maxLength: 254, pattern: "(?:[a-zA-Z0-9!#$%&'*+/=?^_`{|}~-]+(?:\.[a-zA-Z0-9!#$%&'*+/=?^_`{|}~-]+)*|(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21\x23-\x5b\x5d-\x7f]|\[\x01-\x09\x0b\x0c\x0e-\x7f])*")@(?:(?:[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?\.)+[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?|\[(?:(?:(2(5[0-5]|[0-4][0-9])|1[0-9][0-9]|[1-9]?[0-9]))\.){3}(?:(2(5[0-5]|[0-4][0-9])|1[0-9][0-9]|[1-9]?[0-9])|[a-zA-Z0-9-]*[a-zA-Z0-9]:(?:[\x01-\x08\x0b\x0c\x0e-\x1f\x21-\x5a\x53-\x7f]|\[\x01-\x09\x0b\x0c\x0e-\x7f])+)\])", The internationalized email address.<blockquote><strong>Note:</strong> Up to 64 characters are allowed before and 255 characters are allowed after the <code>@</code> sign. However, the generally accepted maximum length for an email address is 254 characters. The pattern verifies that an unquoted <code>@</code> sign exists.</blockquote>
    "payer_id": "string",  // string, format: ppaas_payer_id_v3, optional, minLength: 13, maxLength: 13, pattern: "^[2-9A-HJ-NP-Z]{13}$", The account identifier for a PayPal account.
    "name": {
      "given_name": "string",  // string, optional, maxLength: 140, When the party is a person, the party's given, or first, name.
      "surname": "string"  // string, optional, maxLength: 140, When the party is a person, the party's surname or family name. Also known as the last name. Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
    },
    "phone": {
      "phone_type": "FAX",  // string, optional, enum: "FAX", "HOME", "MOBILE", "OTHER", "PAGER", The phone type.
      "phone_number": {
        "national_number": "string"  // string, required, minLength: 1, maxLength: 14, pattern: "^[0-9]{1,14}?$", The national number, in its canonical international [E.164 numbering plan format](https://www.itu.int/rec/T-REC-E.164/en). The combined length of the country calling code (CC) and the national number must not be greater than 15 digits. The national number consists of a national destination code (NDC) and subscriber number (SN).
      }
    },
    "address": {
      "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
      "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
      "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
      "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
      "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
      "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
    },
    "user_name": "string"  // string, optional, minLength: 1, maxLength: 50, pattern: "^[-a-zA-Z0-9_]*$", The Venmo username, as chosen by the user.
  },
  "apple_pay": {
    "card": {
      "name": "string",  // string, optional, minLength: 1, maxLength: 300, pattern: "^.{1,300}$", The card holder's name as it appears on the card.
      "last_digits": "string",  // string, optional, minLength: 2, maxLength: 4, pattern: "^[0-9]{2,4}$", The last digits of the payment card.
      "type": "CREDIT",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "CREDIT", "DEBIT", "PREPAID", "STORE", "UNKNOWN", Type of card. i.e Credit, Debit and so on.
      "brand": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "EFTPOS", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
      "billing_address": {
        "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
        "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
        "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
        "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
        "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      }
    }
  }
}
```
