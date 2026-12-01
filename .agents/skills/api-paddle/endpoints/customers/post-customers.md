# POST /customers

| | |
| --- | --- |
| **Method** | `POST` |
| **URL** | `/customers` |
| **Full URL** | `https://sandbox-api.paddle.com/customers` |
| **Full URL** | `https://api.paddle.com/customers` |
| **Auth** | BearerAuth |
| **Request Content-Type** | `application/json` |
| **Docs** | [Create a customer](https://developer.paddle.com/api-reference/customers/create-customer) |

## Input

### Payload

```jsonc
{
  "id": "string",  // string, optional
  "name": null,  // any, optional, Full name of this customer. Required when creating transactions where `collection_mode` is `manual` (invoices).
  "email": "string",  // string, required, Email address for this customer.
  "marketing_consent": false,  // boolean, optional, Whether this customer opted into marketing from you. `false` unless customers check the marketing consent box when using Paddle Checkout. Set automatically by Paddle.
  "custom_data": null,  // any, optional, Your own structured key-value data.
  "locale": "en",  // string, optional, Valid IETF BCP 47 short form locale tag. If omitted, defaults to `en`.
  "import_meta": null  // any, optional, Import information for this entity. `null` if this entity is not imported.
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
