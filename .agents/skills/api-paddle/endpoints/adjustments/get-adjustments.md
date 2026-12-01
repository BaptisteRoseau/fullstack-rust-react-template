# GET /adjustments

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/adjustments` |
| **Full URL** | `https://sandbox-api.paddle.com/adjustments` |
| **Full URL** | `https://api.paddle.com/adjustments` |
| **Auth** | BearerAuth |
| **Docs** | [List adjustments](https://developer.paddle.com/api-reference/adjustments/list-adjustments) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | array | No | Return only the IDs specified. Use a comma-separated list to get multiple entities. |
| `after` | string | No | Return entities after the specified Paddle ID when working with paginated endpoints. Used in the `meta.pagination.next` URL in responses for list operations. |
| `action` | array | No | Return entities for the specified action. Use a comma-separated list to specify multiple action values. |
| `customer_id` | array | No | Return entities related to the specified customer. Use a comma-separated list to specify multiple customer IDs. |
| `order_by` | string | No | Order returned entities by the specified field and direction (`[ASC]` or `[DESC]`). For example, `?order_by=id[ASC]`.  Valid fields for ordering: `id`. |
| `per_page` | integer (≤50) | No | Set how many entities are returned per page. Paddle returns the maximum number of results if a number greater than the maximum is requested. Check `meta.pagination.per_page` in the response to see how many were returned.  Default: `10`; Maximum: `50`. |
| `status` | array | No | Return entities that match the specified status. Use a comma-separated list to specify multiple status values. |
| `subscription_id` | array | No | Return entities related to the specified subscription. Use a comma-separated list to specify multiple subscription IDs. |
| `transaction_id` | array | No | Return entities related to the specified transaction. Use a comma-separated list to specify multiple transaction IDs. |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": [  // array of Adjustment, required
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
