# LineItem

```jsonc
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
```
