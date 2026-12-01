# PaymentMethodToStore

```jsonc
{
  "brand": "string",  // string, optional, Secondary brand of the card. For example: **plastix**, **hmclub**.
  "cvc": "string",  // string, optional, The card verification code. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "encryptedCard": "string",  // string, optional, maxLength: 40000, The encrypted card.
  "encryptedCardNumber": "string",  // string, optional, maxLength: 15000, The encrypted card number.
  "encryptedExpiryMonth": "string",  // string, optional, maxLength: 15000, The encrypted card expiry month.
  "encryptedExpiryYear": "string",  // string, optional, maxLength: 15000, The encrypted card expiry year.
  "encryptedSecurityCode": "string",  // string, optional, maxLength: 15000, The encrypted card verification code.
  "expiryMonth": "string",  // string, optional, The card expiry month. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "expiryYear": "string",  // string, optional, The card expiry year. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "holderName": "string",  // string, optional, The name of the card holder.
  "number": "string",  // string, optional, The card number. Only collect raw card data if you are [fully PCI compliant](https://docs.adyen.com/development-resources/pci-dss-compliance-guide).
  "type": "string"  // string, optional, Set to **scheme**.
}
```
