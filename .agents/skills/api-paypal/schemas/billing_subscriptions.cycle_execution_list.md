# billing_subscriptions.cycle_execution_list

The trial and regular billing executions.

```jsonc
[
  {
    "tenure_type": "REGULAR",  // string, required, minLength: 1, maxLength: 24, pattern: "^[A-Z_]+$", enum: "REGULAR", "TRIAL", The type of the billing cycle.
    "sequence": 0,  // integer, required, min: 0, max: 99, The order in which to run this cycle among other billing cycles.
    "cycles_completed": 0,  // integer, required, min: 0, max: 9999, The number of billing cycles that have completed.
    "cycles_remaining": 0,  // integer, optional, min: 0, max: 9999, For a finite billing cycle, cycles_remaining is the number of remaining cycles. For an infinite billing cycle, cycles_remaining is set as 0.
    "current_pricing_scheme_version": 0,  // integer, optional, min: 1, max: 99, The active pricing scheme version for the billing cycle.
    "total_cycles": 0  // integer, optional, min: 0, max: 999, The number of times this billing cycle gets executed. Trial billing cycles can only be executed a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>). Regular billing cycles can be executed infinite times (value of <code>0</code> for <code>total_cycles</code>) or a finite number of times (value between <code>1</code> and <code>999</code> for <code>total_cycles</code>).
  }
]
```
