const gcd = (a, b) => {
  while (b !== 0) [a, b] = [b, a % b];
  return a;
};

for (const form of document.querySelectorAll("form.order-form")) {
  const unitPrice = form.querySelector("[data-unit-price]");
  const { batch_price: batchPrice, batch_size: batchSize, total_item_quantity: quantity } = form.elements;

  const sync = () => {
    const cents = Math.round(Number(unitPrice.value) * 100);
    const size = cents > 0 ? 100 / gcd(cents, 100) : 1;
    batchPrice.value = cents > 0 ? cents / gcd(cents, 100) : "";
    batchSize.value = cents > 0 ? size : "";
    quantity.min = size;
    quantity.step = size;
  };

  unitPrice.addEventListener("input", sync);
  sync();
}
