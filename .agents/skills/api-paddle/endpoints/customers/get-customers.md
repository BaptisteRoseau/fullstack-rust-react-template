# GET /customers

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/customers` |
| **Full URL** | `https://sandbox-api.paddle.com/customers` |
| **Full URL** | `https://api.paddle.com/customers` |
| **Auth** | BearerAuth |
| **Docs** | [List customers](https://developer.paddle.com/api-reference/customers/list-customers) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | array | No | Return only the IDs specified. Use a comma-separated list to get multiple entities. |
| `after` | string | No | Return entities after the specified Paddle ID when working with paginated endpoints. Used in the `meta.pagination.next` URL in responses for list operations. |
| `per_page` | integer (≤200) | No | Set how many entities are returned per page. Paddle returns the maximum number of results if a number greater than the maximum is requested. Check `meta.pagination.per_page` in the response to see how many were returned.  Default: `50`; Maximum: `200`. |
| `email` | array | No | Return entities that exactly match the specified email address. Use a comma-separated list to specify multiple email addresses. Recommended for precise matching of email addresses. |
| `order_by` | string | No | Order returned entities by the specified field and direction (`[ASC]` or `[DESC]`). For example, `?order_by=id[ASC]`.  Valid fields for ordering: `id`. |
| `status` | array | No | Return entities that match the specified status. Use a comma-separated list to specify multiple status values. |
| `search` | string (max_len:100) | No | Return entities that match a search query. Searches `id`, `name`, and `email` fields. Use the `email` query parameter for precise matching of email addresses. |

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": [  // array of Customer, required
    {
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
