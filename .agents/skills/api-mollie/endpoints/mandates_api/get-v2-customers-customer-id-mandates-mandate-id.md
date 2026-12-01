# GET /v2/customers/{customerId}/mandates/{mandateId}

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `get` |
| `speakeasy-group` | `mandates` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers/{customerId}/mandates/{mandateId}` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/mandates/{mandateId}` |
| **Auth** | apiKey; advancedAccessToken (scopes: mandates.read); oAuth (scopes: mandates.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

The mandate object.

See [mandate-response](../../schemas/mandate-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
