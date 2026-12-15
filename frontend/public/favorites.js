(function () {
  var storageKey = 'najaf-ahmadi-saved-properties';
  var saved = new Set();
  var count = document.getElementById('favorites-count');

  function readSaved() {
    try {
      var value = JSON.parse(window.localStorage.getItem(storageKey) || '[]');
      if (!Array.isArray(value)) throw new Error('Saved properties data is invalid.');
      saved = new Set(value.map(String).filter(function (id) { return /^[1-9]\d*$/.test(id); }).slice(0, 100));
    } catch (error) {
      console.error('Unable to read saved properties.', error);
      saved = new Set();
    }
  }

  function render() {
    document.querySelectorAll('[data-favorite-id]').forEach(function (button) {
      var isSaved = saved.has(String(button.dataset.favoriteId));
      button.setAttribute('aria-pressed', String(isSaved));
      button.textContent = isSaved ? '♥' : '♡';
      button.setAttribute('aria-label', isSaved ? 'Remove saved property' : 'Save property');
    });
    if (count) count.textContent = String(saved.size);

  }

  function makeSavedCard(property) {
    var article = document.createElement('article');
    article.className = 'listing-card';
    article.dataset.propertyId = String(property.id);

    var photoLink = document.createElement('a');
    photoLink.className = 'listing-card-image';
    photoLink.href = '/listing/' + encodeURIComponent(property.slug || property.id);
    photoLink.setAttribute('aria-label', 'View ' + property.title);
    if (property.cover_image_url) {
      var photo = document.createElement('img');
      photo.src = property.cover_image_url;
      photo.alt = property.title;
      photo.loading = 'lazy';
      photo.decoding = 'async';
      photoLink.appendChild(photo);
    }

    var favorite = document.createElement('button');
    favorite.className = 'favorite-toggle';
    favorite.type = 'button';
    favorite.dataset.favoriteId = String(property.id);

    var content = document.createElement('div');
    content.className = 'listing-card-content';
    var heading = document.createElement('div');
    heading.className = 'listing-card-heading';
    var title = document.createElement('h3');
    var titleLink = document.createElement('a');
    titleLink.href = photoLink.href;
    titleLink.textContent = property.title;
    title.appendChild(titleLink);
    var city = document.createElement('p');
    city.className = 'listing-card-city';
    city.textContent = [property.city, property.state].filter(Boolean).join(', ').toUpperCase();
    heading.append(title, city);

    var price = document.createElement('p');
    price.className = 'listing-card-price';
    price.textContent = Number(property.price) > 0
      ? new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }).format(property.price)
      : 'Contact for price';

    var details = document.createElement('div');
    details.className = 'listing-card-details';
    if (Number(property.bedrooms) > 0) details.appendChild(detail(String(property.bedrooms), ' Beds'));
    if (Number(property.bathrooms) > 0) details.appendChild(detail(String(property.bathrooms), ' Baths'));
    if (Number(property.sqft) > 0) details.appendChild(detail(String(property.sqft), ' Sq Ft'));

    var detailsLink = document.createElement('a');
    detailsLink.className = 'listing-card-link';
    detailsLink.href = photoLink.href;
    detailsLink.textContent = 'View Details →';
    content.append(heading, price, details, detailsLink);
    article.append(photoLink, favorite, content);
    return article;
  }

  function detail(value, label) {
    var span = document.createElement('span');
    var strong = document.createElement('strong');
    strong.textContent = value;
    span.append(strong, document.createTextNode(label));
    return span;
  }

  async function renderSavedPage() {
    if (new URLSearchParams(window.location.search).get('saved') !== '1') return;
    var results = document.getElementById('saved-properties-results');
    if (!results) return;
    results.hidden = false;
    document.querySelectorAll('.listing-grid:not(#saved-properties-results), .results-count, .pagination, .listings-empty-state')
      .forEach(function (element) { element.hidden = true; });
    var empty = document.getElementById('saved-properties-empty');
    if (empty) empty.hidden = true;
    results.replaceChildren();

    if (saved.size === 0) {
      if (empty) {
        empty.textContent = 'You have not saved any properties yet.';
        empty.hidden = false;
      }
      return;
    }

    var requests = Array.from(saved).map(async function (id) {
      try {
        var response = await fetch('/api/v1/listings/' + encodeURIComponent(id));
        if (!response.ok) throw new Error('HTTP ' + response.status);
        return await response.json();
      } catch (error) {
        console.error('Unable to load saved property ' + id + '.', error);
        return null;
      }
    });
    try {
      var properties = (await Promise.all(requests)).filter(Boolean);
      properties.forEach(function (property) { results.appendChild(makeSavedCard(property)); });
      render();
      if (properties.length === 0 && empty) {
        empty.textContent = 'Saved properties are no longer available.';
        empty.hidden = false;
      }
    } catch (error) {
      console.error('Unable to load saved properties.', error);
      if (empty) {
        empty.textContent = 'Saved properties could not be loaded. Please try again.';
        empty.hidden = false;
      }
    }
  }

  function initialize() {
    readSaved();
    render();
    renderSavedPage();
  document.addEventListener('click', function (event) {
    var favorite = event.target.closest('[data-favorite-id]');
    if (favorite) {
      var id = String(favorite.dataset.favoriteId);
      if (saved.has(id)) saved.delete(id);
      else saved.add(id);
      try {
        window.localStorage.setItem(storageKey, JSON.stringify(Array.from(saved)));
      } catch (error) {
        console.error('Unable to save property preferences.', error);
      }
      render();
      renderSavedPage();
      return;
    }

    var share = event.target.closest('[data-share-property]');
    if (share) {
      var original = share.textContent;
      if (!navigator.clipboard || !navigator.clipboard.writeText) {
        share.textContent = 'Copy unavailable';
        window.setTimeout(function () { share.textContent = original; }, 1800);
        return;
      }
      navigator.clipboard.writeText(window.location.href).then(function () {
        share.textContent = 'Link Copied!';
        window.setTimeout(function () { share.textContent = original; }, 1800);
      }).catch(function (error) {
        console.error('Unable to copy the property link.', error);
        share.textContent = 'Copy unavailable';
        window.setTimeout(function () { share.textContent = original; }, 1800);
      });
    }
  });
  document.addEventListener('keydown', function (event) {
    if (!document.querySelector('.property-lightbox')) return;
    if (event.key === 'Escape') {
      document.querySelector('.lightbox-close').click();
    } else if (event.key === 'ArrowLeft') {
      var previous = document.querySelector('[data-lightbox-previous]');
      if (previous) previous.click();
    } else if (event.key === 'ArrowRight') {
      var next = document.querySelector('[data-lightbox-next]');
      if (next) next.click();
    }
  });
  window.addEventListener('storage', function (event) {
    if (event.key === storageKey) {
      readSaved();
      render();
      renderSavedPage();
    }
  });
  }

  window.addEventListener('leptos:hydrated', initialize, { once: true });
})();
