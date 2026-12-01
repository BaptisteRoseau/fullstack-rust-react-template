# GET /customers/{customer_id}/payment-methods

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/customers/{customer_id}/payment-methods` |
| **Full URL** | `https://sandbox-api.paddle.com/customers/{customer_id}/payment-methods` |
| **Full URL** | `https://api.paddle.com/customers/{customer_id}/payment-methods` |
| **Auth** | BearerAuth |
| **Docs** | [List payment methods for a customer](https://developer.paddle.com/api-reference/payment-methods/list-payment-methods) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `customer_id` | string | Yes | Paddle ID of the customer entity to work with. |

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `after` | string | No | Return entities after the specified Paddle ID when working with paginated endpoints. Used in the `meta.pagination.next` URL in responses for list operations. |
| `per_page` | integer (≤200) | No | Set how many entities are returned per page. Paddle returns the maximum number of results if a number greater than the maximum is requested. Check `meta.pagination.per_page` in the response to see how many were returned.  Default: `50`; Maximum: `200`. |
| `address_id` | array | No | Return entities related to the specified address. Use a comma-separated list to specify multiple address IDs. |
| `order_by` | string | No | Order returned entities by the specified field and direction (`[ASC]` or `[DESC]`). For example, `?order_by=id[ASC]`.  Valid fields for ordering: `id`. |
| `supports_checkout` | boolean | No | Return entities that support being presented at checkout (`true`) or not (`false`). |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": [  // array of CustomerPaymentMethod, required
    {
      "id": "string",  // string, required
      "customer_id": "string",  // string, required, Paddle ID of the customer that this payment method is saved for, prefixed with `ctm_`.
      "address_id": "string",  // string, required, Paddle ID of the address for this payment method, prefixed with `add_`.
      "type": "string",  // string, required, Type of payment method saved.
      "card": null,  // any, required, Information about the credit or debit card saved. `null` unless `type` is `card`.
      "paypal": null,  // any, required, Information about the PayPal payment method saved. `null` unless `type` is `paypal`.
      "underlying_details": null,  // any, optional
      "south_korea_local_card": null,  // any, required, Information about the Korean payment method used to pay. `null` unless `type` is `south_korea_local_card`.
      "origin": "string",  // string, required, Describes how this payment method was saved.
      "saved_at": "string",  // string, required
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
