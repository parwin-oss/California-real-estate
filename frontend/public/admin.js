(function () {
  function start() {
    var root = document.getElementById('admin-shell');
    if (!root) return;

    var loginPanel = document.getElementById('admin-login-panel');
    var dashboard = document.getElementById('admin-dashboard');
    var notice = document.getElementById('admin-notice');
    var listingsBody = document.getElementById('admin-listings');
    var leadsBody = document.getElementById('admin-leads');
    var testimonialsBody = document.getElementById('admin-testimonials');
    var listingForm = document.getElementById('admin-listing-form');
    var testimonialForm = document.getElementById('admin-testimonial-form');
    var loginForm = document.getElementById('admin-login-form');
    var emailForm = document.getElementById('admin-email-form');
    var passwordForm = document.getElementById('admin-password-form');
    var calculatorForm = document.getElementById('admin-calculator-form');
    var formTitle = document.getElementById('admin-form-title');
    var cancelEdit = document.getElementById('admin-cancel-edit');
    var testimonialFormTitle = document.getElementById('admin-testimonial-form-title');
    var cancelTestimonialEdit = document.getElementById('admin-testimonial-cancel-edit');
    var photoManager = document.getElementById('admin-photo-manager');
    var photoInput = document.getElementById('admin-photo-upload');
    var videoInput = document.getElementById('admin-video-upload');
    var videoSelection = document.getElementById('admin-video-upload-selection');
    var photoUrlEntry = document.getElementById('admin-photo-url-entry');
    var photoUrlPreviews = document.getElementById('admin-photo-url-previews');
    var videoUrlEntry = document.getElementById('admin-video-url-entry');
    var videoUrlPreviews = document.getElementById('admin-video-url-previews');
    var photoDropzone = document.getElementById('admin-upload-dropzone');
    var photoSelection = document.getElementById('admin-upload-selection');
    var photoList = document.getElementById('admin-photo-list');
    var photoProgress = document.getElementById('admin-photo-progress');
    var photoRetry = document.getElementById('admin-photo-retry');
    var listingPagination = document.getElementById('admin-listings-pagination');
    var listingPageLabel = document.getElementById('admin-listings-page');
    var listingPage = 1;
    var listingPageCount = 1;
    var listingItems = [];
    var leadItems = [];
    var leadFilter = 'all';
    var photoItems = [];
    var persistedUploadedVideoUrls = [];
    var pendingPhotoFiles = [];
    var pendingPhotoIndex = 0;
    var pendingVideoFiles = [];
    var photoUrls = [];
    var videoUrls = [];
    var primaryPhotoUrl = '';
    var pendingVideoPreviewUrls = [];

    var adminPanels = {
      overview: ['#admin-overview'],
      properties: ['#admin-properties', '#admin-properties + .admin-inline-actions', '#admin-portfolio-filters', '#admin-listing-form', '#admin-listings-wrap', '#admin-listings-pagination'],
      inquiries: ['#admin-inquiries', '#admin-crm-filters', '#admin-inquiries-wrap'],
      calculators: ['#admin-calculators'],
      content: ['#admin-content'],
      testimonials: ['#admin-testimonials'],
      media: ['#admin-media'],
      account: ['#admin-account'],
      help: ['#admin-help']
    };

    function showAdminPanel(name) {
      Object.keys(adminPanels).forEach(function (panelName) {
        adminPanels[panelName].forEach(function (selector) {
          document.querySelectorAll(selector).forEach(function (element) {
            element.hidden = panelName !== name;
          });
        });
      });
      document.querySelectorAll('[data-admin-target]').forEach(function (link) {
        link.classList.toggle('is-active', link.dataset.adminTarget === name);
      });
    }

    document.querySelectorAll('[data-admin-target]').forEach(function (link) {
      link.addEventListener('click', function (event) {
        event.preventDefault();
        showAdminPanel(link.dataset.adminTarget);
        var target = document.querySelector(link.getAttribute('href'));
        if (target) target.scrollIntoView({ behavior: 'smooth', block: 'start' });
        history.replaceState(null, '', link.getAttribute('href'));
      });
    });

    document.querySelectorAll('[data-admin-target-button]').forEach(function (button) {
      button.addEventListener('click', function () { showAdminPanel(button.dataset.adminTargetButton); });
    });

    showAdminPanel('overview');
    var initialHash = window.location.hash.replace('#', '');
    if (adminPanels[initialHash]) showAdminPanel(initialHash);

    var summaryFields = {
      active_listings: 'admin-active-listings',
      pending_sold_listings: 'admin-pending-sold',
      featured_listings: 'admin-featured-listings',
      new_inquiries: 'admin-new-inquiries'
    };

    function showNotice(message, isError) {
      notice.textContent = message || '';
      notice.className = isError ? 'admin-notice is-error' : 'admin-notice';
    }

    document.querySelectorAll('[data-password-toggle]').forEach(function (toggle) {
      toggle.addEventListener('click', function () {
        var input = toggle.parentElement.querySelector('input');
        var show = input.type === 'password';
        input.type = show ? 'text' : 'password';
        toggle.textContent = show ? 'Hide' : 'Show';
        toggle.setAttribute('aria-label', show ? 'Hide password' : 'Show password');
      });
    });

    async function loadAccount() {
      var account = await request('/api/v1/admin/account', { method: 'GET' });
      var emailInput = document.getElementById('admin-account-email');
      if (emailInput) emailInput.value = account.email || '';
    }

    async function loadCalculatorSettings() {
      if (!calculatorForm) return;
      var config = await request('/api/v1/admin/calculators/mortgage', { method: 'GET' });
      Object.keys(config).forEach(function (key) {
        var input = calculatorForm.elements.namedItem(key);
        if (!input) return;
        if (input.type === 'checkbox') input.checked = Boolean(config[key]);
        else input.value = config[key] == null ? '' : String(config[key]);
      });
    }

    function renderTestimonials(items) {
      testimonialsBody.replaceChildren();
      items.forEach(function (item) {
        var row = document.createElement('tr');
        cell(row, item.city ? item.name + ', ' + item.city : item.name);
        cell(row, item.text);
        cell(row, item.consent_given ? 'Received' : 'Not received');
        cell(row, item.approved ? 'Yes' : 'No');
        var actions = document.createElement('td');
        var edit = document.createElement('button');
        edit.type = 'button';
        edit.className = 'admin-secondary';
        edit.textContent = 'Edit';
        edit.addEventListener('click', function () { editTestimonial(item); });
        var remove = document.createElement('button');
        remove.type = 'button';
        remove.className = 'admin-danger';
        remove.textContent = 'Delete';
        remove.addEventListener('click', function () { deleteTestimonial(item.id); });
        actions.append(edit, remove);
        row.appendChild(actions);
        testimonialsBody.appendChild(row);
      });
    }

    async function loadTestimonials() {
      var items = await request('/api/v1/admin/testimonials', { method: 'GET' });
      renderTestimonials(items || []);
    }

    async function loadSummary() {
      var summary = await request('/api/v1/admin/dashboard', { method: 'GET' });
      var volume = document.getElementById('admin-portfolio-volume');
      if (volume) volume.textContent = '$' + Number(summary.total_portfolio_volume || 0).toLocaleString('en-US', { maximumFractionDigits: 0 });
      Object.keys(summaryFields).forEach(function (key) {
        var target = document.getElementById(summaryFields[key]);
        if (target) target.textContent = Number(summary[key] || 0).toLocaleString('en-US');
      });
    }

    function editTestimonial(item) {
      Object.keys(item).forEach(function (key) {
        var input = testimonialForm.elements.namedItem(key);
        if (!input) return;
        if (input.type === 'checkbox') input.checked = Boolean(item[key]);
        else input.value = item[key] == null ? '' : String(item[key]);
      });
      testimonialForm.elements.namedItem('id').value = String(item.id);
      testimonialFormTitle.textContent = 'Edit testimonial';
      cancelTestimonialEdit.hidden = false;
      testimonialForm.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }

    function resetTestimonialForm() {
      testimonialForm.reset();
      testimonialForm.elements.namedItem('id').value = '';
      testimonialFormTitle.textContent = 'Add a testimonial';
      cancelTestimonialEdit.hidden = true;
    }

    async function deleteTestimonial(id) {
      if (!window.confirm('Delete this testimonial? This cannot be undone.')) return;
      try {
        await request('/api/v1/admin/testimonials/' + encodeURIComponent(id), { method: 'DELETE' });
        showNotice('Testimonial deleted.', false);
        await loadTestimonials();
      } catch (error) {
        showNotice(error.message, true);
      }
    }

    async function request(url, options) {
      var response = await fetch(url, Object.assign({
        credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json' }
      }, options || {}));
      var body = response.status === 204 ? null : await response.json().catch(function () { return null; });
      if (!response.ok) {
        var message = body && body.error && body.error.message;
        var error = new Error(message || 'The request could not be completed.');
        error.status = response.status;
        throw error;
      }
      return body;
    }

    function setAuthenticated(authenticated) {
      loginPanel.hidden = authenticated;
      dashboard.hidden = !authenticated;
    }

    function cell(row, text, label) {
      var item = document.createElement('td');
      item.textContent = text == null ? '' : String(text);
      if (label) item.dataset.label = label;
      row.appendChild(item);
      return item;
    }

    function listingPayload(item, overrides) {
      return Object.assign({
        mls_number: item.mls_number || null,
        slug: item.slug || '',
        title: item.title || '',
        description: item.description || '',
        address: item.address || '',
        city: item.city || '',
        state: item.state || 'CA',
        postal_code: item.postal_code || '',
        category: item.category || 'single-family',
        price: Number(item.price || 0),
        bedrooms: Number(item.bedrooms || 0),
        bathrooms: Number(item.bathrooms || 0),
        sqft: Number(item.sqft || 0),
        lot_size_sqft: item.lot_size_sqft == null ? null : Number(item.lot_size_sqft),
        year_built: item.year_built == null ? null : Number(item.year_built),
        features: item.features || '',
        status: item.status || 'draft',
        cover_image_url: item.cover_image_url || null,
        is_featured: Boolean(item.is_featured)
      }, overrides || {});
    }

    function renderListings(items) {
      listingsBody.replaceChildren();
      items.forEach(function (item) {
        var row = document.createElement('tr');
        row.dataset.listingId = String(item.id);
        var photoCell = document.createElement('td');
        if (item.cover_image_url) {
          var photo = document.createElement('img');
          photo.src = item.cover_image_url;
          photo.alt = '';
          photo.loading = 'lazy';
          photo.className = 'admin-listing-thumb';
          photo.addEventListener('error', function () { photo.remove(); });
          photoCell.appendChild(photo);
        } else {
          photoCell.textContent = '—';
        }
        photoCell.dataset.label = 'Photo';
        row.appendChild(photoCell);
        cell(row, item.title, 'Property');
        cell(row, [item.address, item.city, item.state, item.postal_code].filter(Boolean).join(', '), 'Address');
        cell(row, '$' + Number(item.price).toLocaleString('en-US'), 'Price');
        var category = String(item.category || '').replaceAll('-', ' ');
        cell(row, ['house', 'houses', 'single-family', 'single family'].includes(category.toLowerCase()) ? 'Single Family' : category, 'Type');
        var statusCell = document.createElement('td');
        statusCell.dataset.label = 'Status';
        var badge = document.createElement('span');
        badge.className = 'admin-status-badge status-' + String(item.status || '').toLowerCase();
        badge.textContent = item.status || 'Draft';
        statusCell.appendChild(badge);
        if (!item.is_demo) {
          var quickStatus = document.createElement('select');
          quickStatus.className = 'admin-quick-status';
          quickStatus.setAttribute('aria-label', 'Change listing status');
          [['active', 'Active'], ['sold', 'Sold'], ['pending', 'Pending'], ['hidden', 'Hidden']].forEach(function (entry) {
            var option = document.createElement('option');
            option.value = entry[0];
            option.textContent = entry[1];
            option.selected = item.status === entry[0];
            quickStatus.appendChild(option);
          });
          quickStatus.addEventListener('change', async function () {
            quickStatus.disabled = true;
            try {
              await request('/api/v1/admin/listings/' + encodeURIComponent(item.id), {
                method: 'PUT',
                body: JSON.stringify(listingPayload(item, { status: quickStatus.value }))
              });
              await Promise.all([loadListings(), loadSummary()]);
              showNotice('Property status updated.', false);
            } catch (error) {
              quickStatus.value = item.status;
              showNotice(error.message, true);
            } finally {
              quickStatus.disabled = false;
            }
          });
          statusCell.appendChild(quickStatus);
        }
        row.appendChild(statusCell);

        var featuredCell = document.createElement('td');
        featuredCell.dataset.label = 'Featured';
        var featured = document.createElement('button');
        featured.type = 'button';
        featured.className = 'admin-featured-toggle';
        featured.textContent = item.is_featured ? '★' : '☆';
        featured.setAttribute('aria-pressed', String(Boolean(item.is_featured)));
        featured.setAttribute('aria-label', item.is_featured ? 'Remove featured status' : 'Feature this property');
        featured.disabled = Boolean(item.is_demo);
        featured.addEventListener('click', async function () {
          featured.disabled = true;
          try {
            await request('/api/v1/admin/listings/' + encodeURIComponent(item.id), {
              method: 'PUT',
              body: JSON.stringify(listingPayload(item, { is_featured: !item.is_featured }))
            });
            await Promise.all([loadListings(), loadSummary()]);
            showNotice(item.is_featured ? 'Property removed from featured estates.' : 'Property featured.', false);
          } catch (error) {
            showNotice(error.message, true);
          } finally {
            featured.disabled = false;
          }
        });
        featuredCell.appendChild(featured);
        row.appendChild(featuredCell);

        var actions = document.createElement('td');
        actions.dataset.label = 'Actions';
        actions.className = 'admin-listing-actions';
        if (!item.is_demo) {
          var edit = document.createElement('button');
          edit.type = 'button';
          edit.className = 'admin-secondary';
          edit.textContent = 'Edit';
          edit.addEventListener('click', function () { editListing(item); });
          actions.appendChild(edit);

          var photos = document.createElement('button');
          photos.type = 'button';
          photos.className = 'admin-secondary';
          photos.textContent = 'Photos';
          photos.addEventListener('click', function () { editListing(item, true); });
          actions.appendChild(photos);

          var remove = document.createElement('button');
          remove.type = 'button';
          remove.className = 'admin-danger';
          remove.textContent = 'Delete';
          remove.setAttribute('aria-label', 'Delete ' + (item.title || 'property'));
          remove.addEventListener('click', function () { showDeleteConfirmation(item, actions); });
          actions.appendChild(remove);
        } else {
          actions.textContent = 'Demo record (read only)';
        }
        row.appendChild(actions);
        listingsBody.appendChild(row);
      });
    }

    function filterListings() {
      var query = (document.getElementById('admin-property-search')?.value || '').trim().toLowerCase();
      var status = document.getElementById('admin-property-status')?.value || 'all';
      var filtered = listingItems.filter(function (item) {
        var searchable = [item.title, item.city, item.address, item.postal_code, item.mls_number]
          .filter(Boolean).join(' ').toLowerCase();
        return (!query || searchable.includes(query)) && (status === 'all' || item.status === status);
      });
      renderListings(filtered);
    }

    async function loadListings() {
      var response = await request('/api/v1/admin/listings?page=' + listingPage + '&per_page=100', { method: 'GET' });
      listingPageCount = Math.ceil(Number(response.total || 0) / Math.max(1, Number(response.per_page) || 100));
      if (listingPageCount > 0 && listingPage > listingPageCount) {
        listingPage = listingPageCount;
        return loadListings();
      }
      listingPageCount = Math.max(1, listingPageCount);
      listingPageLabel.textContent = 'Page ' + listingPage + ' of ' + listingPageCount;
      listingPagination.hidden = listingPageCount <= 1;
      document.getElementById('admin-listings-previous').disabled = listingPage <= 1;
      document.getElementById('admin-listings-next').disabled = listingPage >= listingPageCount;
      listingItems = response.items || [];
      filterListings();
    }

    function renderPhotos() {
      photoList.replaceChildren();
      photoItems.forEach(function (item, index) {
        var card = document.createElement('article');
        card.className = 'admin-photo-card';
        var image = document.createElement('img');
        image.src = item.thumbnail_path;
        image.alt = item.caption || item.original_name || 'Property photo';
        image.loading = 'lazy';
        image.addEventListener('error', function () { image.alt = 'Photo unavailable'; });
        card.appendChild(image);

        var roomLabel = document.createElement('label');
        roomLabel.textContent = 'Room';
        var room = document.createElement('select');
        room.setAttribute('aria-label', 'Photo room');
        [
          ['exterior', 'Exterior'], ['living_room', 'Living room'], ['kitchen', 'Kitchen'],
          ['dining', 'Dining'], ['bedroom', 'Bedroom'], ['bathroom', 'Bathroom'],
          ['backyard', 'Backyard'], ['pool', 'Pool'], ['garage', 'Garage'],
          ['view', 'View'], ['floor_plan', 'Floor plan'], ['other', 'Other']
        ].forEach(function (entry) {
          var option = document.createElement('option');
          option.value = entry[0];
          option.textContent = entry[1];
          option.selected = item.room === entry[0];
          room.appendChild(option);
        });
        roomLabel.appendChild(room);
        card.appendChild(roomLabel);

        var captionLabel = document.createElement('label');
        captionLabel.textContent = 'Caption';
        var caption = document.createElement('input');
        caption.type = 'text';
        caption.maxLength = 500;
        caption.value = item.caption || '';
        caption.setAttribute('aria-label', 'Photo caption');
        captionLabel.appendChild(caption);
        card.appendChild(captionLabel);

        var actions = document.createElement('div');
        actions.className = 'admin-photo-actions';
        var cover = document.createElement('button');
        cover.type = 'button';
        cover.className = 'admin-secondary';
        cover.textContent = item.is_cover ? 'Cover photo' : 'Set as cover';
        cover.disabled = Boolean(item.is_cover);
        cover.addEventListener('click', async function () {
          await photoAction(item, function () {
            return request('/api/v1/admin/listings/' + item.listing_id + '/images/' + item.id + '/cover', {
              method: 'PUT', body: '{}'
            });
          }, 'Cover photo updated.');
        });
        actions.appendChild(cover);

        var replace = document.createElement('button');
        replace.type = 'button';
        replace.className = 'admin-secondary';
        replace.textContent = 'Replace photo';
        var replacementInput = document.createElement('input');
        replacementInput.type = 'file';
        replacementInput.accept = 'image/*';
        replacementInput.hidden = true;
        replacementInput.addEventListener('change', async function () {
          var file = replacementInput.files && replacementInput.files[0];
          if (!file) return;
          try {
            var replacement = await uploadPhoto(item.listing_id, file, 0);
            if (item.is_cover) {
              await request('/api/v1/admin/listings/' + item.listing_id + '/images/' + replacement.id + '/cover', {
                method: 'PUT', body: '{}'
              });
            }
            await request('/api/v1/admin/listings/' + item.listing_id + '/images/' + item.id, {
              method: 'DELETE'
            });
            await loadPhotos(item.listing_id, true);
            await loadListings();
            showNotice('Photo replaced.', false);
          } catch (error) {
            showNotice(error.message, true);
          } finally {
            replacementInput.value = '';
          }
        });
        replace.addEventListener('click', function () { replacementInput.click(); });
        actions.append(replace, replacementInput);

        [[-1, 'Move earlier'], [1, 'Move later']].forEach(function (move) {
          var button = document.createElement('button');
          button.type = 'button';
          button.className = 'admin-secondary';
          button.textContent = move[0] < 0 ? '↑' : '↓';
          button.setAttribute('aria-label', move[1]);
          button.disabled = move[0] < 0 ? index === 0 : index === photoItems.length - 1;
          button.addEventListener('click', async function () {
            var reordered = photoItems.slice();
            var other = index + move[0];
            var current = reordered[index];
            reordered[index] = reordered[other];
            reordered[other] = current;
            try {
              await request('/api/v1/admin/listings/' + item.listing_id + '/images/reorder', {
                method: 'PUT',
                body: JSON.stringify({ image_ids: reordered.map(function (photo) { return photo.id; }) })
              });
              await loadPhotos(item.listing_id);
            } catch (error) {
              showNotice(error.message, true);
            }
          });
          actions.appendChild(button);
        });

        var save = document.createElement('button');
        save.type = 'button';
        save.className = 'admin-secondary';
        save.textContent = 'Save details';
        save.addEventListener('click', async function () {
          await photoAction(item, function () {
            return request('/api/v1/admin/listings/' + item.listing_id + '/images/' + item.id, {
              method: 'PUT',
              body: JSON.stringify({ room: room.value, caption: caption.value })
            });
          }, 'Photo details saved.');
        });
        actions.appendChild(save);

        var remove = document.createElement('button');
        remove.type = 'button';
        remove.className = 'admin-danger';
        remove.textContent = 'Remove';
        remove.addEventListener('click', async function () {
          if (!window.confirm('Remove this property photo?')) return;
          await photoAction(item, function () {
            return request('/api/v1/admin/listings/' + item.listing_id + '/images/' + item.id, {
              method: 'DELETE'
            });
          }, 'Photo removed.', true);
        });
        actions.appendChild(remove);
        card.appendChild(actions);
        photoList.appendChild(card);
      });
    }

    async function photoAction(item, action, successMessage, clearCoverWhenEmpty) {
      try {
        await action();
        showNotice(successMessage, false);
        await loadPhotos(item.listing_id, clearCoverWhenEmpty);
        await loadListings();
      } catch (error) {
        showNotice(error.message, true);
      }
    }

    async function loadPhotos(listingId, clearCoverWhenEmpty) {
      photoItems = await request('/api/v1/admin/listings/' + encodeURIComponent(listingId) + '/images', { method: 'GET' });
      var selectedCover = photoItems.find(function (photo) { return photo.is_cover; });
      if (selectedCover) {
        listingForm.dataset.coverImageUrl = selectedCover.path;
      } else if (clearCoverWhenEmpty) {
        listingForm.dataset.coverImageUrl = '';
      }
      renderPhotos();
    }

    function uploadPhoto(listingId, file, attempt) {
      return new Promise(function (resolve, reject) {
        var form = new FormData();
        form.append('listing_id', String(listingId));
        form.append('file', file, file.name);
        var xhr = new XMLHttpRequest();
        xhr.open('POST', '/api/admin/upload');
        xhr.withCredentials = true;
        xhr.upload.onprogress = function (event) {
          if (event.lengthComputable) {
            photoProgress.hidden = false;
            photoProgress.value = Math.round((event.loaded / event.total) * 100);
          }
        };
        xhr.onload = function () {
          if (xhr.status >= 200 && xhr.status < 300) {
            try {
              resolve(JSON.parse(xhr.responseText));
            } catch (_) {
              reject(new Error('The server returned an invalid photo response.'));
            }
            return;
          }
          var body = null;
          try { body = JSON.parse(xhr.responseText); } catch (_) {}
          var error = new Error(body && body.error && body.error.message || 'Photo upload failed.');
          if (attempt < 1 && xhr.status >= 500) {
            window.setTimeout(function () {
              uploadPhoto(listingId, file, attempt + 1).then(resolve, reject);
            }, 500);
          } else {
            reject(error);
          }
        };
        xhr.onerror = function () {
          if (attempt < 1) {
            window.setTimeout(function () {
              uploadPhoto(listingId, file, attempt + 1).then(resolve, reject);
            }, 500);
          } else {
            reject(new Error('Network error while uploading photo.'));
          }
        };
        xhr.send(form);
      });
    }

    async function uploadSelectedPhotos(listingId) {
      if (!pendingPhotoFiles.length) {
        pendingPhotoFiles = Array.from(photoInput.files || []);
        pendingPhotoIndex = 0;
      }
      if (!pendingPhotoFiles.length) return;
      photoProgress.hidden = false;
      while (pendingPhotoIndex < pendingPhotoFiles.length) {
        showNotice('Uploading photo ' + (pendingPhotoIndex + 1) + ' of ' + pendingPhotoFiles.length + '…', false);
        await uploadPhoto(listingId, pendingPhotoFiles[pendingPhotoIndex], 0);
        pendingPhotoIndex += 1;
      }
      pendingPhotoFiles = [];
      pendingPhotoIndex = 0;
      photoInput.value = '';
      photoSelection.textContent = '';
      photoProgress.hidden = true;
      photoProgress.value = 0;
      photoRetry.hidden = true;
      await loadPhotos(listingId);
      await loadListings();
      showNotice('Photos uploaded.', false);
    }

    function renderLeads(items) {
      leadsBody.replaceChildren();
      var filteredItems = items.filter(function (item) {
        return leadFilter === 'all' || item.status === leadFilter;
      });
      var leadCount = document.getElementById('admin-lead-count');
      if (leadCount) leadCount.textContent = filteredItems.length + (filteredItems.length === 1 ? ' inquiry' : ' inquiries');
      filteredItems.forEach(function (item) {
        var row = document.createElement('tr');
        cell(row, new Date(item.created_at).toLocaleString());
        var contact = document.createElement('td');
        var identity = document.createElement('strong');
        identity.textContent = item.name;
        var email = document.createElement('a');
        email.href = 'mailto:' + item.email;
        email.textContent = item.email;
        contact.append(identity, document.createElement('br'), email);
        if (item.phone) {
          var phone = document.createElement('a');
          phone.href = 'tel:' + item.phone;
          phone.textContent = item.phone;
          contact.append(document.createElement('br'), phone);
        }
        row.appendChild(contact);
        cell(row, item.message);
        cell(row, [item.intent ? item.intent.charAt(0).toUpperCase() + item.intent.slice(1) : '', item.listing || 'General inquiry'].filter(Boolean).join(' · '));
        var statusCell = cell(row, '');
        var statusBadge = document.createElement('span');
        statusBadge.className = 'admin-status-badge status-' + item.status;
        statusBadge.textContent = item.status === 'in_progress'
          ? 'Tour Scheduled'
          : item.status.charAt(0).toUpperCase() + item.status.slice(1);
        statusCell.appendChild(statusBadge);
        var action = document.createElement('td');
        var status = document.createElement('select');
        status.setAttribute('aria-label', 'Inquiry status');
        [['new', 'New'], ['contacted', 'Contacted'], ['in_progress', 'Tour Scheduled'], ['closed', 'Closed']].forEach(function (entry) {
          var option = document.createElement('option');
          option.value = entry[0];
          option.textContent = entry[1];
          option.selected = item.status === entry[0];
          status.appendChild(option);
        });
        status.addEventListener('change', async function () {
          try {
            await request('/api/v1/admin/leads/' + encodeURIComponent(item.id) + '/status', {
              method: 'PUT',
              body: JSON.stringify({ status: status.value })
            });
            await Promise.all([loadLeads(), loadSummary()]);
            showNotice('Inquiry status updated.', false);
          } catch (error) {
            showNotice(error.message, true);
          }
        });
        action.appendChild(status);
        row.appendChild(action);
        leadsBody.appendChild(row);
      });
    }

    async function loadLeads() {
      var items = await request('/api/v1/admin/leads', { method: 'GET' });
      leadItems = items || [];
      renderLeads(leadItems);
    }

    function parseListingMedia(features) {
      var photoUrls = [];
      var videoUrls = [];
      var remaining = [];
      String(features || '').split(/[\r\n;|]+/).forEach(function (line) {
        var media = line.trim().match(/^(Photo URL|Gallery Photo|Video Tour|Virtual Tour)\s*:\s*(.+)$/i);
        if (!media) {
          if (line.trim()) remaining.push(line.trim());
          return;
        }
        var label = media[1].toLowerCase();
        var url = media[2].trim();
        if (label === 'photo url' || label === 'gallery photo') photoUrls.push(url);
        else videoUrls.push(url);
      });
      return {
        features: remaining.join('\n'),
        photoUrls: Array.from(new Set(photoUrls)),
        videoUrls: Array.from(new Set(videoUrls))
      };
    }

    function composeListingFeatures(features) {
      var lines = String(features || '').split(/[\r\n;|]+/).map(function (line) { return line.trim(); }).filter(Boolean);
      photoUrls.forEach(function (url) { lines.push('Photo URL: ' + url); });
      videoUrls.forEach(function (url) { lines.push('Video Tour: ' + url); });
      return lines.join('\n');
    }

    function safePhotoUrl(value) {
      try {
        var url = new URL(value);
        return url.protocol === 'https:' && !url.username && !url.password ? url.href : '';
      } catch (_) {
        return '';
      }
    }

    function videoPreview(value) {
      if (value.startsWith('/uploads/listings/') && /\.mp4(?:$|\?)/i.test(value) && !value.includes('..')) {
        return { source: value, kind: 'video' };
      }
      try {
        var url = new URL(value);
        if (url.protocol !== 'https:' || url.username || url.password) return null;
        var host = url.hostname.toLowerCase();
        var youtubeId = host === 'youtu.be'
          ? url.pathname.slice(1).split('/')[0]
          : (host === 'youtube.com' || host === 'www.youtube.com')
            ? url.searchParams.get('v')
            : '';
        if (youtubeId && /^[A-Za-z0-9_-]+$/.test(youtubeId)) {
          return { source: 'https://www.youtube-nocookie.com/embed/' + youtubeId, kind: 'embed' };
        }
        var vimeoId = (host === 'vimeo.com' || host === 'www.vimeo.com')
          ? url.pathname.split('/').filter(Boolean)[0]
          : '';
        if (vimeoId && /^\d+$/.test(vimeoId)) {
          return { source: 'https://player.vimeo.com/video/' + vimeoId, kind: 'embed' };
        }
        if (/\.mp4$/i.test(url.pathname)) return { source: url.href, kind: 'video' };
      } catch (_) {
        return null;
      }
      return null;
    }

    function renderMediaPreviews() {
      pendingVideoPreviewUrls.forEach(function (url) { URL.revokeObjectURL(url); });
      pendingVideoPreviewUrls = [];
      photoUrlPreviews.replaceChildren();
      photoUrls.forEach(function (url) {
        var card = document.createElement('article');
        card.className = 'admin-media-url-card';
        var image = document.createElement('img');
        image.src = url;
        image.alt = 'Property photo preview';
        image.loading = 'lazy';
        image.referrerPolicy = 'no-referrer';
        image.addEventListener('error', function () { image.alt = 'Photo preview unavailable'; });
        var label = document.createElement('p');
        label.textContent = url;
        var primary = document.createElement('button');
        primary.type = 'button';
        primary.textContent = primaryPhotoUrl === url ? 'Primary photo' : 'Set primary';
        primary.setAttribute('aria-pressed', String(primaryPhotoUrl === url));
        primary.addEventListener('click', function () {
          primaryPhotoUrl = url;
          renderMediaPreviews();
        });
        var remove = document.createElement('button');
        remove.type = 'button';
        remove.textContent = 'Remove';
        remove.setAttribute('aria-label', 'Remove photo URL');
        remove.style.top = '42px';
        remove.addEventListener('click', function () {
          photoUrls = photoUrls.filter(function (candidate) { return candidate !== url; });
          if (primaryPhotoUrl === url) primaryPhotoUrl = photoUrls[0] || '';
          renderMediaPreviews();
        });
        card.append(image, label, primary, remove);
        photoUrlPreviews.appendChild(card);
      });

      videoUrlPreviews.replaceChildren();
      videoUrls.forEach(function (url) {
        var card = document.createElement('article');
        card.className = 'admin-media-url-card';
        var preview = videoPreview(url);
        if (preview && preview.kind === 'embed') {
          var frame = document.createElement('iframe');
          frame.src = preview.source;
          frame.title = 'Property video preview';
          frame.loading = 'lazy';
          frame.referrerPolicy = 'strict-origin-when-cross-origin';
          frame.allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share';
          frame.allowFullscreen = true;
          card.appendChild(frame);
        } else if (preview) {
          var video = document.createElement('video');
          video.src = preview.source;
          video.controls = true;
          video.preload = 'metadata';
          video.playsInline = true;
          video.setAttribute('aria-label', 'Property video preview');
          card.appendChild(video);
        } else {
          var unavailable = document.createElement('p');
          unavailable.textContent = 'Preview unavailable';
          card.appendChild(unavailable);
        }
        var label = document.createElement('p');
        label.textContent = url;
        var remove = document.createElement('button');
        remove.type = 'button';
        remove.textContent = 'Remove';
        remove.setAttribute('aria-label', 'Remove video URL');
        remove.addEventListener('click', function () {
          videoUrls = videoUrls.filter(function (candidate) { return candidate !== url; });
          renderMediaPreviews();
        });
        card.append(label, remove);
        videoUrlPreviews.appendChild(card);
      });
      pendingVideoFiles.forEach(function (file, index) {
        var card = document.createElement('article');
        card.className = 'admin-media-url-card';
        var previewUrl = URL.createObjectURL(file);
        pendingVideoPreviewUrls.push(previewUrl);
        var video = document.createElement('video');
        video.src = previewUrl;
        video.controls = true;
        video.preload = 'metadata';
        video.playsInline = true;
        video.setAttribute('aria-label', 'Selected MP4 video preview');
        var label = document.createElement('p');
        label.textContent = file.name + ' · waiting to upload';
        var remove = document.createElement('button');
        remove.type = 'button';
        remove.textContent = 'Remove';
        remove.setAttribute('aria-label', 'Remove selected video');
        remove.addEventListener('click', function () {
          pendingVideoFiles.splice(index, 1);
          videoSelection.textContent = pendingVideoFiles.length
            ? pendingVideoFiles.length + ' video(s) ready to upload when saved.'
            : '';
          renderMediaPreviews();
        });
        card.append(video, label, remove);
        videoUrlPreviews.appendChild(card);
      });
    }

    function setListingMedia(photoValues, videoValues, primaryUrl) {
      photoUrls = photoValues;
      videoUrls = videoValues;
      primaryPhotoUrl = photoUrls.includes(primaryUrl) ? primaryUrl : photoUrls[0] || '';
      renderMediaPreviews();
    }

    function uploadedVideoFile(url, listingId) {
      var match = String(url).match(/^\/uploads\/listings\/(\d+)\/([a-f0-9]{32}\.mp4)$/);
      return match && match[1] === String(listingId) ? match[2] : '';
    }

    function addMediaUrl(input, type) {
      var value = input.value.trim();
      if (!value) return;
      if (type === 'photo') {
        var photoUrl = safePhotoUrl(value);
        if (!photoUrl) {
          showNotice('Use a valid HTTPS image URL.', true);
          return;
        }
        if (!photoUrls.includes(photoUrl)) {
          if (photoUrls.length >= 10) {
            showNotice('Add up to 10 photo URLs per property; use the photo uploader for larger galleries.', true);
            return;
          }
          photoUrls.push(photoUrl);
        }
        if (!primaryPhotoUrl) primaryPhotoUrl = photoUrl;
      } else {
        var preview = videoPreview(value);
        if (!preview) {
          showNotice('Use a secure MP4, YouTube, or Vimeo URL.', true);
          return;
        }
        if (!videoUrls.includes(value)) {
          if (videoUrls.length >= 10) {
            showNotice('Add up to 10 video tours per property.', true);
            return;
          }
          videoUrls.push(value);
        }
      }
      input.value = '';
      renderMediaPreviews();
      showNotice(type === 'photo' ? 'Photo preview added. Save the property to publish it.' : 'Video preview added. Save the property to publish it.', false);
    }

    async function uploadSelectedVideos(listingId) {
      var files = pendingVideoFiles.splice(0);
      if (!files.length) return;
      for (var index = 0; index < files.length; index += 1) {
        var file = files[index];
        if (file.type !== 'video/mp4' && !/\.mp4$/i.test(file.name)) {
          pendingVideoFiles.unshift.apply(pendingVideoFiles, files.slice(index));
          renderMediaPreviews();
          throw new Error('Choose MP4 video files only.');
        }
        videoSelection.textContent = 'Uploading video ' + (index + 1) + ' of ' + files.length + '…';
        var response = await fetch('/api/v1/admin/listings/' + encodeURIComponent(listingId) + '/videos', {
          method: 'POST',
          credentials: 'same-origin',
          headers: { 'Content-Type': 'video/mp4' },
          body: file
        });
        var result = await response.json().catch(function () { return null; });
        if (!response.ok || !result || !result.url) {
          pendingVideoFiles.unshift.apply(pendingVideoFiles, files.slice(index));
          renderMediaPreviews();
          throw new Error(result && result.error && result.error.message || 'Video upload failed.');
        }
        videoUrls.push(result.url);
        renderMediaPreviews();
      }
      videoSelection.textContent = '';
      videoInput.value = '';
      renderMediaPreviews();
    }

    function editListing(item, showPhotos) {
      if (pendingPhotoIndex < pendingPhotoFiles.length || pendingVideoFiles.length > 0) {
        showNotice('Save or cancel the pending media before switching properties.', true);
        return;
      }
      var media = parseListingMedia(item.features);
      persistedUploadedVideoUrls = media.videoUrls.filter(function (url) {
        return Boolean(uploadedVideoFile(url, item.id));
      });
      if (item.cover_image_url && /^https:\/\//i.test(item.cover_image_url) && !media.photoUrls.includes(item.cover_image_url)) {
        media.photoUrls.unshift(item.cover_image_url);
      }
      Object.keys(item).forEach(function (key) {
        var input = listingForm.elements.namedItem(key);
        if (!input) return;
        if (input.type === 'checkbox') input.checked = Boolean(item[key]);
        else input.value = key === 'features' ? media.features : item[key] == null ? '' : String(item[key]);
      });
      setListingMedia(media.photoUrls, media.videoUrls, item.cover_image_url);
      listingForm.dataset.coverImageUrl = item.cover_image_url || '';
      listingForm.dataset.coverImageWasExternal = String(/^https:\/\//i.test(item.cover_image_url || ''));
      listingForm.elements.namedItem('id').value = String(item.id);
      listingForm.hidden = false;
      photoManager.hidden = false;
      formTitle.textContent = 'Edit property';
      cancelEdit.hidden = false;
      loadPhotos(item.id).catch(function (error) { showNotice(error.message, true); });
      listingForm.scrollIntoView({ behavior: 'smooth', block: 'start' });
      if (showPhotos) photoInput.focus();
    }

    function resetForm() {
      listingForm.reset();
      listingForm.elements.namedItem('id').value = '';
      listingForm.dataset.coverImageUrl = '';
      listingForm.dataset.coverImageWasExternal = 'false';
      formTitle.textContent = 'Add a property';
      cancelEdit.hidden = true;
      listingForm.hidden = true;
      photoManager.hidden = true;
      photoItems = [];
      persistedUploadedVideoUrls = [];
      pendingPhotoFiles = [];
      pendingPhotoIndex = 0;
      pendingVideoFiles = [];
      setListingMedia([], []);
      renderPhotos();
      photoInput.value = '';
      videoInput.value = '';
      videoSelection.textContent = '';
      photoRetry.hidden = true;
      photoProgress.hidden = true;
      photoProgress.value = 0;
    }

    function showDeleteConfirmation(item, actions) {
      actions.replaceChildren();
      var prompt = document.createElement('span');
      prompt.className = 'admin-delete-confirmation-text';
      prompt.textContent = 'Delete "' + (item.title || 'this property') + '"? This cannot be undone.';
      prompt.setAttribute('role', 'status');

      var confirm = document.createElement('button');
      confirm.type = 'button';
      confirm.className = 'admin-danger';
      confirm.textContent = 'Confirm delete';
      confirm.addEventListener('click', function () {
        deleteListing(item, confirm, cancel);
      });

      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.className = 'admin-secondary';
      cancel.textContent = 'Cancel';
      cancel.addEventListener('click', function () {
        filterListings();
        focusDeleteAction(item.id);
      });

      actions.append(prompt, confirm, cancel);
      confirm.focus();
    }

    async function deleteListing(item, confirm, cancel) {
      confirm.disabled = true;
      cancel.disabled = true;
      confirm.textContent = 'Deleting...';
      try {
        await request('/api/v1/admin/listings/' + encodeURIComponent(item.id), { method: 'DELETE' });
        listingItems = listingItems.filter(function (listing) { return listing.id !== item.id; });
        filterListings();
        showNotice('Property deleted.', false);
        try {
          await Promise.all([loadListings(), loadSummary()]);
        } catch (error) {
          showNotice('Property deleted, but the dashboard could not refresh: ' + error.message, true);
        }
      } catch (error) {
        if (error.status === 404) {
          showNotice('Deletion was blocked: this may be a protected demo property or it may already have been removed. Demo properties are read-only.', true);
        } else {
          showNotice(error.message, true);
        }
        filterListings();
        focusDeleteAction(item.id);
      }
    }

    function focusDeleteAction(id) {
      var row = Array.from(listingsBody.querySelectorAll('tr'))
        .find(function (candidate) { return candidate.dataset.listingId === String(id); });
      row?.querySelector('.admin-listing-actions .admin-danger')?.focus();
    }

    loginForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(loginForm);
      try {
        await request('/api/v1/auth/login', {
          method: 'POST',
          body: JSON.stringify({ email: values.get('email'), password: values.get('password') })
        });
        setAuthenticated(true);
        showNotice('Signed in.', false);
        document.getElementById('admin-account-email').value = values.get('email');
        await Promise.all([loadAccount(), loadCalculatorSettings(), loadSummary(), loadListings(), loadLeads(), loadTestimonials()]);
      } catch (error) {
        showNotice(error.message, true);
      }
    });

    emailForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(emailForm);
      var submit = emailForm.querySelector('button[type="submit"]');
      submit.disabled = true;
      submit.textContent = 'Saving...';
      try {
        var account = await request('/api/v1/admin/account/email', {
          method: 'PUT',
          body: JSON.stringify({
            new_email: String(values.get('new_email') || '').trim(),
            current_password: String(values.get('current_password') || '')
          })
        });
        document.getElementById('admin-account-email').value = account.email;
        emailForm.reset();
        document.getElementById('admin-account-email').value = account.email;
        showNotice('Email address changed successfully.', false);
      } catch (error) {
        showNotice(error.message, true);
      } finally {
        submit.disabled = false;
        submit.textContent = 'Save Email Changes';
      }
    });

    passwordForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(passwordForm);
      var newPassword = String(values.get('new_password') || '');
      var confirmPassword = String(values.get('confirm_password') || '');
      if (newPassword !== confirmPassword) {
        showNotice('New passwords do not match.', true);
        return;
      }
      var submit = passwordForm.querySelector('button[type="submit"]');
      submit.disabled = true;
      submit.textContent = 'Updating...';
      try {
        await request('/api/v1/admin/account/password', {
          method: 'PUT',
          body: JSON.stringify({
            current_password: String(values.get('current_password') || ''),
            new_password: newPassword,
            confirm_password: confirmPassword
          })
        });
        passwordForm.reset();
        setAuthenticated(false);
        showNotice('Password changed. Sign in again with your new password.', false);
      } catch (error) {
        showNotice(error.message, true);
      } finally {
        submit.disabled = false;
        submit.textContent = 'Update Password';
      }
    });

    calculatorForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(calculatorForm);
      var submit = calculatorForm.querySelector('button[type="submit"]');
      submit.disabled = true;
      submit.textContent = 'Saving...';
      try {
        var config = await request('/api/v1/admin/calculators/mortgage', {
          method: 'PUT',
          body: JSON.stringify({
            title: values.get('title'),
            description: values.get('description'),
            enabled: values.get('enabled') === 'on',
            position: Number(values.get('position') || 0),
            default_home_price: Number(values.get('default_home_price') || 0),
            default_down_payment_percent: Number(values.get('default_down_payment_percent') || 0),
            default_interest_rate: Number(values.get('default_interest_rate') || 0),
            default_term_years: Number(values.get('default_term_years') || 30),
            default_property_tax: Number(values.get('default_property_tax') || 0),
            default_insurance: Number(values.get('default_insurance') || 0),
            default_hoa: Number(values.get('default_hoa') || 0)
          })
        });
        showNotice('Mortgage calculator settings saved.', false);
        await loadCalculatorSettings();
      } catch (error) {
        showNotice(error.message, true);
      } finally {
        submit.disabled = false;
        submit.textContent = 'Save calculator settings';
      }
    });

    testimonialForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(testimonialForm);
      var id = String(values.get('id') || '');
      var rating = String(values.get('rating') || '');
      var payload = {
        name: String(values.get('name') || '').trim(),
        city: String(values.get('city') || '').trim() || null,
        text: String(values.get('text') || '').trim(),
        rating: rating ? Number(rating) : null,
        source: String(values.get('source') || '').trim() || null,
        source_url: String(values.get('source_url') || '').trim() || null,
        consent_given: Boolean(values.get('consent_given')),
        approved: Boolean(values.get('approved'))
      };
      try {
        await request(id ? '/api/v1/admin/testimonials/' + encodeURIComponent(id) : '/api/v1/admin/testimonials', {
          method: id ? 'PUT' : 'POST',
          body: JSON.stringify(payload)
        });
        showNotice(id ? 'Testimonial updated.' : 'Testimonial created.', false);
        resetTestimonialForm();
        await loadTestimonials();
      } catch (error) {
        showNotice(error.message, true);
      }
    });

    listingForm.addEventListener('submit', async function (event) {
      event.preventDefault();
      var values = new FormData(listingForm);
      var id = values.get('id');
      var title = String(values.get('title') || '').trim();
      var payload = {
        mls_number: String(values.get('mls_number') || '').trim() || null,
        slug: String(values.get('slug') || '').trim(),
        title: title,
        description: String(values.get('description') || ''),
        address: String(values.get('address') || ''),
        city: String(values.get('city') || ''),
        state: String(values.get('state') || 'CA'),
        postal_code: String(values.get('postal_code') || ''),
        category: String(values.get('category') || 'single-family'),
        price: Number(values.get('price') || 0),
        bedrooms: Number(values.get('bedrooms') || 0),
        bathrooms: Number(values.get('bathrooms') || 0),
        sqft: Number(values.get('sqft') || 0),
        lot_size_sqft: String(values.get('lot_size_sqft') || '').trim() ? Number(values.get('lot_size_sqft')) : null,
        year_built: String(values.get('year_built') || '').trim() ? Number(values.get('year_built')) : null,
        features: composeListingFeatures(String(values.get('features') || '').trim()),
        status: String(values.get('status') || 'draft'),
        cover_image_url: null,
        is_featured: Boolean(values.get('is_featured'))
      };
      if (!payload.slug) payload.slug = title.toLowerCase().normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
      try {
        if (id) {
          await loadPhotos(id);
          var currentCover = photoItems.find(function (photo) { return photo.is_cover; });
          payload.cover_image_url = primaryPhotoUrl || (currentCover
            ? currentCover.path
            : listingForm.dataset.coverImageWasExternal === 'true'
              ? null
              : listingForm.dataset.coverImageUrl || null);
        }
        var saved = await request(id ? '/api/v1/admin/listings/' + encodeURIComponent(id) : '/api/v1/admin/listings', {
          method: id ? 'PUT' : 'POST',
          body: JSON.stringify(payload)
        });
        listingForm.elements.namedItem('id').value = String(saved.id);
        photoManager.hidden = false;
        formTitle.textContent = 'Edit property';
        await Promise.all([loadListings(), loadSummary(), loadPhotos(saved.id)]);
        await uploadSelectedPhotos(saved.id);
        await uploadSelectedVideos(saved.id);
        var uploadedCover = photoItems.find(function (photo) { return photo.is_cover; });
        payload.features = composeListingFeatures(String(values.get('features') || '').trim());
        payload.cover_image_url = primaryPhotoUrl || (uploadedCover
          ? uploadedCover.path
          : listingForm.dataset.coverImageWasExternal === 'true'
            ? null
            : payload.cover_image_url || saved.cover_image_url || null);
        await request('/api/v1/admin/listings/' + encodeURIComponent(saved.id), {
          method: 'PUT',
          body: JSON.stringify(payload)
        });
        for (var index = 0; index < persistedUploadedVideoUrls.length; index += 1) {
          var oldVideoUrl = persistedUploadedVideoUrls[index];
          if (videoUrls.includes(oldVideoUrl)) continue;
          var oldVideoFile = uploadedVideoFile(oldVideoUrl, saved.id);
          if (oldVideoFile) {
            try {
              await request('/api/v1/admin/listings/' + encodeURIComponent(saved.id) + '/videos/' + encodeURIComponent(oldVideoFile), {
                method: 'DELETE'
              });
            } catch (error) {
              throw new Error('Property saved, but removed video cleanup failed: ' + error.message);
            }
          }
        }
        persistedUploadedVideoUrls = videoUrls.filter(function (url) {
          return Boolean(uploadedVideoFile(url, saved.id));
        });
        await Promise.all([loadListings(), loadSummary()]);
        listingForm.dataset.coverImageUrl = payload.cover_image_url || '';
        listingForm.dataset.coverImageWasExternal = String(/^https:\/\//i.test(payload.cover_image_url || ''));
        showNotice(id ? 'Property updated.' : 'Property created.', false);
      } catch (error) {
        showNotice(error.message, true);
      }
    });

    document.getElementById('admin-logout').addEventListener('click', async function () {
      try {
        await request('/api/v1/auth/logout', { method: 'POST', body: '{}' });
        setAuthenticated(false);
        resetForm();
        resetTestimonialForm();
        showNotice('Signed out.', false);
      } catch (error) {
        showNotice(error.message, true);
      }
    });

    cancelEdit.addEventListener('click', resetForm);
    cancelTestimonialEdit.addEventListener('click', resetTestimonialForm);
    listingForm.elements.namedItem('title').addEventListener('input', function (event) {
      var slug = listingForm.elements.namedItem('slug');
      if (!listingForm.elements.namedItem('id').value || !slug.value) {
        slug.value = event.target.value.toLowerCase().normalize('NFKD')
          .replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
      }
    });
    function openAddProperty() {
      showAdminPanel('properties');
      resetForm();
      listingForm.hidden = false;
      photoManager.hidden = false;
      formTitle.textContent = 'Add a property';
      listingForm.scrollIntoView({ behavior: 'smooth', block: 'start' });
      listingForm.elements.namedItem('title').focus();
    }

    document.getElementById('admin-add-property').addEventListener('click', openAddProperty);
    document.getElementById('admin-nav-add-property').addEventListener('click', openAddProperty);
    document.getElementById('admin-nav-logout').addEventListener('click', function () {
      document.getElementById('admin-logout').click();
    });
    document.getElementById('admin-listings-previous').addEventListener('click', function () {
      listingPage = Math.max(1, listingPage - 1);
      loadListings().catch(function (error) { showNotice(error.message, true); });
    });
    document.getElementById('admin-listings-next').addEventListener('click', function () {
      listingPage = Math.min(listingPageCount, listingPage + 1);
      loadListings().catch(function (error) { showNotice(error.message, true); });
    });
    document.getElementById('admin-property-search').addEventListener('input', filterListings);
    document.getElementById('admin-property-status').addEventListener('change', filterListings);
    document.querySelectorAll('[data-lead-filter]').forEach(function (button) {
      button.addEventListener('click', function () {
        leadFilter = button.dataset.leadFilter || 'all';
        document.querySelectorAll('[data-lead-filter]').forEach(function (tab) {
          var active = tab === button;
          tab.classList.toggle('is-active', active);
          tab.setAttribute('aria-pressed', String(active));
        });
        renderLeads(leadItems);
      });
    });
    document.getElementById('admin-add-photo-url').addEventListener('click', function () {
      addMediaUrl(photoUrlEntry, 'photo');
    });
    photoUrlEntry.addEventListener('keydown', function (event) {
      if (event.key === 'Enter') {
        event.preventDefault();
        addMediaUrl(photoUrlEntry, 'photo');
      }
    });
    document.getElementById('admin-add-video-url').addEventListener('click', function () {
      addMediaUrl(videoUrlEntry, 'video');
    });
    videoUrlEntry.addEventListener('keydown', function (event) {
      if (event.key === 'Enter') {
        event.preventDefault();
        addMediaUrl(videoUrlEntry, 'video');
      }
    });
    videoInput.addEventListener('change', function () {
      var files = Array.from(videoInput.files || []);
      if (!files.length) return;
      pendingVideoFiles = pendingVideoFiles.concat(files);
      videoInput.value = '';
      videoSelection.textContent = pendingVideoFiles.length + (pendingVideoFiles.length === 1
        ? ' video ready to upload when saved.'
        : ' videos ready to upload when saved.');
      renderMediaPreviews();
    });
    photoInput.addEventListener('change', async function () {
      var listingId = listingForm.elements.namedItem('id').value;
      var selectedCount = photoInput.files ? photoInput.files.length : 0;
      photoSelection.textContent = selectedCount
        ? selectedCount + (selectedCount === 1 ? ' photo selected.' : ' photos selected.')
        : '';
      if (!photoInput.files.length) return;
      pendingPhotoFiles = pendingPhotoFiles.slice(pendingPhotoIndex).concat(Array.from(photoInput.files));
      pendingPhotoIndex = 0;
      if (!listingId) {
        photoSelection.textContent = pendingPhotoFiles.length + (pendingPhotoFiles.length === 1
          ? ' photo ready to upload after saving.'
          : ' photos ready to upload after saving.');
        return;
      }
      try {
        await uploadSelectedPhotos(listingId);
      } catch (error) {
        photoRetry.hidden = !photoInput.files.length;
        showNotice(error.message + ' Unsent photos remain selected; retry the upload.', true);
      }
    });
    photoDropzone.addEventListener('dragover', function (event) {
      event.preventDefault();
      photoDropzone.classList.add('is-dragging');
    });
    photoDropzone.addEventListener('dragleave', function (event) {
      if (!photoDropzone.contains(event.relatedTarget)) {
        photoDropzone.classList.remove('is-dragging');
      }
    });
    photoDropzone.addEventListener('drop', function (event) {
      event.preventDefault();
      photoDropzone.classList.remove('is-dragging');
      var files = Array.from(event.dataTransfer.files || []).filter(function (file) {
        return file.type.startsWith('image/');
      });
      if (!files.length) {
        showNotice('Choose image files to upload.', true);
        return;
      }
      if (typeof DataTransfer !== 'undefined') {
        var transfer = new DataTransfer();
        files.forEach(function (file) { transfer.items.add(file); });
        photoInput.files = transfer.files;
      }
      photoInput.dispatchEvent(new Event('change', { bubbles: true }));
    });
    photoRetry.addEventListener('click', async function () {
      var listingId = listingForm.elements.namedItem('id').value;
      if (!listingId || !photoInput.files.length) return;
      try {
        await uploadSelectedPhotos(listingId);
      } catch (error) {
        photoRetry.hidden = false;
        showNotice(error.message + ' Some photos are still waiting to upload.', true);
      }
    });

    request('/api/v1/auth/session', { method: 'GET' }).then(function (session) {
      setAuthenticated(Boolean(session.authenticated));
      if (session.authenticated) {
        return Promise.all([loadAccount(), loadCalculatorSettings(), loadSummary(), loadListings(), loadLeads(), loadTestimonials()]);
      }
    }).catch(function (error) {
      setAuthenticated(false);
      showNotice(error.message, true);
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
