# FundRecipient

```jsonc
{
  "IBAN": "string",  // string, optional, The IBAN of the bank account where the funds are being transferred to.
  "billingAddress": {
    "city": "string",  // string, required, maxLength: 3000, The name of the city. Maximum length: 3000 characters.
    "country": "string",  // string, required, The two-character ISO-3166-1 alpha-2 country code. For example, **US**. \> If you don't know the country or are not collecting the country from the shopper, provide `country` as `ZZ`.
    "houseNumberOrName": "string",  // string, required, maxLength: 3000, The number or name of the house. Maximum length: 3000 characters.
    "postalCode": "string",  // string, required, A maximum of five digits for an address in the US, or a maximum of ten characters for an address in all other countries.
    "stateOrProvince": "string",  // string, optional, The two-character ISO 3166-2 state or province code. For example, **CA** in the US or **ON** in Canada. \> Required for the US and Canada.
    "street": "string"  // string, required, maxLength: 3000, The name of the street. Maximum length: 3000 characters. \> The house number should not be included in this field; it should be separately provided via `houseNumberOrName`.
  },
  "paymentMethod": {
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
  },
  "shopperEmail": "string",  // string, optional, The email address of the shopper.
  "shopperName": {
    "firstName": "string",  // string, required, maxLength: 80, The first name.
    "lastName": "string"  // string, required, maxLength: 80, The last name.
  },
  "shopperReference": "string",  // string, optional, minLength: 3, maxLength: 256, Required for recurring payments.  Your reference to uniquely identify this shopper, for example user ID or account ID. The value is case-sensitive and must be at least three characters. \> Your reference must not include personally identifiable information (PII) such as name or email address.
  "storedPaymentMethodId": "string",  // string, optional, maxLength: 64, This is the `recurringDetailReference` returned in the response when you created the token.
  "subMerchant": {
    "city": "string",  // string, optional, The city of the sub-merchant's address. \* Format: Alphanumeric \* Maximum length: 13 characters
    "country": "string",  // string, optional, The three-letter country code of the sub-merchant's address. For example, **BRA** for Brazil.  \* Format: [ISO 3166-1 alpha-3](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-3) \* Fixed length: 3 characters
    "mcc": "string",  // string, optional, The sub-merchant's 4-digit Merchant Category Code (MCC).  \* Format: Numeric \* Fixed length: 4 digits
    "name": "string",  // string, optional, The name of the sub-merchant. Based on scheme specifications, this value will overwrite the shopper statement  that will appear in the card statement. \* Format: Alphanumeric \* Maximum length: 22 characters
    "taxId": "string"  // string, optional, The tax ID of the sub-merchant. \* Format: Numeric \* Fixed length: 11 digits for the CPF or 14 digits for the CNPJ
  },
  "telephoneNumber": "string",  // string, optional, The telephone number of the shopper.
  "walletIdentifier": "string",  // string, optional, The unique identifier for the wallet the funds are being transferred to. You can use the shopper reference or any other identifier.
  "walletOwnerTaxId": "string",  // string, optional, The tax identifier of the person receiving the funds.
  "walletPurpose": "identifiedBoleto"  // string, optional, enum: "identifiedBoleto", "transferDifferentWallet", "transferOwnWallet", "transferSameWallet", "unidentifiedBoleto", The purpose of a digital wallet transaction.
}
```
