# payments_payment.seller_protection

The level of protection offered as defined by [PayPal Seller Protection for
Merchants](https://www.paypal.com/us/webapps/mpp/security/seller-protection).

```jsonc
{
  "status": "ELIGIBLE",  // string, optional, enum: "ELIGIBLE", "PARTIALLY_ELIGIBLE", "NOT_ELIGIBLE", Indicates whether the transaction is eligible for seller protection. For information, see [PayPal Seller Protection for Merchants](https://www.paypal.com/us/webapps/mpp/security/seller-protection).
  "dispute_categories": [  // array of string, optional
    "ITEM_NOT_RECEIVED"
  ]
}
```
