# Orders

An order represents an intention of a user to buy or sell something. A benefit of having the order data in one place, GNAWEX can automatically match a newly created order with none, one, or more matching orders.

Since SB+ is used as the alternative currency to gold, there's no way to send a fraction of it. So things need to be batched first until we get a whole number for the price.
## Batch Pricing

Say I want to create an order wherein per unit it's priced at 0.25 SB. This means per batch in my order, I need to do increments of 4 to get a whole number. The other thing is we need to reduce the batch price and size to the lowest possible value so we need to get the GCD of the unit price and the quantity so that we can match more orders together.

For example, these two should match

- Order A
	- batch price: 1
	- batch size: 4
- Order B
	- batch price: 2
	- batch price: 8

Because in the end, both can reduce to 1 and 4.

## Auto-match

```mermaid
flowchart TD
    start["Place order"] --> valid{"valid?"}
    valid -- no --> err["422, show error in form"]
    valid -- yes --> find["Find opposite orders<br/>same item, same batch price and size<br/>open, not mine, oldest first<br/>only enough to fill"]
    find --> insert["Insert new order<br/>remaining = total - matched"]
    insert --> more{"matches left?"}
    more -- yes --> trade["Create trade<br/>qty = min(my remaining, their remaining)<br/>total = qty / batch_size × batch_price"]
    trade --> update["Their remaining -= qty<br/>completed if 0"]
    update --> more
    more -- no --> commit["Commit"]
    commit --> page["Order page"]
```
