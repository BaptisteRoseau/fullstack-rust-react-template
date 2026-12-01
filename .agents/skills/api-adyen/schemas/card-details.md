# CardDetails

```jsonc
{
  "billingSequenceNumber": "string",  // string, optional, The sequence number for the debit. For example, send **2** if this is the second debit for the subscription. The sequence number is included in the notification sent to the shopper.
  "brand": "string",  // string, optional, Secondary brand of the card. For example: **plastix**, **hmclub**.
  "checkoutAttemptId": "string",  // string, optional, The checkout attempt identifier.
  "cupsecureplus.smscode": "string",  // string, optional
  "cvc": "string",  // string, optional, The card verification code. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "encryptedCard": "string",  // string, optional, maxLength: 40000, Only include this for JSON Web Encryption (JWE) implementations. The JWE-encrypted card details.
  "encryptedCardNumber": "string",  // string, optional, maxLength: 15000, The encrypted card number.
  "encryptedExpiryMonth": "string",  // string, optional, maxLength: 15000, The encrypted card expiry month.
  "encryptedExpiryYear": "string",  // string, optional, maxLength: 15000, The encrypted card expiry year.
  "encryptedPassword": "string",  // string, optional, maxLength: 15000, This field contains an encrypted, one-time password or an authentication code provided by the cardholder.
  "encryptedSecurityCode": "string",  // string, optional, maxLength: 15000, The encrypted card verification code.
  "expiryMonth": "string",  // string, optional, The card expiry month. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "expiryYear": "string",  // string, optional, The card expiry year. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "fastlaneData": "string",  // string, optional, The encoded fastlane data blob
  "fundingSource": "credit",  // string, optional, enum: "credit", "debit", "prepaid", The funding source that should be used when multiple sources are available. For Brazilian combo cards, by default the funding source is credit. To use debit, set this value to **debit**.
  "holderName": "string",  // string, optional, maxLength: 15000, The name of the card holder.
  "networkPaymentReference": "string",  // string, optional, The transaction identifier from card schemes. This is the [`networkTxReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-additionalData-ResponseAdditionalDataCommon-networkTxReference) from the response to the first payment.
  "number": "string",  // string, optional, The card number. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "recurringDetailReference": "string",  // string, optional, This is the `recurringDetailReference` returned in the response when you created the token.
  "sdkData": "string",  // string, optional, maxLength: 50000, Base64-encoded JSON object containing SDK related parameters required by the SDK
  "shopperNotificationReference": "string",  // string, optional, The `shopperNotificationReference` returned in the response when you requested to notify the shopper. Used only for recurring payments in India.
  "srcCorrelationId": "string",  // string, optional, An identifier used for the Click to Pay transaction.
  "srcDigitalCardId": "string",  // string, optional, The SRC reference for the Click to Pay token.
  "srcScheme": "string",  // string, optional, The scheme that is being used for Click to Pay.
  "srcTokenReference": "string",  // string, optional, The reference for the Click to Pay token.
  "storeClickToPayProfile": false,  // boolean, optional, When enrolling a new user, this field determines whether to store the shopper's card in their Click to Pay profile. When this is set to **True**, the request must include `shopperEmail`, `shopperName`, and `telephoneNumber`.
  "storedPaymentMethodId": "string",  // string, optional, maxLength: 64, This is the `recurringDetailReference` returned in the response when you created the token.
  "threeDS2SdkVersion": "string",  // string, optional, maxLength: 12, Required for mobile integrations. Version of the 3D Secure 2 mobile SDK.
  "type": "bcmc"  // string, optional, enum: "bcmc", "scheme", "networkToken", "giftcard", "card", "clicktopay", Default payment method details. Common for scheme payment methods, and for simple payment method details.
}
```
