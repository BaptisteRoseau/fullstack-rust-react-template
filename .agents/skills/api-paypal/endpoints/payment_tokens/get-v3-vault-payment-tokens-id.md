# GET /v3/vault/payment-tokens/{id}

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v3/vault/payment-tokens/{id}` |
| **Full URL** | `https://api-m.paypal.com/v3/vault/payment-tokens/{id}` |
| **Auth** | Oauth2 (scopes: <https://uri.paypal.com/services/vault/payment-tokens/readwrite>) |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | string | Yes | The ID of the subscription. |

## Response 200

**Response Content-Type:** `application/json`

Successful execution.

See
[vault_payment_tokens.payment_token_response](../../schemas/vault_payment_tokens.payment_token_response.md)

## Response 403

**Response Content-Type:** `application/json`

Authorization failed due to insufficient permissions.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)

## Response 404

**Response Content-Type:** `application/json`

The specified resource does not exist.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)

## Response 422

**Response Content-Type:** `application/json`

The requested action could not be performed, semantically incorrect, or failed
business validation.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)

## Response 500

**Response Content-Type:** `application/json`

An internal server error has occurred.

See [vault_payment_tokens.error](../../schemas/vault_payment_tokens.error.md)
