# PATCH /customers/{customer_id}

| | |
| --- | --- |
| **Method** | `PATCH` |
| **URL** | `/customers/{customer_id}` |
| **Full URL** | `https://sandbox-api.paddle.com/customers/{customer_id}` |
| **Full URL** | `https://api.paddle.com/customers/{customer_id}` |
| **Auth** | BearerAuth |
| **Request Content-Type** | `application/json` |
| **Docs** | [Update a customer](https://developer.paddle.com/api-reference/customers/update-customer) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `customer_id` | string | Yes | Paddle ID of the customer entity to work with. |

### Payload

```jsonc
{
  "name": null,  // any, optional, Full name of this customer. Required when creating transactions where `collection_mode` is `manual` (invoices).
  "email": "string",  // string, optional, Email address for this customer.
  "marketing_consent": false,  // boolean, optional, Whether this customer opted into marketing from you. `false` unless customers check the marketing consent box when using Paddle Checkout. Set automatically by Paddle.
  "status": "active",  // string, optional, enum: "active", "archived", Whether this entity can be used in Paddle.
  "custom_data": null,  // any, optional, Your own structured key-value data.
  "locale": "en",  // string, optional, Valid IETF BCP 47 short form locale tag.
  "import_meta": null  // any, optional, Import information for this entity. `null` if this entity is not imported.
}
```

## Response 200

**Response Content-Type:** `application/json`

The request has succeeded.

### Response Headers (200)

| Header | Type | Description |
| --- | --- | --- |
| `Request-Id` | string | --- |

```jsonc
{
  "data": {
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
  "meta": {
    "request_id": "string"  // string, required, Unique ID for the request relating to this response. Provide this when contacting Paddle support about a specific request.
  }
}
```

## Response default

**Response Content-Type:** `application/json`

An unexpected error response.

See [ErrorResponse](../../schemas/error-response.md)
