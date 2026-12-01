# PriceQuantity

```jsonc
{
  "minimum": 1,  // integer, required, min: 1, max: 999999999, Minimum quantity of the product related to this price that can be bought. Required if `maximum` set.
  "maximum": 100  // integer, required, min: 1, max: 999999999, Maximum quantity of the product related to this price that can be bought. Required if `minimum` set. Must be greater than or equal to the `minimum` value.
}
```
