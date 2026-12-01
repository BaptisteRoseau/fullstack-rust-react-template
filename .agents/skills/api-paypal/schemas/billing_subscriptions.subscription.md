# billing_subscriptions.subscription

```jsonc
{
  "status": "APPROVAL_PENDING",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "APPROVAL_PENDING", "APPROVED", "ACTIVE", "SUSPENDED", "CANCELLED", "EXPIRED", The status of the subscription.
  "status_change_note": "string",  // string, optional, minLength: 1, maxLength: 128, pattern: "^.*$", The reason or notes for the status of the subscription.
  "status_update_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "id": "string",  // string, optional, minLength: 3, maxLength: 50, The PayPal-generated ID for the subscription.
  "plan_id": "string",  // string, optional, minLength: 3, maxLength: 50, The ID of the plan.
  "start_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "quantity": "string",  // string, optional, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The quantity of the product in the subscription.
  "shipping_amount": {
    "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
    "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
  },
  "subscriber": {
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
    "shipping_address": {
      "name": {
        "full_name": "string"  // string, optional, maxLength: 300, When the party is a person, the party's full name.
      },
      "type": "SHIPPING",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "SHIPPING", "PICKUP_IN_PERSON", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment (e.g shipping, in-store pickup, etc). Either `type` or `options` may be present, but not both.
      "options": [  // array of billing_subscriptions.shipping_option, optional
        {
          "id": "string",  // string, required, maxLength: 127, A unique ID that identifies a payer-selected shipping option.
          "label": "string",  // string, required, maxLength: 127, A description that the payer sees, which helps them choose an appropriate shipping option. For example, `Free Shipping`, `USPS Priority Shipping`, `Expédition prioritaire USPS`, or `USPS yōuxiān fā huò`. Localize this description to the payer's locale.
          "type": "SHIPPING",  // string, optional, enum: "SHIPPING", "PICKUP", "PICKUP_IN_STORE", "PICKUP_FROM_PERSON", A classification for the method of purchase fulfillment.
          "amount": {
            "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
            "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
          },
          "selected": false  // boolean, required, If the API request sets `selected = true`, it represents the shipping option that the payee or merchant expects to be pre-selected for the payer when they first view the `shipping.options` in the PayPal Checkout experience. As part of the response if a `shipping.option` contains `selected=true`, it represents the shipping option that the payer selected during the course of checkout with PayPal. Only one `shipping.option` can be set to `selected=true`.
        }
      ],
      "address": {
        "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
        "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
        "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
        "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
        "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
      }
    },
    "payment_source": {
      "card": {
        "name": "string",  // string, optional, minLength: 2, maxLength: 300, The card holder's name as it appears on the card.
        "last_digits": "string",  // string, optional, pattern: "[0-9]{2,}", The last digits of the payment card.
        "brand": "VISA",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "VISA", "MASTERCARD", "DISCOVER", "AMEX", "SOLO", "JCB", "STAR", "DELTA", "SWITCH", "MAESTRO", "CB_NATIONALE", "CONFIGOGA", "CONFIDIS", "ELECTRON", "CETELEM", "CHINA_UNION_PAY", "DINERS", "ELO", "HIPER", "HIPERCARD", "RUPAY", "GE", "SYNCHRONY", "UNKNOWN", The card network or brand. Applies to credit, debit, gift, and payment cards.
        "available_networks": [  // array of billing_subscriptions.card_brand, optional
          "VISA"
        ],
        "type": "CREDIT",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[A-Z_]+$", enum: "CREDIT", "DEBIT", "PREPAID", "STORE", "UNKNOWN", Type of card. i.e Credit, Debit and so on.
        "authentication_result": {
          "liability_shift": "NO",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "NO", "POSSIBLE", "UNKNOWN", Liability shift indicator. The outcome of the issuer's authentication.
          "three_d_secure": {
            "authentication_status": "Y",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "A", "C", "R", "D", "I", Transactions status result identifier. The outcome of the issuer's authentication.
            "enrollment_status": "Y"  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "Y", "N", "U", "B", Status of Authentication eligibility.
          }
        },
        "attributes": {
          "vault": {
            "id": "string",  // string, optional, minLength: 1, maxLength: 255, The PayPal-generated ID for the saved payment source.
            "status": "VAULTED",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[0-9A-Z_]+$", enum: "VAULTED", "CREATED", "APPROVED", The vault status.
            "customer": {
              "id": "string"  // string, optional, minLength: 1, maxLength: 22, pattern: "^[0-9a-zA-Z_-]+$", The unique ID for a customer generated by PayPal.
            },
            "links": [  // array of billing_subscriptions.link_description, optional
              {
                "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
                "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
                "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
              }
            ]
          }
        },
        "from_request": {
          "expiry": "string",  // string, optional, minLength: 7, maxLength: 7, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])$", The year and month, in ISO-8601 `YYYY-MM` date format. See [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
          "last_digits": "string"  // string, optional, minLength: 2, maxLength: 4, pattern: "[0-9]{2,}", The last digits of the payment card.
        },
        "expiry": "string",  // string, optional, minLength: 7, maxLength: 7, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])$", The year and month, in ISO-8601 `YYYY-MM` date format. See [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6).
        "bin_details": {
          "bin": "string",  // string, optional, minLength: 1, maxLength: 25, pattern: "^[0-9]+$", The Bank Identification Number (BIN) signifies the number that is being used to identify the granular level details (except the PII information) of the card.
          "issuing_bank": "string",  // string, optional, minLength: 1, maxLength: 64, The issuer of the card instrument.
          "bin_country_code": "string",  // string, format: ppaas_common_country_code_v2, optional, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
          "products": [  // array of billing_subscriptions.products, optional
            "string"
          ]
        },
        "billing_address": {
          "address_line_1": "string",  // string, optional, maxLength: 300, The first line of the address, such as number and street, for example, `173 Drury Lane`. Needed for data entry, and Compliance and Risk checks. This field needs to pass the full address.
          "address_line_2": "string",  // string, optional, maxLength: 300, The second line of the address, for example, a suite or apartment number.
          "admin_area_2": "string",  // string, optional, maxLength: 120, A city, town, or village. Smaller than `admin_area_level_1`.
          "admin_area_1": "string",  // string, optional, maxLength: 300, The highest-level sub-division in a country, which is usually a province, state, or ISO-3166-2 subdivision. This data is formatted for postal delivery, for example, `CA` and not `California`. Value, by country, is:<ul><li>UK. A county.</li><li>US. A state.</li><li>Canada. A province.</li><li>Japan. A prefecture.</li><li>Switzerland. A *kanton*.</li></ul>
          "postal_code": "string",  // string, optional, maxLength: 60, The postal code, which is the ZIP code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
          "country_code": "string"  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [2-character ISO 3166-1 code](/api/rest/reference/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
        },
        "currency_code": "string"  // string, format: ppaas_common_currency_code_v2, optional, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      }
    }
  },
  "billing_info": {
    "outstanding_balance": {
      "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
      "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
    },
    "cycle_executions": [  // array of billing_subscriptions.cycle_execution, optional
      {
        "tenure_type": "REGULAR",  // string, required, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "REGULAR", "TRIAL", The type of the billing cycle.
        "sequence": 0,  // integer, required, min: 0, max: 99, The order in which to run this cycle among other billing cycles.
        "cycles_completed": 0,  // integer, required, min: 0, max: 9999, The number of billing cycles that have completed.
        "cycles_remaining": 0,  // integer, optional, min: 0, max: 9999, For a finite billing cycle, cycles_remaining is the number of remaining cycles. For an infinite billing cycle, cycles_remaining is set as 0.
        "current_pricing_scheme_version": 0,  // integer, optional, min: 1, max: 99, The active pricing scheme version for the billing cycle.
        "total_cycles": 0  // integer, optional, min: 0, max: 999, The number of times this billing cycle gets executed. Trial billing cycles can only be executed a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>). Regular billing cycles can be executed infinite times (value of <code>0</code> for <code>total_cycles</code>) or a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>).
      }
    ],
    "last_payment": {
      "amount": {
        "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
        "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
      },
      "time": "string"  // string, format: ppaas_date_time_v3, required, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
    },
    "next_billing_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
    "final_payment_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
    "failed_payments_count": 0,  // integer, required, min: 0, max: 999, The number of consecutive payment failures. Resets to `0` after a successful payment. If this reaches the `payment_failure_threshold` value, the subscription updates to the `SUSPENDED` state.
    "last_failed_payment": {
      "amount": {
        "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
        "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
      },
      "time": "string",  // string, format: ppaas_date_time_v3, required, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
      "reason_code": "PAYMENT_DENIED",  // string, optional, minLength: 1, maxLength: 120, pattern: "^[A-Z_]+$", enum: "PAYMENT_DENIED", "INTERNAL_SERVER_ERROR", "PAYEE_ACCOUNT_RESTRICTED", "PAYER_ACCOUNT_RESTRICTED", "PAYER_CANNOT_PAY", "SENDING_LIMIT_EXCEEDED", "TRANSACTION_RECEIVING_LIMIT_EXCEEDED", "CURRENCY_MISMATCH", The reason code for the payment failure.
      "next_payment_retry_time": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
    }
  },
  "create_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "update_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "custom_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[\x20-\x7E]+", The custom id for the subscription. Can be invoice id.
  "plan_overridden": false,  // boolean, optional, Indicates whether the subscription has overridden any plan attributes.
  "plan": {
    "product_id": "string",  // string, optional, minLength: 22, maxLength: 22, pattern: "^PROD-[A-Z0-9]*$", The ID for the product.
    "name": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The plan name.
    "description": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^.*$", The detailed description of the plan.
    "billing_cycles": [  // array of billing_subscriptions.billing_cycle, optional
      {
        "pricing_scheme": {
          "version": 0,  // integer, optional, min: 0, max: 999, The version of the pricing scheme.
          "fixed_price": {
            "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
            "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
          },
          "pricing_model": "VOLUME",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "VOLUME", "TIERED", The pricing model for tiered plan. The `tiers` parameter is required.
          "tiers": [  // array of billing_subscriptions.pricing_tier, optional
            {
              "starting_quantity": "string",  // string, required, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The starting quantity for the tier.
              "ending_quantity": "string",  // string, optional, minLength: 1, maxLength: 32, pattern: "^([0-9]+|([0-9]+)?[.][0-9]+)$", The ending quantity for the tier. Optional for the last tier.
              "amount": {
                "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
                "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
              }
            }
          ],
          "create_time": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
          "update_time": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
        },
        "frequency": {
          "interval_unit": "DAY",  // string, required, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "DAY", "WEEK", "MONTH", "YEAR", The interval at which the subscription is charged or billed.
          "interval_count": 1  // integer, optional, min: 1, max: 365, The number of intervals after which a subscriber is billed. For example, if the `interval_unit` is `DAY` with an `interval_count` of  `2`, the subscription is billed once every two days. The following table lists the maximum allowed values for the `interval_count` for each `interval_unit`:<table><thead><tr><th><code>Interval unit</code></th><th>Maximum interval count</th></tr></thead><tbody><tr><td><code>DAY</code></td><td align="right">365</td></tr><tr><td><code>WEEK</code></td><td align="right">52</td></tr><tr><td><code>MONTH</code></td><td align="right">12</td></tr><tr><td><code>YEAR</code></td><td align="right">1</td></tr></tbody></table>
        },
        "tenure_type": "REGULAR",  // string, required, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "REGULAR", "TRIAL", The tenure type of the billing cycle. In case of a plan having trial cycle, only 2 trial cycles are allowed per plan.
        "sequence": 0,  // integer, required, min: 1, max: 99, The order in which this cycle is to run among other billing cycles. For example, a trial billing cycle has a `sequence` of `1` while a regular billing cycle has a `sequence` of `2`, so that trial cycle runs before the regular cycle.
        "total_cycles": 1  // integer, optional, min: 0, max: 999, The number of times this billing cycle gets executed. Trial billing cycles can only be executed a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>). Regular billing cycles can be executed infinite times (value of <code>0</code> for <code>total_cycles</code>) or a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>).
      }
    ],
    "payment_preferences": {
      "auto_bill_outstanding": true,  // boolean, optional, Indicates whether to automatically bill the outstanding amount in the next billing cycle.
      "setup_fee": {
        "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) that identifies the currency.
        "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/api/rest/reference/currency-codes/).
      },
      "setup_fee_failure_action": "CONTINUE",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "CONTINUE", "CANCEL", The action to take on the subscription if the initial payment for the setup fails.
      "payment_failure_threshold": 0  // integer, optional, min: 0, max: 999, The maximum number of payment failures before a subscription is suspended. For example, if `payment_failure_threshold` is `2`, the subscription automatically updates to the `SUSPEND` state if two consecutive payments fail.
    },
    "taxes": {
      "percentage": "string",  // string, format: ppaas_common_percentage_v2, required, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
      "inclusive": true  // boolean, optional, Indicates whether the tax was already included in the billing amount.
    },
    "quantity_supported": false  // boolean, optional, Indicates whether you can subscribe to this plan by providing a quantity for the goods or service.
  },
  "links": [  // array of billing_subscriptions.link_description, optional
    {
      "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```
