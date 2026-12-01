# payment-line-type-response

The type of product purchased. For example, a physical or a digital product.

The `tip` payment line type is not available when creating a payment.

## Extensions

| Extension | Value |
| --- | --- |
| `speakeasy-unknown-values` | `allow` |

```jsonc
"physical"  // string, enum: "physical", "digital", "shipping_fee", "discount", "store_credit", "gift_card", "surcharge", "tip", The type of product purchased. For example, a physical or a digital product.  The `tip` payment line type is not available when creating a payment.
```
