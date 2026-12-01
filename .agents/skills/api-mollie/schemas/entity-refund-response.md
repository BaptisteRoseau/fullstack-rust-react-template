# entity-refund-response

```jsonc
{
  "resource": "refund",  // string, optional, Indicates the response contains a refund object. Will always contain the string `refund` for this endpoint.
  "id": "string",  // string, optional, The identifier uniquely referring to this refund. Mollie assigns this identifier at refund creation time. Mollie will always refer to the refund by this ID. Example: `re_4qqhO89gsT`.
  "mode": "live",  // string, optional, enum: "live", "test", Whether this entity was created in live mode or in test mode.
  "description": "Refunding a Chess Board",  // array[string, null], optional, maxLength: 255, The description of the refund that may be shown to your customer, depending on the payment method used.
  "amount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "metadata": null,  // any, optional, Provide any data you like, for example a string or a JSON object. We will save the data alongside the entity. Whenever you fetch the entity with our API, we will also include the metadata. You can use up to approximately 1kB.
  "paymentId": "string",  // string, optional, The unique identifier of the payment this refund was created for. The full payment object can be retrieved via the payment URL in the `_links` object.
  "settlementId": "string",  // array[string, null], optional, The identifier referring to the settlement this refund was settled with. This field is omitted if the refund is not settled (yet).
  "status": "string",  // string, optional
  "createdAt": "2024-03-20T09:13:37+00:00",  // string, optional, The entity's date and time of creation, in [ISO 8601](https://en.wikipedia.org/wiki/ISO_8601) format.
  "externalReference": {
    "type": "acquirer-reference",  // string, optional, enum: "acquirer-reference", Specifies the reference type
    "id": 123456789012345  // string, optional, Unique reference from the payment provider
  },
  "reverseRouting": false,  // array[boolean, null], optional, \*This feature is only available to marketplace operators.*  With Mollie Connect you can charge fees on payments that your app is processing on behalf of other Mollie merchants, by providing the `routing` object during [payment creation](create-payment).  When creating refunds for these *routed* payments, by default the full amount is deducted from your balance.  If you want to pull back the funds that were routed to the connected merchant(s), you can set this parameter to `true` when issuing a full refund.  For more fine-grained control and for partial refunds, use the `routingReversals` parameter instead.
  "routingReversals": [  // array of object, optional
    {
      "amount": {
        "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
        "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
      },
      "source": {
        "type": "string",  // string, optional
        "organizationId": "org_1234567"  // string, optional, pattern: "^org_.+$"
      }
    }
  ],
  "testmode": false,  // array[boolean, null], optional, Whether to create the entity in test mode or live mode.  Most API credentials are specifically created for either live mode or test mode, in which case this parameter must not be sent. For organization-level credentials such as OAuth access tokens, you can enable test mode by setting `testmode` to `true`.
  "_links": {
    "self": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "payment": {
      "href": "https://...",  // string, required, The actual URL string.
      "type": "application/hal+json"  // string, required, The content type of the page or endpoint the URL points to.
    },
    "settlement": {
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
