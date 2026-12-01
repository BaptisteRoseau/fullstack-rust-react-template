# GET /v2/customers/{customerId}/mandates

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-name-override` | `list` |
| `speakeasy-group` | `mandates` |

| | |
| --- | --- |
| **Method** | `GET` |
| **URL** | `/v2/customers/{customerId}/mandates` |
| **Full URL** | `https://api.mollie.com/v2/customers/{customerId}/mandates` |
| **Auth** | apiKey; advancedAccessToken (scopes: mandates.read); oAuth (scopes: mandates.read) |

## Input

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `from` | string | No | Provide an ID to start the result set from the item with the given ID and onwards. This allows you to paginate the result set. |
| `limit` | array[integer, null] (1..250) | No | The maximum number of items to return. Defaults to 50 items. |
| `sort` | string (`asc`, `desc`) | No | Used for setting the direction of the result set. Defaults to descending order, meaning the results are ordered from newest to oldest. |
| `scopes` | array | No | Returns only mandates that include the specified scopes. |
| `testmode` | boolean | No | Most API credentials are specifically created for either live mode or test mode. In those cases the `testmode` query parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting the `testmode` query parameter to `true`.  Test entities cannot be retrieved when the endpoint is set to live mode, and vice versa. |

## Response 200

**Response Content-Type:** `application/hal+json`

A list of mandate objects.

```jsonc
{
  "count": 5,  // integer, required, min: 0, max: 250, The number of items in this result set. If more items are available, a `_links.next` URL will be present in the result as well.  The maximum number of items per result set is controlled by the `limit` property provided in the request. The default limit is 50 items.
  "_embedded": {
    "mandates": [  // array of list-mandate-response, required
      {
        "resource": "mandate",  // string, required, Indicates the response contains a mandate object. Will always contain the string `mandate` for this endpoint.
        "id": "string",  // string, required, The identifier uniquely referring to this mandate. Example: `mdt_pWUnw6pkBN`.
        "mode": "live",  // string, required, enum: "live", "test", Whether this entity was created in live mode or in test mode.
        "method": "directdebit",  // string, required, enum: "creditcard", "directdebit", "paypal", Payment method of the mandate.  SEPA Direct Debit and PayPal mandates can be created directly.
        "consumerName": "John Doe",  // string, optional, The customer's name.
        "consumerAccount": "NL55INGB0000000000",  // array[string, null], optional, The customer's IBAN. Required for SEPA Direct Debit mandates.
        "consumerBic": "BANKBIC",  // array[string, null], optional, The BIC of the customer's bank.
        "consumerEmail": "example@email.com",  // array[string, null], optional, The customer's email address. Required for PayPal mandates.
        "details": {
          "consumerName": "John Doe",  // array[string, null], optional, The customer's name. Available for SEPA Direct Debit and PayPal mandates.
          "consumerAccount": "NL55INGB0000000000",  // array[string, null], optional, The customer's IBAN or email address. Available for SEPA Direct Debit and PayPal mandates.
          "consumerBic": "BANKBIC",  // array[string, null], optional, The BIC of the customer's bank. Available for SEPA Direct Debit mandates.
          "cardHolder": "John Doe",  // array[string, null], optional, The card holder's name. Available for card mandates.
          "cardNumber": 3240,  // array[string, null], optional, The last four digits of the card number. Available for card mandates.
          "cardExpiryDate": "2025-01-01",  // array[string, null], optional, The card's expiry date in `YYYY-MM-DD` format. Available for card mandates.
          "cardLabel": "Visa",  // array[string, null], optional, enum: "American Express", "Carta Si", "Carte Bleue", "Cartes Bancaires", "Dankort", "Diners Club", "Discover", "JCB", "Laser", "Maestro", "Mastercard", "Unionpay", "Visa", null, The card's label. Available for card mandates, if the card label could be detected.
          "cardFingerprint": "d3290e932k02f"  // array[string, null], optional, Unique alphanumeric representation of this specific card. Available for card mandates. Can be used to identify returning customers.
        },
        "signatureDate": "2025-01-01",  // array[string, null], required, The date when the mandate was signed in `YYYY-MM-DD` format.
        "mandateReference": "ID-1023892",  // array[string, null], required, A custom mandate reference. For SEPA Direct Debit, it is vital to provide a unique reference. Some banks will decline Direct Debit payments if the mandate reference is not unique.
        "paypalBillingAgreementId": "B-12A34567B8901234CD",  // array[string, null], optional, The billing agreement ID given by PayPal. For example: `B-12A34567B8901234CD`. Required for PayPal mandates. Must provide either this field or `payPalVaultId`, but not both.
        "payPalVaultId": "8kk8451t",  // array[string, null], optional, The Vault ID given by PayPal. For example: `8kk8451t`. Required for PayPal mandates. Must provide either this field or `paypalBillingAgreementId`, but not both.
        "scopes": [  // array of object, optional
          "string"
        ],
        "status": "string",  // string, required
        "customerId": "string",  // string, required, The identifier referring to the [customer](get-customer) this mandate was linked to.
        "createdAt": "2024-03-20T09:13:37+00:00",  // string, required, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
        "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
        "_links": {
          "self": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          },
          "customer": {
            "href": "https://...",  // string, required, The actual URL string.
            "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
          }
        }
      }
    ]
  },
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "previous": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "next": {
      "href": "https://...",  // string, optional, The actual URL string.
      "type": "application/hal+json"  // string, optional, The content type of the page or endpoint the URL points to.
    },
    "documentation": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    }
  }
}
```

## Response 400

**Response Content-Type:** `application/hal+json`

The request contains issues. For example, if the specified `from` value is not a
valid ID.

See [error-response](../../schemas/error-response.md)

## Response 404

**Response Content-Type:** `application/hal+json`

No entity with this ID exists.

See [error-response](../../schemas/error-response.md)

## Response 429

**Response Content-Type:** `application/hal+json`

Rate Limit has been reached.

See [error-response](../../schemas/error-response.md)
