# payment-details

An object containing payment details collected during the payment process. For
example, details may include the customer's card or bank details and a payment
reference. For the full list of details, please refer to the [method-specific
parameters](extra-payment-parameters) guide.

```jsonc
{
  "consumerName": "John Doe",  // array[string, null], optional, The customer's name, if made available by the payment method. For card payments, refer to `details.cardHolder`.
  "consumerAccount": "NL91ABNA0417164300",  // array[string, null], optional, The customer's account reference.  For banking-based payment methods — such as iDEAL — this is normally either an IBAN or a domestic bank account number.  For PayPal, the account reference is an email address.  For card and Bancontact payments, refer to `details.cardNumber`.
  "consumerBic": "ABNANL2A",  // array[string, null], optional, The BIC of the customer's bank account, if applicable.
  "shippingAddress": null,  // array[object, null], optional, For wallet payment methods — such as Apple Pay and PayPal — the shipping address is often already known by the wallet provider. In these cases the shipping address may be available as a payment detail.
  "cardNumber": "************1234",  // array[string, null], optional, The customer's masked card number.
  "bankName": "Mollie Bank",  // string, optional, The name of the bank that the customer will need to make the bank transfer payment towards.
  "bankAccount": "NL91ABNA0417164300",  // string, optional, The bank account number the customer will need to make the bank transfer payment towards.
  "bankBic": "ABNANL2A",  // string, optional, The BIC of the bank the customer will need to make the bank transfer payment towards.
  "transferReference": "...",  // array[string, null], optional, The Mollie-generated reference the customer needs to use when transfering the amount. Do not apply any formatting here; show it to the customer as-is.
  "bizumReference": "2901tq2ure1d",  // array[string, null], optional, Bizum payment reference of the transaction.
  "cardFingerprint": "...",  // array[string, null], optional, A unique fingerprint for this specific card. Can be used to identify returning customers.
  "cardHolder": "John Doe",  // array[string, null], optional, The customer's name as shown on their card.
  "cardAudience": "consumer",  // array[string, null], optional, enum: "consumer", "business", The card's target audience, if known.
  "cardLabel": "Mastercard",  // array[string, null], optional, enum: "American Express", "Carta Si", "Carte Bleue", "Cartes Bancaires", "Dankort", "Diners Club", "Discover", "JCB", "Laser", "Maestro", "Mastercard", "Unionpay", "Visa", "Vpay", null, The card's label, if known.
  "cardCountryCode": "NL",  // array[string, null], optional, The ISO 3166-1 alpha-2 country code of the country the card was issued in.
  "cardExpiryDate": "12/25",  // array[string, null], optional, The expiry date (`MM/YY`) of the card as displayed on the card.
  "cardFunding": "credit",  // array[string, null], optional, enum: "debit", "credit", "prepaid", "deferred-debit", The card type.
  "cardSecurity": "normal",  // array[string, null], optional, enum: "normal", "3dsecure", The level of security applied during card processing.
  "feeRegion": "maestro",  // array[string, null], optional, enum: "american-express", "amex-intra-eea", "carte-bancaire", "cartes-bancaires-business", "cartes-bancaires-consumer", "domestic", "inter", "intra-eu", "intra-eu-corporate", "intra_eea", "maestro", "mastercard-credit-business-domestic", "mastercard-credit-consumer-domestic", "mastercard-credit-consumer-intra-eea", "mastercard-debit-business-domestic", "mastercard-debit-business-intra-eea", "mastercard-debit-consumer-domestic", "mastercard-debit-consumer-inter", "mastercard-debit-consumer-intra-eea", "other", "visa-credit-business-domestic", "visa-credit-consumer-domestic", "visa-credit-consumer-inter", "visa-credit-consumer-intra-eea", "visa-debit-business-domestic", "visa-debit-business-intra-eea", "visa-debit-consumer-domestic", "visa-debit-consumer-inter", "visa-debit-consumer-intra-eea", The applicable card fee region.
  "cardMaskedNumber": "...",  // array[string, null], optional, The first6 and last4 digits of the card number.
  "card3dsEci": "...",  // array[string, null], optional, The outcome of authentication attempted on transactions enforced by 3DS (ie valid only for `oneoff` and `first`).
  "cardBin": "...",  // array[string, null], optional, The first6 digit of the card bank identification number.
  "cardIssuer": "...",  // array[string, null], optional, The issuer of the Card.
  "failureReason": "card_declined",  // array[string, null], optional, enum: "authentication_abandoned", "authentication_failed", "authentication_required", "authentication_unavailable_acs", "card_declined", "card_expired", "inactive_card", "insufficient_funds", "invalid_cvv", "invalid_card_holder_name", "invalid_card_number", "invalid_card_type", "possible_fraud", "refused_by_issuer", "unknown_reason", A failure code to help understand why the payment failed.
  "failureMessage": "Your card was declined.",  // array[string, null], optional, A human-friendly failure message that can be shown to the customer. The message is translated in accordance with the payment's locale setting.
  "wallet": "applepay",  // array[string, null], optional, enum: "applepay", "googlepay", The wallet used when creating the payment.
  "multibancoReference": 123456789,  // array[string, null], optional, Multibanco payment reference of the transaction.
  "multibancoEntity": 98765,  // array[string, null], optional, Multibanco entity reference of the transaction.
  "paypalReference": "...",  // array[string, null], optional, PayPal's reference for the payment.
  "paypalPayerId": "...",  // array[string, null], optional, ID of the customer's PayPal account.
  "sellerProtection": "ELIGIBLE",  // array[string, null], optional, enum: "ELIGIBLE", "PARTIALLY_ELIGIBLE", "NOT_ELIGIBLE", "Eligible", "Ineligible", "Partially Eligible - INR Only", "Partially Eligible - Unauth Only", "Partially Eligible", "None", "Active", "Fraud Control - Unauth Premium Eligible", Indicates to what extent the payment is eligible for PayPal's Seller Protection. Only available for PayPal payments, and if the information is made available by PayPal.
  "paypalFee": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "customerReference": "...",  // string, optional, The paysafecard customer reference either provided via the API or otherwise auto-generated by Mollie.
  "terminalId": "term_12345",  // string, optional, The ID of the terminal device where the payment took place on.
  "maskedNumber": "...",  // array[string, null], optional, The first 6 digits & last 4 digits of the customer's masked card number.
  "creditorIdentifier": "...",  // array[string, null], optional, The creditor identifier indicates who is authorized to execute the payment. In this case, it is a reference to Mollie.
  "dueDate": "2025-01-01",  // array[string, null], format: date, optional, Estimated date the payment is debited from the customer's bank account, in `YYYY-MM-DD` format.
  "signatureDate": "2024-03-20",  // array[string, null], format: date, optional, Date the payment has been signed by the customer, in `YYYY-MM-DD` format. Only available if the payment has been signed.
  "bankReasonCode": "...",  // array[string, null], optional, The official reason why this payment has failed. A detailed description of each reason is available on the website of the European Payments Council.
  "bankReason": "...",  // array[string, null], optional, A human-friendly description of the failure reason.
  "endToEndIdentifier": "...",  // array[string, null], optional, The end-to-end identifier you provided in the batch file.
  "mandateReference": "...",  // array[string, null], optional, The mandate reference you provided in the batch file.
  "batchReference": "...",  // array[string, null], optional, The batch reference you provided in the batch file.
  "fileReference": "...",  // array[string, null], optional, The file reference you provided in the batch file.
  "qrCode": {
    "height": 300,  // integer, optional, The height of the QR code image in pixels.
    "width": 300,  // integer, optional, The width of the QR code image in pixels.
    "src": "https://www.mollie.com/images/qr-code.png"  // string, optional, The URL to the QR code image.
  },
  "voucherNumber": "...",  // string, optional, For payments with gift cards: the masked gift card number of the first gift card applied to the payment.
  "giftcards": [  // array of object, optional
    null
  ],
  "issuer": "...",  // string, optional, For payments with vouchers: the brand name of the first voucher applied.
  "vouchers": [  // array of object, optional
    null
  ],
  "remainderAmount": {
    "currency": "EUR",  // string, required, A three-character ISO 4217 currency code.
    "value": "10.00"  // string, required, A string containing an exact monetary amount in the given currency.
  },
  "remainderMethod": "creditcard",  // string, optional, The payment method used to pay the remainder amount, after all gift cards or vouchers were applied.
  "remainderDetails": null  // object, optional, \**Optional include.** The full payment method details of the remainder payment.
}
```
