# DELETE /v3/vault/payment-tokens/{id}

| | |
| --- | --- |
| **Method** | `DELETE` |
| **URL** | `/v3/vault/payment-tokens/{id}` |
| **Full URL** | `https://api-m.paypal.com/v3/vault/payment-tokens/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/vault/payment-tokens/readwrite>) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string | Yes | The ID of the subscription. |

## Response 204

The server has successfully executed the method, but there is no entity body to
return.

## Response 400

**Response Content-Type:** `application/json`

Request is not well-formed, syntactically incorrect, or violates schema.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)

## Response 403

**Response Content-Type:** `application/json`

Authorization failed due to insufficient permissions.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)

## Response 500

**Response Content-Type:** `application/json`

An internal server error has occurred.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)
