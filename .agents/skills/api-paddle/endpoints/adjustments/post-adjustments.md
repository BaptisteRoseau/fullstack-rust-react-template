# POST /adjustments

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/adjustments` |
| **Full URL** | `https://sandbox-api.paddle.com/adjustments` |
| **Full URL** | `https://api.paddle.com/adjustments` |
| **Auth** | BearerAuth |
| **Request Content-Type** | `application/json` |
| **Docs** | [Create an adjustment](https://developer.paddle.com/api-reference/adjustments/create-adjustment) |

## Input

### Payload

```jsonc
{
  "action": "credit",  // string, required, enum: "credit", "refund", "chargeback", "chargeback_reverse", "chargeback_warning", "chargeback_warning_reverse", "credit_reverse", How this adjustment impacts the related transaction.
  "type": "partial",  // string, optional
  "tax_mode": "internal",  // string, optional
  "transaction_id": "string",  // string, required, Paddle ID of the transaction that this adjustment is for, prefixed with `txn_`.  Automatically-collected transactions must be `completed`; manually-collected transactions must have a status of `billed` or `past_due`  You can't create an adjustment for a transaction that has a refund that's pending approval.
  "reason": "string",  // string, required, pattern: ".*\S.*", Why this adjustment was created. Appears in the Paddle dashboard. Retained for recordkeeping purposes.
  "items": null  // any, optional, minItems: 1, maxItems: 100, List of transaction items to adjust. Required if `type` is not populated or set to `partial`.
}
```

## Response 201

**Response Content-Type:** `application/json`

The request has succeeded and a new resource has been created as a result.

### Response Headers (201)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": {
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
  },
  "meta": {
    "request_id": "string"  // string, required, Unique ID for the request relating to this response. Provide this when contacting Paddle support about a specific request.
  }
}
```

## Response default

**Response Content-Type:** `application/json`

An unexpected error response.

See [ErrorResponse](../../schemas/error-response.md)
