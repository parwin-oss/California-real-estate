(function () {
  var SEL =
    '.section-heading,.category-card,.listing-card,.why-item,.agent-photo,' +
    '.agent-content,.contact-container > *,.listings-empty-state,.results-count';

  var io = new IntersectionObserver(
    function (entries) {
      entries.forEach(function (e) {
        if (!e.isIntersecting) return;
        var el = e.target;
        el.classList.add('in');
        io.unobserve(el);
        setTimeout(function () { el.style.removeProperty('--d'); }, 1600);
      });
    },
    { threshold: 0.12, rootMargin: '0px 0px -6% 0px' }
  );

  function scan() {
    document.querySelectorAll(SEL).forEach(function (el, i) {
      if (el.dataset.rv) return;
      el.dataset.rv = '1';
      el.classList.add('reveal');
      el.style.setProperty('--d', (i % 4) * 0.08 + 's');
      io.observe(el);
    });
  }

  function initializeBrandAssets() {
    document.querySelectorAll('.optional-brand-asset').forEach(function (image) {
      var fallback = image.parentElement.querySelector('.brand-fallback');
      function showFallback() {
        image.hidden = true;
        if (fallback) fallback.hidden = false;
      }
      function showImage() {
        image.hidden = false;
        if (fallback) fallback.hidden = true;
      }
      image.addEventListener('error', showFallback, { once: true });
      image.addEventListener('load', showImage, { once: true });
      if (image.complete) {
        if (image.naturalWidth > 0) showImage();
        else showFallback();
      }
    });
  }

  function copyText(value) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(value).catch(function () {
        return legacyCopy(value);
      });
    }

    return legacyCopy(value);
  }

  function legacyCopy(value) {
    return new Promise(function (resolve, reject) {
      var field = document.createElement('textarea');
      field.value = value;
      field.setAttribute('readonly', '');
      field.style.position = 'fixed';
      field.style.opacity = '0';
      document.body.appendChild(field);
      field.select();
      var copied = document.execCommand('copy');
      field.remove();
      if (copied) resolve();
      else reject(new Error('Clipboard copy was not available.'));
    });
  }

  document.addEventListener('pointermove', function (e) {
    var t = e.target.closest &&
      e.target.closest('.property-search,.category-card-content,.listing-card,.site-header');
    if (!t) return;
    var r = t.getBoundingClientRect();
    t.style.setProperty('--mx', e.clientX - r.left + 'px');
    t.style.setProperty('--my', e.clientY - r.top + 'px');
  });

  document.addEventListener('click', function (e) {
    var button = e.target.closest && e.target.closest('.copy-contact');
    if (!button) return;
    var value = button.getAttribute('data-copy-value');
    var container = button.closest('.copyable-contact');
    var status = container && container.querySelector('.copy-status');
    if (!value || !status) return;
    status.textContent = '';
    copyText(value).then(function () {
      status.textContent = 'Copied';
    }).catch(function () {
      status.textContent = 'Copy unavailable';
    });
  });

  document.addEventListener('DOMContentLoaded', function () {
    initializeBrandAssets();
    var intent = new URLSearchParams(window.location.search).get('intent');
    var intentField = document.getElementById('contact-intent');
    if (intentField && ['buy', 'sell', 'invest', 'other'].indexOf(intent) !== -1) {
      intentField.value = intent;
    }
  });

  var queued = false;
  function schedule() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(function () { queued = false; scan(); });
  }

  document.addEventListener('DOMContentLoaded', function () {
    scan();
    new MutationObserver(schedule).observe(document.body, { childList: true, subtree: true });
  });
})();
