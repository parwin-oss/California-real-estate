(function () {
  async function applyCalculatorConfig() {
    var roots = document.querySelectorAll('.mortgage-calculator');
    if (!roots.length) return;

    try {
      var response = await fetch('/api/v1/calculators/mortgage', { credentials: 'same-origin' });
      if (!response.ok) return;
      var config = await response.json();
      if (!config.enabled) {
        roots.forEach(function (root) { root.hidden = true; });
        return;
      }

      roots.forEach(function (root) {
        var title = root.querySelector('#mortgage-title');
        if (title && config.title) title.textContent = config.title;
        var price = root.querySelector('#mortgage-price');
        var downPercent = root.querySelector('#mortgage-down-percent');
        var rate = root.querySelector('#mortgage-rate');
        var term = root.querySelector('#mortgage-term');
        var tax = root.querySelector('#mortgage-tax');
        var insurance = root.querySelector('#mortgage-insurance');
        var hoa = root.querySelector('#mortgage-hoa');
        if (price && !price.dataset.userEdited) price.value = String(config.default_home_price || 500000);
        if (downPercent && !downPercent.dataset.userEdited) downPercent.value = String(config.default_down_payment_percent || 20);
        if (rate && !rate.dataset.userEdited) rate.value = String(config.default_interest_rate || 6.5);
        if (term && !term.dataset.userEdited) term.value = String(config.default_term_years || 30);
        if (tax && !tax.dataset.userEdited) tax.value = String(config.default_property_tax || 0);
        if (insurance && !insurance.dataset.userEdited) insurance.value = String(config.default_insurance || 0);
        if (hoa && !hoa.dataset.userEdited) hoa.value = String(config.default_hoa || 0);

        root.querySelectorAll('input, select').forEach(function (input) {
          input.addEventListener('input', function () { input.dataset.userEdited = 'true'; }, { once: false });
          input.addEventListener('change', function () { input.dataset.userEdited = 'true'; }, { once: false });
        });
      });

      document.querySelectorAll('.mortgage-calculator').forEach(function (root) {
        root.querySelectorAll('input, select').forEach(function (input) {
          input.dispatchEvent(new Event('input', { bubbles: true }));
        });
      });
    } catch (error) {
      console.warn('Mortgage calculator configuration unavailable.', error);
    }
  }

  window.addEventListener('leptos:hydrated', function () {
    applyCalculatorConfig();
    window.addEventListener('popstate', function () { window.setTimeout(applyCalculatorConfig, 200); });
  }, { once: true });
})();
