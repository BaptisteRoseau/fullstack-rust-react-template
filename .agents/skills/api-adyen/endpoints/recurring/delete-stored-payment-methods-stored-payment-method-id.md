# DELETE /storedPaymentMethods/{storedPaymentMethodId}

## Extensions

| Extension | Value |
| --- | --- |
| `addedInVersion` | `70` |
| `sortIndex` | `4` |
| `methodName` | `deleteTokenForStoredPaymentDetails` |

| | |
| --- | --- |
| **Method** | `DELETE` |
| **URL** | `/storedPaymentMethods/{storedPaymentMethodId}` |
| **Full URL** | `https://checkout-test.adyen.com/v72/storedPaymentMethods/{storedPaymentMethodId}?shopperReference=string&merchantAccount=string` |
| **Auth** | BasicAuth; ApiKeyAuth |

## Input

### Path Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `storedPaymentMethodId` | string | Yes | The unique identifier of the token. |

### Query Parameters

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `shopperReference` | string | Yes | Your reference to uniquely identify this shopper, for example user ID or account ID. Minimum length: 3 characters. \> Your reference must not include personally identifiable information (PII), for example name or email address. |
| `merchantAccount` | string | Yes | Your merchant account. |

## Response 204

No Content - look at the actual response code for the status of the request.
