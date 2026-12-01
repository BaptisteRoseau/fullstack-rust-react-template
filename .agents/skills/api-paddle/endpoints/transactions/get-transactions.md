# GET /transactions

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/transactions` |
| **Full URL** | `https://sandbox-api.paddle.com/transactions` |
| **Full URL** | `https://api.paddle.com/transactions` |
| **Auth** | BearerAuth |
| **Docs** | [List transactions](https://developer.paddle.com/api-reference/transactions/list-transactions) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `include` | array | No | Include related entities in the response. Use a comma-separated list to specify multiple entities. |
| `id` | array | No | Return only the IDs specified. Use a comma-separated list to get multiple entities. |
| `after` | string | No | Return entities after the specified Paddle ID when working with paginated endpoints. Used in the `meta.pagination.next` URL in responses for list operations. |
| `billed_at` | string | No | Return entities billed at a specific time. Pass an RFC 3339 datetime string, or use `[LT]` (less than), `[LTE]` (less than or equal to), `[GT]` (greater than), or `[GTE]` (greater than or equal to) operators. For example, `billed_at=2023-04-18T17:03:26` or `billed_at[LT]=2023-04-18T17:03:26`. |
| `collection_mode` | string (`automatic`, `manual`) | No | Return entities that match the specified collection mode. |
| `created_at` | string | No | Return entities created at a specific time. Pass an RFC 3339 datetime string, or use `[LT]` (less than), `[LTE]` (less than or equal to), `[GT]` (greater than), or `[GTE]` (greater than or equal to) operators. For example, `created_at=2023-04-18T17:03:26` or `created_at[LT]=2023-04-18T17:03:26`. |
| `customer_id` | array | No | Return entities related to the specified customer. Use a comma-separated list to specify multiple customer IDs. |
| `invoice_number` | array | No | Return entities that match the invoice number. Use a comma-separated list to specify multiple invoice numbers. |
| `origin` | array | No | Return entities related to the specified origin. Use a comma-separated list to specify multiple origins. |
| `order_by` | string | No | Order returned entities by the specified field and direction (`[ASC]` or `[DESC]`). For example, `?order_by=id[ASC]`.  Valid fields for ordering: `billed_at`, `created_at`, `id`, and `updated_at`. |
| `status` | array | No | Return entities that match the specified status. Use a comma-separated list to specify multiple status values. |
| `subscription_id` | any | No | Return entities related to the specified subscription. Use a comma-separated list to specify multiple subscription IDs. Pass `null` to return entities that aren't related to any subscription. |
| `per_page` | integer (≤30) | No | Set how many entities are returned per page. Paddle returns the maximum number of results if a number greater than the maximum is requested. Check `meta.pagination.per_page` in the response to see how many were returned.  Default: `30`; Maximum: `30`. |
| `updated_at` | string | No | Return entities updated at a specific time. Pass an RFC 3339 datetime string, or use `[LT]` (less than), `[LTE]` (less than or equal to), `[GT]` (greater than), or `[GTE]` (greater than or equal to) operators. For example, `updated_at=2023-04-18T17:03:26` or `updated_at[LT]=2023-04-18T17:03:26`. |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": [  // array of TransactionIncludes, required
    {
      "id": "string",  // string, required
      "status": "draft",  // string, required, enum: "draft", "ready", "billed", "paid", "completed", "canceled", "past_due", Status of this transaction. You may set a transaction to `billed` or `canceled`, other statuses are set automatically by Paddle. Automatically-collected transactions may return `completed` if payment is captured successfully, or `past_due` if payment failed.
      "customer_id": null,  // any, required, Paddle ID of the customer that this transaction is for, prefixed with `ctm_`.
      "address_id": null,  // any, required, Paddle ID of the address that this transaction is for, prefixed with `add_`.
      "business_id": null,  // any, required, Paddle ID of the business that this transaction is for, prefixed with `biz_`.
      "custom_data": null,  // any, required, Your own structured key-value data.
      "currency_code": "string",  // string, required, Supported three-letter ISO 4217 currency code. Must be `USD`, `EUR`, or `GBP` if `collection_mode` is `manual`.
      "origin": "string",  // string, required, Describes how this transaction was created.
      "subscription_id": null,  // any, required, Paddle ID of the subscription that this transaction is for, prefixed with `sub_`.
      "invoice_id": null,  // any, required, pattern: "^inv_[a-z\d]{26}$", Paddle ID of the invoice that this transaction is related to, prefixed with `inv_`. Used for compatibility with the Paddle Invoice API, which is now deprecated. This field is scheduled to be removed in the next version of the Paddle API.
      "invoice_number": null,  // any, required, Invoice number for this transaction. Automatically generated by Paddle when you mark a transaction as `billed` where `collection_mode` is `manual`.
      "collection_mode": "automatic",  // string, required, How payment is collected for this transaction. `automatic` for checkout, `manual` for invoices.
      "discount_id": null,  // any, required, Paddle ID of the discount applied to this transaction, prefixed with `dsc_`.
      "billing_details": null,  // any, required, Details for invoicing. Required if `collection_mode` is `manual`.
      "billing_period": null,  // any, required, Time period that this transaction is for. Set automatically by Paddle for subscription renewals to describe the period that charges are for.
      "items": [  // array of TransactionItem, required
        {
          "price": {
            "id": "string",  // string, required
            "product_id": "string",  // string, required, Paddle ID for the product that this price is for, prefixed with `pro_`.
            "description": "string",  // string, required, minLength: 2, maxLength: 500, Internal description for this price, not shown to customers. Typically notes for your team.
            "type": "standard",  // string, required
            "name": null,  // any, required
            "billing_cycle": null,  // any, required, How often this price should be charged. `null` if price is non-recurring (one-time).
            "trial_period": null,  // any, required, Trial period for the product related to this price. The billing cycle begins once the trial period is over. `null` for no trial period. Requires `billing_cycle`.
            "tax_mode": "account_setting",  // string, required
            "unit_price": {
              "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
              "currency_code": "USD"  // string, required, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
            },
            "unit_price_overrides": [  // array of UnitPriceOverride, required
              {
                "country_codes": [  // array of CountryCode, required
                  null
                ],
                "unit_price": {
                  "amount": "string",  // string, required, Amount in the lowest denomination for the currency, e.g. 10 USD = 1000 (cents). Although represented as a string, this value must be a valid integer.
                  "currency_code": "USD"  // string, required, enum: "USD", "EUR", "GBP", "JPY", "AUD", "CAD", "CHF", "HKD", "SGD", "SEK", "ARS", "BRL", "CLP", "CNY", "COP", "CZK", "DKK", "HUF", "ILS", "INR", "KRW", "MXN", "NOK", "NZD", "PEN", "PLN", "RUB", "THB", "TRY", "TWD", "UAH", "VND", "ZAR", Supported three-letter ISO 4217 currency code.
                }
              }
            ],
            "quantity": {
              "minimum": 1,  // integer, required, min: 1, max: 999999999, Minimum quantity of the product related to this price that can be bought. Required if `maximum` set.
              "maximum": 100  // integer, required, min: 1, max: 999999999, Maximum quantity of the product related to this price that can be bought. Required if `minimum` set. Must be greater than or equal to the `minimum` value.
            },
            "status": "active",  // string, required
            "custom_data": null,  // any, required, Your own structured key-value data.
            "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
            "created_at": "string",  // string, required
            "updated_at": "string"  // string, required
          },
          "quantity": 0,  // integer, required, Quantity of this item on the transaction.
          "proration": null  // any, required, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
        }
      ],
      "details": {
        "tax_rates_used": [  // array of TransactionDetailsTaxRatesUsedItem, required
          {
            "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction.
            "totals": {
              "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
              "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
              "tax": "string",  // string, required, Total tax on the subtotal.
              "total": "string"  // string, required, Total after discount and tax.
            }
          }
        ],
        "totals": {
          "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
          "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
          "tax": "string",  // string, required, Total tax on the subtotal.
          "total": "string",  // string, required, Total after discount and tax.
          "credit": "string",  // string, required, Total credit applied to this transaction. This includes credits applied using a customer's credit balance and adjustments to a `billed` transaction.
          "credit_to_balance": "string",  // string, required, Additional credit generated from negative `details.line_items`. This credit is added to the customer balance.
          "balance": "string",  // string, required, Total due on a transaction after credits and any payments.
          "grand_total": "string",  // string, required, Total due on a transaction after credits but before any payments.
          "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
          "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
          "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the Paddle fee. `null` until the transaction is `completed` and the fee is processed.
          "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
        },
        "adjusted_totals": {
          "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
          "tax": "string",  // string, required, Total tax on the subtotal.
          "total": "string",  // string, required, Total after tax.
          "grand_total": "string",  // string, required, Total due after credits but before any payments.
          "grand_total_tax": "string",  // string, required, Net tax amount included in `grand_total`. Equals the full `tax` amount unless credits are applied, in which case this value is proportionally reduced.
          "fee": null,  // any, required, Total fee taken by Paddle for this transaction. `null` until the transaction is `completed` and the fee is processed.
          "retained_fee": "string",  // string, required, Total Paddle fees retained for this adjustment.
          "earnings": null,  // any, required, Total earnings for this transaction. This is the total minus the fee. `null` until the transaction is `completed` and the fee is processed.
          "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code of the currency used for this transaction.
        },
        "payout_totals": null,  // any, required, Breakdown of the payout total for a transaction. `null` until the transaction is `completed`. Returned in your payout currency.
        "adjusted_payout_totals": null,  // any, required, Breakdown of the payout total for a transaction after adjustments. `null` until the transaction is `completed`.
        "line_items": [  // array of TransactionDetailsLineItem, required
          {
            "price_id": "string",  // string, required, Paddle ID for the price related to this transaction line item, prefixed with `pri_`.
            "quantity": 0,  // integer, required, Quantity of this transaction line item.
            "proration": null,  // any, required, How proration was calculated for this item. Populated when a transaction is created from a subscription change, where `proration_billing_mode` was `prorated_immediately` or `prorated_next_billing_period`. Set automatically by Paddle.
            "tax_rate": "string",  // string, required, Rate used to calculate tax for this transaction line item.
            "unit_totals": {
              "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
              "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
              "tax": "string",  // string, required, Total tax on the subtotal.
              "total": "string"  // string, required, Total after discount and tax.
            },
            "totals": {
              "subtotal": "string",  // string, required, Subtotal before discount, tax, and deductions. If an item, unit price multiplied by quantity.
              "discount": "string",  // string, required, Total discount as a result of any discounts applied.  Except for percentage discounts, Paddle applies tax to discounts based on the line item `price.tax_mode`. If `price.tax_mode` for a line item is `internal`, Paddle removes tax from the discount applied.
              "tax": "string",  // string, required, Total tax on the subtotal.
              "total": "string"  // string, required, Total after discount and tax.
            },
            "product": {
              "id": "string",  // string, required
              "name": "string",  // string, required, minLength: 1, maxLength: 200, Name of this product.
              "description": null,  // any, required, maxLength: 2048, Short description for this product.
              "type": "standard",  // string, required
              "tax_category": "digital-goods",  // string, required, enum: "digital-goods", "ebooks", "implementation-services", "professional-services", "saas", "software-programming-services", "standard", "training-services", "website-hosting", Tax category for this product. Used for charging the correct rate of tax. Selected tax category must be enabled on your Paddle account.
              "image_url": null,  // any, required, Image for this product. Included in the checkout and on some customer documents.
              "custom_data": null,  // any, required, Your own structured key-value data.
              "status": "active",  // string, required
              "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
              "created_at": "string",  // string, required
              "updated_at": "string"  // string, required
            },
            "id": "string"  // string, required
          }
        ]
      },
      "payments": [  // array of TransactionPaymentAttempt, required
        {
          "payment_attempt_id": "string",  // string, required, UUID for this payment attempt.
          "stored_payment_method_id": "string",  // string, required, UUID for the stored payment method used for this payment attempt. Deprecated - use `payment_method_id` instead.
          "payment_method_id": null,  // any, required, Paddle ID of the payment method used for this payment attempt, prefixed with `paymtd_`.
          "amount": "string",  // string, required, Amount for collection in the lowest denomination of a currency (e.g. cents for USD).
          "status": "authorized",  // string, required, enum: "authorized", "authorized_flagged", "canceled", "captured", "error", "action_required", "pending_no_action_required", "created", "unknown", "dropped", Status of this payment attempt.
          "error_code": null,  // any, required, Reason why a payment attempt failed. Returns `null` if payment captured successfully.
          "method_details": {
            "type": "alipay",  // string, required, enum: "alipay", "apple_pay", "bancontact", "blik", "card", "google_pay", "ideal", "kakao_pay", "korea_local", "south_korea_local_card", "mb_way", "naver_pay", "offline", "payco", "paypal", "pix", "samsung_pay", "unknown", "upi", "wechat_pay", "wire_transfer", Type of payment method used for this payment attempt.
            "underlying_details": null,  // any, required
            "south_korea_local_card": null,  // any, required, Information about the Korean credit or debit card used to pay. `null` unless `type` is `south_korea_local_card`.
            "card": null,  // any, required, Information about the credit or debit card used to pay. `null` unless `type` is `card`.
            "paypal": null  // any, required, Information about the PayPal account used to pay. `null` unless `type` is `paypal`.
          },
          "created_at": "string",  // string, format: date-time, required, RFC 3339 datetime string of when this entity was created. Set automatically by Paddle.
          "captured_at": null  // any, required, RFC 3339 datetime string of when this payment was captured. `null` if `status` is not `captured`.
        }
      ],
      "checkout": null,  // any, required
      "created_at": "string",  // string, required
      "updated_at": "string",  // string, required
      "billed_at": null,  // any, required, RFC 3339 datetime string of when this transaction was marked as `billed`. `null` for transactions that aren't `billed` or `completed`. Set automatically by Paddle.
      "revised_at": null,  // any, required, RFC 3339 datetime string of when a transaction was revised. Revisions describe an update to customer information for a billed or completed transaction. `null` if not revised. Set automatically by Paddle.
      "address": {
        "id": "string",  // string, required
        "customer_id": "string",  // string, required, Paddle ID for the customer related to this address, prefixed with `ctm_`.
        "description": null,  // any, required
        "first_line": null,  // any, required
        "second_line": null,  // any, required
        "city": null,  // any, required
        "postal_code": null,  // any, required
        "region": null,  // any, required
        "country_code": null,  // any, required, Supported two-letter ISO 3166-1 alpha-2 country code for this address.
        "custom_data": null,  // any, required, Your own structured key-value data.
        "status": "active",  // string, required
        "created_at": "string",  // string, required
        "updated_at": "string",  // string, required
        "import_meta": null  // any, required
      },
      "adjustments": [  // array of Adjustment, optional
        {
          "id": "string",  // string, required
          "action": "credit",  // string, required, enum: "credit", "refund", "chargeback", "chargeback_reverse", "chargeback_warning", "chargeback_warning_reverse", "credit_reverse", How this adjustment impacts the related transaction.
          "type": "partial",  // string, required
          "transaction_id": "string",  // string, required, Paddle ID of the transaction that this adjustment is for, prefixed with `txn_`.
          "subscription_id": null,  // any, required, Paddle ID for the subscription related to this adjustment, prefixed with `sub_`. Set automatically by Paddle based on the `subscription_id` of the related transaction.
          "customer_id": "string",  // string, required, Paddle ID for the customer related to this adjustment, prefixed with `ctm_`. Set automatically by Paddle based on the `customer_id` of the related transaction.
          "reason": "string",  // string, required, Why this adjustment was created. Appears in the Paddle dashboard. Retained for record-keeping purposes.
          "credit_applied_to_balance": null,  // any, optional, Whether this adjustment was applied to the related customer's credit balance. Only returned for `credit` adjustments.
          "currency_code": "string",  // string, required, Three-letter ISO 4217 currency code for this adjustment. Set automatically by Paddle based on the `currency_code` of the related transaction.
          "status": "string",  // string, required
          "items": [  // array of object, required
            {
              "id": "string",  // string, required, Unique Paddle ID for this adjustment item, prefixed with `adjitm_`.
              "item_id": "string",  // string, required, Paddle ID for the transaction item that this adjustment item relates to, prefixed with `txnitm_`.
              "type": "string",  // string, required, Type of adjustment for this transaction item. `tax` adjustments are automatically created by Paddle. Include `amount` when creating a `partial` adjustment.
              "amount": null,  // any, required, Amount adjusted for this transaction item. Required when item `type` is `partial`.
              "proration": null,  // any, required, How proration was calculated for this adjustment item.
              "totals": {
                "subtotal": "string",  // string, required, Amount multiplied by quantity.
                "tax": "string",  // string, required, Total tax on the subtotal.
                "total": "string"  // string, required, Total after tax.
              }
            }
          ],
          "totals": {
            "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
            "tax": "string",  // string, required, Total tax on the subtotal.
            "total": "string",  // string, required, Total after tax.
            "fee": "string",  // string, required, Total fee taken by Paddle for this adjustment.
            "retained_fee": "string",  // string, optional, Paddle fees retained for this adjustment.
            "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned.
            "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for this adjustment.
          },
          "payout_totals": null,  // any, required, Breakdown of how this adjustment affects your payout balance.
          "tax_rates_used": [  // array of AdjustmentTaxRatesUsed, required
            {
              "tax_rate": "string",  // string, required, Rate used to calculate tax for this adjustment.
              "totals": {
                "subtotal": "string",  // string, required, Total before tax. For tax adjustments, the value is 0.
                "tax": "string",  // string, required, Total tax on the subtotal.
                "total": "string"  // string, required, Total after tax.
              }
            }
          ],
          "created_at": "string",  // string, required
          "updated_at": "string"  // string, required
        }
      ],
      "adjustments_totals": {
        "subtotal": "string",  // string, required, Total before tax.
        "tax": "string",  // string, required, Total tax on the subtotal.
        "total": "string",  // string, required, Total after tax.
        "fee": "string",  // string, required, Total fee taken by Paddle.
        "retained_fee": "string",  // string, required, Total gateway fee retained by Paddle.
        "earnings": "string",  // string, required, Total earnings. This is the subtotal minus the fee. For tax adjustments, this value is negative, which means a positive effect in the transaction earnings. This is because the fee is originally calculated from the transaction total, so if a tax adjustment is made, then the fee portion of it is returned. As a result, the earnings from all the adjustments performed could be either negative, positive or zero.
        "breakdown": {
          "credit": "string",  // string, required, Total amount of credit adjustments.
          "refund": "string",  // string, required, Total amount of refund adjustments.
          "chargeback": "string"  // string, required, Total amount of chargeback adjustments.
        },
        "currency_code": "string"  // string, required, Three-letter ISO 4217 currency code used for adjustments for this transaction.
      },
      "business": {
        "id": "string",  // string, required
        "customer_id": "string",  // string, required, Paddle ID for the customer related to this business, prefixed with `ctm_`.
        "name": "string",  // string, required, minLength: 1, Name of this business.
        "company_number": null,  // any, required, maxLength: 1024, Company number for this business.
        "tax_identifier": null,  // any, required, maxLength: 1024, Tax or VAT Number for this business.
        "status": "active",  // string, required
        "contacts": [  // array of BusinessContactsItem, required
          {
            "name": "string",  // string, required, Full name of this contact.
            "email": "string"  // string, required, Email address for this contact.
          }
        ],
        "created_at": "string",  // string, required
        "updated_at": "string",  // string, required
        "custom_data": null,  // any, required, Your own structured key-value data.
        "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
      },
      "customer": {
        "id": "string",  // string, required
        "name": null,  // any, required, Full name of this customer. Required when creating transactions where `collection_mode` is `manual` (invoices).
        "email": "string",  // string, required, Email address for this customer.
        "marketing_consent": false,  // boolean, required, Whether this customer opted into marketing from you. `false` unless customers check the marketing consent box when using Paddle Checkout. Set automatically by Paddle.
        "status": "active",  // string, required
        "custom_data": null,  // any, required, Your own structured key-value data.
        "locale": "en",  // string, required, Valid IETF BCP 47 short form locale tag. If omitted, defaults to `en`.
        "created_at": "string",  // string, required
        "updated_at": "string",  // string, required
        "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
      },
      "discount": {
        "id": "string",  // string, required
        "status": "active",  // string, required
        "description": "string",  // string, required, minLength: 1, maxLength: 500, Short description for this discount for your reference. Not shown to customers.
        "enabled_for_checkout": true,  // boolean, required, Whether this discount can be redeemed by customers at checkout (`true`) or not (`false`).
        "code": null,  // any, required, Unique code that customers can use to redeem this discount at checkout. Not case-sensitive.
        "type": "flat",  // string, required, enum: "flat", "flat_per_seat", "percentage", Type of discount. Determines how this discount impacts the checkout or transaction total.
        "mode": "standard",  // string, required
        "amount": "string",  // string, required, Amount to discount by. For `percentage` discounts, must be an amount between `0.01` and `100`. For `flat` and `flat_per_seat` discounts, amount in the lowest denomination for a currency.
        "currency_code": null,  // any, required, Supported three-letter ISO 4217 currency code. Required where discount type is `flat` or `flat_per_seat`.
        "recur": false,  // boolean, required, Whether this discount applies for multiple subscription billing periods (`true`) or not (`false`).
        "maximum_recurring_intervals": null,  // any, required, min: 1, Number of subscription billing periods that this discount recurs for. Requires `recur`. `null` if this discount recurs forever.  Subscription renewals, midcycle changes, and one-time charges billed to a subscription aren't considered a redemption. `times_used` is not incremented in these cases.
        "usage_limit": null,  // any, required, min: 1, Maximum number of times this discount can be redeemed. This is an overall limit for this discount, rather than a per-customer limit. `null` if this discount can be redeemed an unlimited amount of times.  Paddle counts a usage as a redemption on a checkout, transaction, or the initial application against a subscription. Transactions created for subscription renewals, midcycle changes, and one-time charges aren't considered a redemption.  Paddle checks this limit when a discount is applied to a checkout or transaction, comparing it against `times_used` at that moment. As `times_used` only increments when a transaction completes, checkouts that are open at the same time can each pass this check, so in some cases a discount may be redeemed more times than this limit allows.
        "restrict_to": null,  // any, required, Product or price IDs that this discount is for. When including a product ID, all prices for that product can be discounted. `null` if this discount applies to all products and prices.
        "expires_at": null,  // any, required, RFC 3339 datetime string of when this discount expires. Discount can no longer be redeemed after this date has elapsed. `null` if this discount can be redeemed forever.  Expired discounts can't be redeemed against transactions or checkouts, but can be applied when updating subscriptions.
        "custom_data": null,  // any, required
        "times_used": 0,  // integer, required, How many times this discount has been redeemed. Automatically incremented by Paddle.  Paddle counts a usage as a redemption on a checkout, transaction, or subscription. Transactions created for subscription renewals, midcycle changes, and one-time charges aren't considered a redemption.  Incremented when a transaction completes, rather than when a discount is applied to a checkout. See `usage_limit` for how this affects enforcement of the limit.
        "discount_group_id": null,  // any, required, Paddle ID for the discount group related to this discount, prefixed with `dsg_`. `null` if not in a discount group.
        "created_at": "string",  // string, required
        "updated_at": "string",  // string, required
        "import_meta": null  // any, required, Import information for this entity. `null` if this entity is not imported.
      },
      "available_payment_methods": [  // array of PaymentMethodType, optional
        "alipay"
      ]
    }
  ],
  "meta": {
    "request_id": "string",  // string, required, Unique ID for the request relating to this response. Provide this when contacting Paddle support about a specific request.
    "pagination": {
      "per_page": 0,  // integer, required, Number of entities per page for this response. May differ from the number requested if the requested number is greater than the maximum.
      "next": "string",  // string, format: uri, required, URL containing the query parameters of the original request, along with the `after` parameter that marks the starting point of the next page. Always returned, even if `has_more` is `false`.
      "has_more": false,  // boolean, required, Whether this response has another page.
      "estimated_total": 0  // integer, optional, Estimated number of entities for this response.  For datasets with 100,000 or fewer matches, returns the exact count. For datasets with more than 100,000 matches, returns `100001` to indicate that more than 100,000 entities match. Returns `-1` when counting is skipped or couldn't be calculated.  Use `has_more` and `next` to page through all results rather than relying on `estimated_total` for an exact count.
    }
  }
}
```

## Response default

**Response Content-Type:** `application/json`

An unexpected error response.

See [ErrorResponse](../../schemas/error-response.md)
