# GET /subscriptions

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/subscriptions` |
| **Full URL** | `https://sandbox-api.paddle.com/subscriptions` |
| **Full URL** | `https://api.paddle.com/subscriptions` |
| **Auth** | BearerAuth |
| **Docs** | [List subscriptions](https://developer.paddle.com/api-reference/subscriptions/list-subscriptions) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | array | No | Return only the IDs specified. Use a comma-separated list to get multiple entities. |
| `after` | string | No | Return entities after the specified Paddle ID when working with paginated endpoints. Used in the `meta.pagination.next` URL in responses for list operations. |
| `per_page` | integer (≤200) | No | Set how many entities are returned per page. Paddle returns the maximum number of results if a number greater than the maximum is requested. Check `meta.pagination.per_page` in the response to see how many were returned.  Default: `50`; Maximum: `200`. |
| `address_id` | array | No | Return entities related to the specified address. Use a comma-separated list to specify multiple address IDs. |
| `collection_mode` | string (`automatic`, `manual`) | No | Return entities that match the specified collection mode. |
| `customer_id` | array | No | Return entities related to the specified customer. Use a comma-separated list to specify multiple customer IDs. |
| `order_by` | string | No | Order returned entities by the specified field and direction (`[ASC]` or `[DESC]`). For example, `?order_by=id[ASC]`.  Valid fields for ordering: `id`. |
| `price_id` | array | No | Return entities related to the specified price. Use a comma-separated list to specify multiple price IDs. |
| `scheduled_change_action` | array | No | Return subscriptions that have a scheduled change. Use a comma-separated list to specify multiple scheduled change actions. |
| `next_billed_at` | any | No | Return entities next billed at a specific time. Pass `null` to return entities with no next billing date. |
| `status` | array | No | Return entities that match the specified status. Use a comma-separated list to specify multiple status values. |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": [  // array of Subscription, required
    {
      "id": "string",  // string, required
      "status": "string",  // string, required
      "customer_id": "string",  // string, required, Paddle ID of the customer that this subscription is for, prefixed with `ctm_`.
      "address_id": "string",  // string, required, Paddle ID of the address that this subscription is for, prefixed with `add_`.
      "business_id": null,  // any, required, Paddle ID of the business that this subscription is for, prefixed with `biz_`.
      "currency_code": "string",  // string, required, Supported three-letter ISO 4217 currency code. Transactions for this subscription are created in this currency. Must be `USD`, `EUR`, or `GBP` if `collection_mode` is `manual`.
      "created_at": "string",  // string, required
      "updated_at": "string",  // string, required
      "started_at": null,  // any, required, RFC 3339 datetime string of when this subscription started. This may be different from `first_billed_at` if the subscription started in trial.
      "first_billed_at": null,  // any, required, RFC 3339 datetime string of when this subscription was first billed. This may be different from `started_at` if the subscription started in trial.
      "next_billed_at": null,  // any, required, RFC 3339 datetime string of when this subscription is next scheduled to be billed.
      "paused_at": null,  // any, required, RFC 3339 datetime string of when this subscription was paused. Set automatically by Paddle when the pause subscription operation is used. `null` if not paused.
      "canceled_at": null,  // any, required, RFC 3339 datetime string of when this subscription was canceled. Set automatically by Paddle when the cancel subscription operation is used. `null` if not canceled.
      "discount": null,  // any, required, Details of the discount applied to this subscription.
      "collection_mode": "automatic",  // string, required, How payment is collected for transactions created for this subscription. `automatic` for checkout, `manual` for invoices.
      "billing_details": null,  // any, required, Details for invoicing. Required if `collection_mode` is `manual`.
      "current_billing_period": null,  // any, required, Current billing period for this subscription. Set automatically by Paddle based on the billing cycle. `null` for `paused` and `canceled` subscriptions.
      "billing_cycle": {
        "interval": "string",  // string, required, Unit of time.
        "frequency": 0  // integer, required, min: 1, Amount of time.
      },
      "scheduled_change": null,  // any, required, Change that's scheduled to be applied to a subscription. Use the pause subscription, cancel subscription, and resume subscription operations to create scheduled changes. `null` if no scheduled changes.
      "management_urls": {
        "update_payment_method": null,  // any, format: uri, required, Link to the page for this subscription in the customer portal with the payment method update form pre-opened. Use as part of workflows to let customers update their payment details. `null` for manually-collected subscriptions.
        "cancel": "string",  // string, format: uri, required, Link to the page for this subscription in the customer portal with the subscription cancellation form pre-opened. Use as part of cancel subscription workflows.
        "view_subscription": "string"  // string, format: uri, required, Link to the page for this subscription in the customer portal, with no form pre-opened. Use to let customers manage the subscription themselves rather than sending them into one specific action.
      },
      "items": [  // array of ItemSubscription, required
        {
          "status": "string",  // string, required, Status of this subscription item. Set automatically by Paddle.
          "quantity": 0.0,  // number, required, min: 1, Quantity of this item on the subscription.
          "recurring": false,  // boolean, required, Whether this is a recurring item. `false` if one-time.
          "created_at": "string",  // string, required, RFC 3339 datetime string of when this item was added to this subscription.
          "updated_at": "string",  // string, required, RFC 3339 datetime string of when this item was last updated on this subscription.
          "previously_billed_at": null,  // any, required, RFC 3339 datetime string of when this item was last billed.
          "next_billed_at": null,  // any, required, RFC 3339 datetime string of when this item is next scheduled to be billed.
          "trial_dates": null,  // any, required, Trial dates for this item.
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
          }
        }
      ],
      "custom_data": null,  // any, required, Your own structured key-value data.
      "import_meta": null,  // any, required, Import information for this entity. `null` if this entity is not imported.
      "consent_requirements": [  // array of SubscriptionConsentRequirement, required
        {
          "id": "string",  // string, required, pattern: "^subconreq_[a-z\d]{26}$", Unique Paddle ID for this subscription consent requirement entity, prefixed with `subconreq_`.
          "requirement": "string",  // string, required, Type of consent required for successful renewal.
          "status": "string",  // string, required, Status of this consent requirement.
          "created_at": "string",  // string, required
          "consent_period": null,  // any, required, Period during which consent for this subscription can be granted. `null` if there is no `next_billed_at` or the consent requirement does not apply to the current billing period.
          "granted_at": null,  // any, required, RFC 3339 datetime string of when the customer granted their consent. `null` if not yet granted.
          "voided_at": null  // any, required, RFC 3339 datetime string of when consent was voided or no longer required. `null` if not voided.
        }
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
