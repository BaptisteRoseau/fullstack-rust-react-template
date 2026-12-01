# GET /v1/reporting/transactions

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v1/reporting/transactions` |
| **Full URL** | `https://api-m.paypal.com/v1/reporting/transactions?start_date=string&end_date=string` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/reporting/search/read>) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `transaction_id` | string (max_len:19) | No | Filters the transactions in the response by a PayPal transaction ID. A valid transaction ID is 17 characters long, except for an [order ID](/docs/api/payments/v1/#definition-order), which is 19 characters long.**Note:** A transaction ID is not unique in the reporting system. The response can list two transactions with the same ID. One transaction can be balance affecting while the other is non-balance affecting. |
| `transaction_type` | string | No | Filters the transactions in the response by a PayPal transaction event code. See [Transaction event codes](/docs/integration/direct/transaction-search/transaction-event-codes/). |
| `transaction_status` | string | No | Filters the transactions in the response by a PayPal transaction status code. Value is:Status&nbsp;codeDescription`D`PayPal or merchant rules denied the transaction.`P`The transaction is pending. The transaction was created but waits for another payment process to complete, such as an ACH transaction, before the status changes to `S`.`S`The transaction successfully completed without a denial and after any pending statuses.`V`A successful transaction was reversed and funds were refunded to the original sender. |
| `transaction_amount` | string | No | Filters the transactions in the response by a gross transaction amount range. Specify the range as `\<start-range> TO \<end-range>`, where `\<start-range>` is the lower limit of the gross PayPal transaction amount and `\<end-range>` is the upper limit of the gross transaction amount. Specify the amounts in lower denominations. For example, to search for transactions from $5.00 to $10.05, specify `[500 TO 1005]`.**Note:**The values must be URL encoded. |
| `transaction_currency` | string | No | Filters the transactions in the response by a [three-character ISO-4217 currency code](/api/rest/reference/currency-codes/) for the PayPal transaction currency. |
| `start_date` | string (max_len:64) | Yes | Filters the transactions in the response by a start date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required. Fractional seconds are optional. |
| `end_date` | string (max_len:64) | Yes | Filters the transactions in the response by an end date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required. Fractional seconds are optional. The maximum supported range is 31 days. |
| `payment_instrument_type` | string | No | Filters the transactions in the response by a payment instrument type. Value is either:- `CREDITCARD`. Returns a direct credit card transaction with a corresponding value.- `DEBITCARD`. Returns a debit card transaction with a corresponding value.If you omit this parameter, the API does not apply this filter. |
| `store_id` | string | No | Filters the transactions in the response by a store ID. |
| `terminal_id` | string | No | Filters the transactions in the response by a terminal ID. |
| `fields` | string (max_len:100) | No | List of fields that are to be returned in the response. Possible value for fields are last_failed_payment and plan. |
| `balance_affecting_records_only` | string | No | Indicates whether the response includes only balance-impacting transactions or all transactions. Value is either:- `Y`. The default. The response includes only balance transactions.- `N`. The response includes all transactions. |
| `page_size` | integer (1..5) | No | A non-negative, non-zero integer indicating the maximum number of results to return at one time. |
| `page` | integer (1..10) | No | A non-negative, non-zero integer representing the page of the results. |

## Response 200

**Response Content-Type:** `application/json`

A successful request returns the HTTP `200 OK` status code and a JSON response
body that lists transactions .

```jsonc
{
  "transaction_details": [  // array of reporting_transactions.transaction_detail, optional
    {
      "transaction_info": {
        "paypal_account_id": "string",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[a-zA-Z0-9]*$", The ID of the PayPal account of the counterparty.
        "transaction_id": "string",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[a-zA-Z0-9]*$", The PayPal-generated transaction ID.
        "paypal_reference_id": "string",  // string, optional, minLength: 1, maxLength: 24, pattern: "^[a-zA-Z0-9]*$", The PayPal-generated base ID. PayPal exclusive. Cannot be altered. Defined as a related, pre-existing transaction or event.
        "paypal_reference_id_type": "ODR",  // string, optional, minLength: 3, maxLength: 3, pattern: "^[a-zA-Z0-9]*$", enum: "ODR", "TXN", "SUB", "PAP", The PayPal reference ID type.
        "transaction_event_code": "string",  // string, optional, minLength: 1, maxLength: 5, pattern: "^[a-zA-Z0-9]*$", A five-digit transaction event code that classifies the transaction type based on money movement and debit or credit. For example, <code>T0001</code>. See [Transaction event codes](/docs/integration/direct/transaction-search/transaction-event-codes/).
        "transaction_initiation_date": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
        "transaction_updated_date": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
        "transaction_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "fee_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "discount_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "insurance_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "sales_tax_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "shipping_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "shipping_discount_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "shipping_tax_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "other_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "tip_amount": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "transaction_status": "string",  // string, optional, minLength: 1, maxLength: 1, pattern: "^[a-zA-Z0-9]*$", A code that indicates the transaction status. Value is:<table><thead><tr><th>Status&nbsp;code</th><th>Description</th></tr></thead><tbody><tr><td><code>D</code></td><td>PayPal or merchant rules denied the transaction.</td></tr><tr><td><code>P</code></td><td>The transaction is pending. The transaction was created but waits for another payment process to complete, such as an ACH transaction, before the status changes to <code>S</code>.</td></tr><tr><td><code>S</code></td><td>The transaction successfully completed without a denial and after any pending statuses.</td></tr><tr><td><code>V</code></td><td>A successful transaction was fully reversed and funds were refunded to the original sender.</td></tr></tbody></table>
        "transaction_subject": "string",  // string, optional, minLength: 1, maxLength: 256, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The subject of payment. The payer passes this value to the payee. The payer controls this data through the interface through which he or she sends the data.
        "transaction_note": "string",  // string, optional, minLength: 1, maxLength: 4000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", A special note that the payer passes to the payee. Might contain special customer requests, such as shipping instructions.
        "payment_tracking_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[a-zA-Z0-9]*$", The payment tracking ID, which is a unique ID that partners specify to either get information about a payment or request a refund.
        "bank_reference_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[a-zA-Z0-9]*$", The bank reference ID. The bank provides this value for an ACH transaction.
        "ending_balance": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "available_balance": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "invoice_id": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The invoice ID that is sent by the merchant with the transaction.<blockquote><strong>Note:</strong> If an invoice ID was sent with the capture request, the value is reported. Otherwise, the invoice ID of the authorizing transaction is reported.</blockquote>
        "custom_field": "string",  // string, optional, minLength: 1, maxLength: 127, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The merchant-provided custom text.<blockquote><strong>Note:</strong> Usually, this field includes the unique ID for payments made with MassPay type transaction.</blockquote>
        "protection_eligibility": "string",  // string, optional, minLength: 1, maxLength: 2, pattern: "^[a-zA-Z0-9]*$", Indicates whether the transaction is eligible for protection. Value is:<ul><li><code>01</code>. Eligible.</li><li><code>02</code>. Not eligible</li><li><code>03</code>. Partially eligible.</li></ul>
        "credit_term": "string",  // string, optional, minLength: 1, maxLength: 25, pattern: "^[a-zA-Z0-9.]*$", The credit term. The time span covered by the installment payments as expressed in the term length plus the length time unit code.
        "credit_transactional_fee": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "credit_promotional_fee": {
          "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
          "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
        },
        "annual_percentage_rate": "string",  // string, format: ppaas_common_percentage_v2, optional, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
        "payment_method_type": "string",  // string, optional, minLength: 1, maxLength: 20, pattern: "^[a-zA-Z0-9-]*$", The payment method that was used for a transaction. Value is <code>PUI</code>, <code>installment</code>, or <code>mEFT</code>.<blockquote><strong>Note:</strong> Appears only for pay upon invoice (PUI), installment, and mEFT transactions. Merchants and partners in the EMEA region can use this attribute to note transactions that attract turn-over tax.</blockquote>
        "instrument_type": "string",  // string, optional, minLength: 1, maxLength: 64, A high-level classification of the type of financial instrument that was used to fund a payment. The pattern is not provided because the value is defined by an external party. E.g. PAYPAL, CREDIT_CARD, DEBIT_CARD, APPLE_PAY, BANK , VENMO ,Pay Upon Invoice, Pay Later  or <a href="https://developer.paypal.com/docs/checkout/integration-features/alternative-payment-methods/" title="Link to available APM list">Alternative Payment Methods (APM)</a>.
        "instrument_sub_type": "string"  // string, optional, minLength: 1, maxLength: 64, A finer-grained classification of the financial instrument that was used to fund a payment. For example, `Visa card` or a `Mastercard` for a credit card, BANKCARD ,DISCOVER etc. The pattern is not provided because the value is defined by an external party.
      },
      "payer_info": {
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
      },
      "shipping_info": {
        "name": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The recipient's name.
        "method": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The shipping method that is associated with this order.
        "address": {
          "line1": "string",  // string, required, The first line of the address. For example, number or street.
          "line2": "string",  // string, optional, The second line of the address. For example, suite or apartment number.
          "city": "string",  // string, required, The city name.
          "state": "string",  // string, optional, The [code](/docs/api/reference/state-codes/) for a US state or the equivalent for other countries. Required for transactions if the address is in one of these countries: [Argentina](/docs/api/reference/state-codes/#argentina), [Brazil](/docs/api/reference/state-codes/#brazil), [Canada](/docs/api/reference/state-codes/#canada), [China](/docs/api/reference/state-codes/#china), [India](/docs/api/reference/state-codes/#india), [Italy](/docs/api/reference/state-codes/#italy), [Japan](/docs/api/reference/state-codes/#japan), [Mexico](/docs/api/reference/state-codes/#mexico), [Thailand](/docs/api/reference/state-codes/#thailand), or [United States](/docs/api/reference/state-codes/#usa). Maximum length is 40 single-byte characters.
          "country_code": "string",  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/docs/integration/direct/rest/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
          "postal_code": "string"  // string, optional, The postal code, which is the zip code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        },
        "secondary_shipping_address": {
          "line1": "string",  // string, required, The first line of the address. For example, number or street.
          "line2": "string",  // string, optional, The second line of the address. For example, suite or apartment number.
          "city": "string",  // string, required, The city name.
          "state": "string",  // string, optional, The [code](/docs/api/reference/state-codes/) for a US state or the equivalent for other countries. Required for transactions if the address is in one of these countries: [Argentina](/docs/api/reference/state-codes/#argentina), [Brazil](/docs/api/reference/state-codes/#brazil), [Canada](/docs/api/reference/state-codes/#canada), [China](/docs/api/reference/state-codes/#china), [India](/docs/api/reference/state-codes/#india), [Italy](/docs/api/reference/state-codes/#italy), [Japan](/docs/api/reference/state-codes/#japan), [Mexico](/docs/api/reference/state-codes/#mexico), [Thailand](/docs/api/reference/state-codes/#thailand), or [United States](/docs/api/reference/state-codes/#usa). Maximum length is 40 single-byte characters.
          "country_code": "string",  // string, format: ppaas_common_country_code_v2, required, minLength: 2, maxLength: 2, pattern: "^([A-Z]{2}|C2)$", The [two-character ISO 3166-1 code](/docs/integration/direct/rest/country-codes/) that identifies the country or region.<blockquote><strong>Note:</strong> The country code for Great Britain is <code>GB</code> and not <code>UK</code> as used in the top-level domain names for that country. Use the `C2` country code for China worldwide for comparable uncontrolled price (CUP) method, bank card, and cross-border transactions.</blockquote>
          "postal_code": "string"  // string, optional, The postal code, which is the zip code or equivalent. Typically required for countries with a postal code or an equivalent. See [postal code](https://en.wikipedia.org/wiki/Postal_code).
        }
      },
      "cart_info": {
        "item_details": [  // array of reporting_transactions.item_detail, optional
          {
            "item_code": "string",  // string, optional, minLength: 1, maxLength: 1000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", An item code that identifies a merchant's goods or service.
            "item_name": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The item name.
            "item_description": "string",  // string, optional, minLength: 1, maxLength: 2000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The item description.
            "item_options": "string",  // string, optional, minLength: 1, maxLength: 4000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The item options. Describes option choices on the purchase of the item in some detail.
            "item_quantity": "string",  // string, optional, minLength: 1, maxLength: 4000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The number of purchased units of goods or a service.
            "item_unit_price": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "item_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "discount_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "adjustment_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "gift_wrap_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "tax_percentage": "string",  // string, format: ppaas_common_percentage_v2, optional, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The percentage, as a fixed-point, signed decimal number. For example, define a 19.99% interest rate as `19.99`.
            "tax_amounts": [  // array of reporting_transactions.item_detail_tax_amount, optional
              {
                "tax_amount": {
                  "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
                  "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
                }
              }
            ],
            "basic_shipping_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "extra_shipping_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "handling_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "insurance_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "total_item_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "invoice_number": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The invoice number. An alphanumeric string that identifies a billing for a merchant.
            "checkout_options": [  // array of reporting_transactions.checkout_option, optional
              {
                "checkout_option_name": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option name, such as `color` or `texture`.
                "checkout_option_value": "string"  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The checkout option value. For example, the checkout option `color` might be `blue` or `red` while the checkout option `texture` might be `smooth` or `rippled`.
              }
            ]
          }
        ],
        "tax_inclusive": false,  // boolean, optional, Indicates whether the item amount or the shipping amount already includes tax.
        "paypal_invoice_id": "string"  // string, optional, minLength: 1, maxLength: 127, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The ID of the invoice. Appears for only PayPal-generated invoices.
      },
      "store_info": {
        "store_id": "string",  // string, optional, minLength: 1, maxLength: 100, pattern: "^[a-zA-Z0-9]*$", The ID of a store for a merchant in the system of record.
        "terminal_id": "string"  // string, optional, minLength: 1, maxLength: 60, pattern: "^[a-zA-Z0-9]*$", The terminal ID for the checkout stand in a merchant store.
      },
      "auction_info": {
        "auction_site": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The name of the auction site.
        "auction_item_site": "string",  // string, optional, minLength: 1, maxLength: 4000, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The auction site URL.
        "auction_buyer_id": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The ID of the buyer who makes the purchase in the auction. This ID might be different from the payer ID provided for the payment.
        "auction_closing_date": "string"  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
      },
      "incentive_info": {
        "incentive_details": [  // array of reporting_transactions.incentive_detail, optional
          {
            "incentive_type": "string",  // string, optional, minLength: 1, maxLength: 500, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The type of incentive, such as a special offer or coupon.
            "incentive_code": "string",  // string, optional, minLength: 1, maxLength: 200, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The code that identifies an incentive, such as a coupon.
            "incentive_amount": {
              "currency_code": "string",  // string, format: ppaas_common_currency_code_v2, required, minLength: 3, maxLength: 3, The [three-character ISO-4217 currency code](/docs/integration/direct/rest/currency-codes/) that identifies the currency.
              "value": "string"  // string, required, maxLength: 32, pattern: "^((-?[0-9]+)|(-?([0-9]+)?[.][0-9]+))$", The value, which might be:<ul><li>An integer for currencies like `JPY` that are not typically fractional.</li><li>A decimal fraction for currencies like `TND` that are subdivided into thousandths.</li></ul>For the required number of decimal places for a currency code, see [Currency Codes](/docs/integration/direct/rest/currency-codes/).
            },
            "incentive_program_code": "string"  // string, optional, minLength: 1, maxLength: 100, pattern: "^[a-zA-Z0-9_'\-., ":;\!?]*$", The incentive program code that identifies a merchant loyalty or incentive program.
          }
        ]
      }
    }
  ],
  "account_number": "string",  // string, optional, minLength: 1, maxLength: 255, pattern: "^[a-zA-Z0-9]*$", The merchant account number.
  "start_date": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "end_date": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "last_refreshed_datetime": "string",  // string, format: ppaas_date_time_v3, optional, minLength: 20, maxLength: 64, pattern: "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[1-2][0-9]|3[0-1])[T,t]([0-1][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)([.][0-9]+)?([Zz]|[+-][0-9]{2}:[0-9]{2})$", The date and time, in [Internet date and time format](https://tools.ietf.org/html/rfc3339#section-5.6). Seconds are required while fractional seconds are optional.<blockquote><strong>Note:</strong> The regular expression provides guidance but does not reject all invalid dates.</blockquote>
  "page": 0,  // integer, optional, min: 0, max: 2147483647, A zero-relative index of transactions.
  "total_items": 0,  // integer, optional, min: 0, max: 2147483647, The total number of transactions as an integer beginning with the specified `page` in the full result and not just in this response.
  "total_pages": 0,  // integer, optional, min: 0, max: 2147483647, The total number of pages, as an `integer`, when the `total_items` is divided into pages of the specified `page_size`.
  "links": [  // array of reporting_transactions.link_description, optional
    {
      "href": "string",  // string, required, The complete target URL. To make the related call, combine the method with this [URI Template-formatted](https://tools.ietf.org/html/rfc6570) link. For pre-processing, include the `$`, `(`, and `)` characters. The `href` is the key HATEOAS component that links a completed call with a subsequent call.
      "rel": "string",  // string, required, The [link relation type](https://tools.ietf.org/html/rfc5988#section-4), which serves as an ID for a link that unambiguously describes the semantics of the link. See [Link Relations](https://www.iana.org/assignments/link-relations/link-relations.xhtml).
      "method": "GET"  // string, optional, enum: "GET", "POST", "PUT", "DELETE", "HEAD", "CONNECT", "OPTIONS", "PATCH", The HTTP method required to make the related call.
    }
  ]
}
```

## Response default

**Response Content-Type:** `application/json`

The default response.

See
[billing_subscriptions.error_default](../../schemas/billing_subscriptions.error_default.md)
