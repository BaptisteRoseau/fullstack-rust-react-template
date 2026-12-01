# GET /v2/customers/{customerId}/subscriptions/{subscriptionId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `get` |
| `speakeasy-group` | `subscriptions` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers/{customerId}/subscriptions/{subscriptionId}` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/subscriptions/{subscriptionId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: subscriptions.read); oAuth (scopes: subscriptions.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

The subscription object.

See [subscription-response](../../schemas/subscription-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
