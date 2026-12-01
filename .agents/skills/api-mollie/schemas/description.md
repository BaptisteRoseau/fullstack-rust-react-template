# description

The description of the payment will be shown to your customer on their card or
bank statement when possible. We truncate the description automatically
according to the limits of the used payment method. The description is also
visible in any exports you generate.

We recommend you use a unique identifier so that you can always link the payment
to the order in your back office. This is particularly useful for bookkeeping.

The maximum length of the description field differs per payment method, with the
absolute maximum being 255 characters. The API will not reject strings longer
than the maximum length but it will truncate them to fit.

```jsonc
"Chess Board"  // string, maxLength: 255, The description of the payment will be shown to your customer on their card or bank statement when possible. We truncate the description automatically according to the limits of the used payment method. The description is also visible in any exports you generate.  We recommend you use a unique identifier so that you can always link the payment to the order in your back office. This is particularly useful for bookkeeping.  The maximum length of the description field differs per payment method, with the absolute maximum being 255 characters. The API will not reject strings longer than the maximum length but it will truncate them to fit.
```
