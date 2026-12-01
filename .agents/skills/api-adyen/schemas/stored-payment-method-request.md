# StoredPaymentMethodRequest

```jsonc
{
  "merchantAccount": "string",  // string, required, The merchant account identifier, with which you want to process the transaction.
  "opi": {
    "includeIssuerId": false,  // boolean, optional, When set to true, includes the OPI issuer ID in the response.
    "includeTransToken": false  // boolean, optional, When set to true, includes an OPI transaction token in the response when the payment creates a stored payment method.
  },
  "paymentMethod": {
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
  },
  "recurringProcessingModel": "CardOnFile",  // string, required, enum: "CardOnFile", "Subscription", "UnscheduledCardOnFile", Defines a recurring payment type. Required when creating a token to store payment details. Allowed values: \* `Subscription` – A transaction for a fixed or variable amount, which follows a fixed schedule. \* `CardOnFile` – With a card-on-file (CoF) transaction, card details are stored to enable one-click or omnichannel journeys, or simply to streamline the checkout process. Any subscription not following a fixed schedule is also considered a card-on-file transaction. \* `UnscheduledCardOnFile` – An unscheduled card-on-file (UCoF) transaction is a transaction that occurs on a non-fixed schedule and/or have variable amounts. For example, automatic top-ups when a cardholder's balance drops below a certain amount.
  "shopperEmail": "string",  // string, optional, The shopper's email address. We recommend that you provide this data, as it is used in velocity fraud checks.
  "shopperIP": "string",  // string, optional, The IP address of a shopper.
  "shopperReference": "string"  // string, required, A unique identifier for the shopper (for example, user ID or account ID).
}
```
