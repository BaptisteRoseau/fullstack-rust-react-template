# PaymentRefundResponse

```jsonc
{
  "amount": {
    "currency": "string",  // string, required, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes#currency-codes) of the amount.
    "value": 0  // integer (int64), required, The numeric value of the amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes#minor-units).
  },
  "capturePspReference": "string",  // string, optional, This is only available for PayPal refunds. The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the specific capture to refund.
  "lineItems": [  // array of LineItem, optional
    {
      "amountExcludingTax": 0,  // integer (int64), optional, Item amount excluding the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "amountIncludingTax": 0,  // integer (int64), optional, Item amount including the tax, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "brand": "string",  // string, optional, Brand of the item.
      "color": "string",  // string, optional, Color of the item.
      "description": "string",  // string, optional, maxLength: 10000, Description of the line item.
      "id": "string",  // string, optional, ID of the line item.
      "imageUrl": "string",  // string, optional, Link to the picture of the purchased item.
      "itemCategory": "string",  // string, optional, Item category, used by the payment methods PayPal and Ratepay.
      "manufacturer": "string",  // string, optional, Manufacturer of the item.
      "marketplaceSellerId": "string",  // string, optional, Marketplace seller id.
      "productUrl": "string",  // string, optional, Link to the purchased item.
      "quantity": 0,  // integer (int64), optional, Number of items.
      "receiverEmail": "string",  // string, optional, Email associated with the given product in the basket (usually in electronic gift cards).
      "returnShippingCompany": "string",  // string, optional, Shipping company handling the return of the item.
      "returnTrackingNumber": "string",  // string, optional, Tracking number for the return of the item.
      "returnTrackingUri": "string",  // string, optional, Tracking URI for the return of the item.
      "riskCategory": "string",  // string, optional, An optional, free-text category for the item to be used in the risk evaluation. When provided, Protect uses this value to evaluate custom risk rules.
      "shippingCompany": "string",  // string, optional, Shipping company handling the delivery of the item.
      "shippingMethod": "string",  // string, optional, Shipping method used to deliver the item.
      "size": "string",  // string, optional, Size of the item.
      "sku": "string",  // string, optional, Stock keeping unit.
      "taxAmount": 0,  // integer (int64), optional, Tax amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes/#minor-units).
      "taxPercentage": 0,  // integer (int64), optional, Tax percentage, represented as a [basis point](https://en.wikipedia.org/wiki/Basis_point) integer. For example: \- **530** for 5.3% (five point three percent)  \- **2100** for 21% (twenty-one percent)
      "trackingNumber": "string",  // string, optional, Tracking number for the delivery of the item.
      "trackingUri": "string",  // string, optional, Tracking URI for the delivery of the item.
      "upc": "string"  // string, optional, Universal Product Code.
    }
  ],
  "merchantAccount": "string",  // string, required, The merchant account that is used to process the payment.
  "merchantRefundReason": "FRAUD",  // string, optional, enum: "FRAUD", "CUSTOMER REQUEST", "RETURN", "DUPLICATE", "OTHER", Your reason for the refund request.
  "paymentPspReference": "string",  // string, required, The [`pspReference`](https://docs.adyen.com/api-explorer/Checkout/latest/post/payments#responses-200-pspReference) of the payment to refund.
  "pspReference": "string",  // string, required, Adyen's 16-character reference associated with the refund request.
  "reference": "string",  // string, optional, Your reference for the refund request.
  "splits": [  // array of Split, optional
    {
      "account": "string",  // string, optional, The unique identifier of the account to which the split amount is booked. Required if `type` is **MarketPlace** or **BalanceAccount**.  \* [Classic Platforms integration](https://docs.adyen.com/classic-platforms): The [`accountCode`](https://docs.adyen.com/api-explorer/Account/latest/post/updateAccount#request-accountCode) of the account to which the split amount is booked. \* [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): The [`balanceAccountId`](https://docs.adyen.com/api-explorer/balanceplatform/latest/get/balanceAccounts/_id_#path-id) of the account to which the split amount is booked.
      "amount": {
        "currency": "string",  // string, optional, minLength: 3, maxLength: 3, The three-character [ISO currency code](https://docs.adyen.com/development-resources/currency-codes). By default, this is the original payment currency.
        "value": 0  // integer (int64), required, The value of the split amount, in [minor units](https://docs.adyen.com/development-resources/currency-codes).
      },
      "description": "string",  // string, optional, Your description for the split item.
      "reference": "string",  // string, optional, Your unique reference for the part of the payment booked to the specified `account`.  This is required if `type` is **MarketPlace** ([Classic Platforms integration](https://docs.adyen.com/classic-platforms)) or **BalanceAccount** ([Balance Platform](https://docs.adyen.com/adyen-for-platforms-model)).  For the other types, we also recommend providing a **unique** reference so you can reconcile the split and the associated payment in the transaction overview and in the reports.
      "type": "AcquiringFees"  // string, required, enum: "AcquiringFees", "AdyenCommission", "AdyenFees", "AdyenMarkup", "BalanceAccount", "Commission", "Default", "Interchange", "MarketPlace", "PaymentFee", "Remainder", "SchemeFee", "Surcharge", "Tip", "TopUp", "VAT", The part of the payment you want to book to the specified `account`.  Possible values for the [Balance Platform](https://docs.adyen.com/adyen-for-platforms-model): \* **BalanceAccount**: Books part of the payment (specified in `amount`) to the specified `account`. \* Transaction fees types that you can book to the specified `account`: \* **AcquiringFees**: The aggregated amount of the interchange and scheme fees. \* **PaymentFee**: The aggregated amount of all transaction fees. \* **AdyenFees**: The aggregated amount of Adyen's commission and markup fees. \* **AdyenCommission**: The transaction fees due to Adyen under [blended rates](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **AdyenMarkup**: The transaction fees due to Adyen under [Interchange ++ pricing](https://www.adyen.com/knowledge-hub/interchange-fees-explained). \* **Interchange**: The fees paid to the issuer for each payment made with the card network. \* **SchemeFee**: The fees paid to the card scheme for using their network.  \* **Commission**: Your platform's commission on the payment (specified in `amount`), booked to your liable balance account. \* **Remainder**: The amount left over after a currency conversion, booked to the specified `account`. \* **Surcharge**: The payment acceptance fee imposed by the card scheme or debit network provider, paid by your user's customer. \* **TopUp**: Allows you and your users to top up balance accounts using direct debit, card payments, or other payment methods. \* **VAT**: The value-added tax charged on the payment, booked to your platforms liable balance account. \* **Default**: In very specific use cases, allows you to book the specified `amount` to the specified `account`. For more information, contact Adyen support.  Possible values for the [Classic Platforms integration](https://docs.adyen.com/classic-platforms): **Commission**, **Default**, **MarketPlace**, **PaymentFee**, **VAT**.
    }
  ],
  "status": "received",  // string, required, enum: "received", The status of your request. This will always have the value **received**.
  "store": "string"  // string, optional, The online store or [physical store](https://docs.adyen.com/point-of-sale/design-your-integration/determine-account-structure/#create-stores) that is processing the refund. This must be the same as the store name configured in your Customer Area.  Otherwise, you get an error and the refund fails.
}
```
