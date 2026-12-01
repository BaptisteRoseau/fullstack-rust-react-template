# PATCH /v2/checkout/orders/{id}

| | |
| --- | --- |
| **Method** | `PATCH` |
| **URL** | `/v2/checkout/orders/{id}` |
| **Full URL** | `https://api-m.paypal.com/v2/checkout/orders/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/payments/payment>, <https://uri.paypal.com/services/payments/orders/deprecating-jssdk-migration-for-limited-merchants>) |
| **Request Content-Type** | `application/json` |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string (max_len:36) | Yes | The ID of the order to update. |

### Payload

```jsonc
[
  {
    "op": "add",  // string, required, enum: "add", "remove", "replace", "move", "copy", "test", The operation.
    "path": "string",  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location at which to complete the operation.
    "value": null,  // any, optional, The value to apply. The <code>remove</code>, <code>copy</code>, and <code>move</code> operations do not require a value. Since <a href="https://www.rfc-editor.org/rfc/rfc6902">JSON Patch</a> allows any type for <code>value</code>, the <code>type</code> property is not specified.
    "from": "string"  // string, optional, minLength: 0, maxLength: 2147483647, pattern: "^[\S\s]*$", The <a href="https://tools.ietf.org/html/rfc6901">JSON Pointer</a> to the target document location from which to move the value. Required for the <code>move</code> operation.
  }
]
```

## Response 204

No Content.

## Response 400

**Response Content-Type:** `application/json`

Request is not well-formed, syntactically incorrect, or violates schema.

See [error](../../schemas/error.md)

## Response 401

**Response Content-Type:** `application/json`

Unauthorized.

See [error](../../schemas/error.md)

## Response 403

**Response Content-Type:** `application/json`

Forbidden.

See [error](../../schemas/error.md)

## Response 404

**Response Content-Type:** `application/json`

Not Found.

See [error](../../schemas/error.md)

## Response 422

**Response Content-Type:** `application/json`

The requested action could not be performed, semantically incorrect, or failed
business validation.

See [error](../../schemas/error.md)

## Response 500

**Response Content-Type:** `application/json`

Internal Server Error.

See [error](../../schemas/error.md)

## Response default

**Response Content-Type:** `application/json`

Default response.

See [error](../../schemas/error.md)
