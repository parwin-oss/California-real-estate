(() => {
  const cityCoordinates = {
    Sacramento: [38.5816, -121.4944],
    "Elk Grove": [38.4088, -121.3716],
    Roseville: [38.7521, -121.288],
    "El Dorado Hills": [38.6857, -121.0822],
    Folsom: [38.6779, -121.1761],
    Lincoln: [38.8916, -121.293],
    Rocklin: [38.7907, -121.2358],
    Antelope: [38.708, -121.3299],
    "Rancho Cordova": [38.5891, -121.3027],
  };
  const zipCoordinates = {
    "95630": [38.6779, -121.1761],
    "95648": [38.8916, -121.293],
    "95661": [38.7521, -121.288],
    "95670": [38.5891, -121.3027],
    "95678": [38.7521, -121.288],
    "95682": [38.6857, -121.0822],
    "95762": [38.6857, -121.0822],
    "95677": [38.7907, -121.2358],
    "95747": [38.7907, -121.355],
    "95765": [38.8157, -121.273],
    "95757": [38.4088, -121.3716],
    "95843": [38.708, -121.3299],
    "95814": [38.5816, -121.4944],
  };
  let map;
  let activeMapElement;
  let leafletLoading;
  let leafletStyleLoaded = false;
  let markers = [];
  let markerByProperty = new Map();
  let activeMapView = "list";

  const readCity = (value) => value.replace(/,\s*(CA|California)$/i, "").trim();

  function loadLeaflet() {
    if (leafletLoading) return leafletLoading;

    const dependencies = [];
    if (!leafletStyleLoaded) {
      dependencies.push(new Promise((resolve, reject) => {
        const stylesheet = document.createElement("link");
        stylesheet.rel = "stylesheet";
        stylesheet.href = "/leaflet/leaflet.css";
        stylesheet.onload = () => {
          leafletStyleLoaded = true;
          resolve();
        };
        stylesheet.onerror = () => reject(new Error("Leaflet stylesheet could not be loaded"));
        document.head.append(stylesheet);
      }));
    }
    if (!window.L) {
      dependencies.push(new Promise((resolve, reject) => {
        const script = document.createElement("script");
        script.src = "/leaflet/leaflet.js";
        script.onload = resolve;
        script.onerror = () => reject(new Error("Leaflet map library could not be loaded"));
        document.head.append(script);
      }));
    }

    leafletLoading = Promise.all(dependencies).then(() => {
      if (!window.L) throw new Error("Leaflet map library did not initialize");
    });
    return leafletLoading;
  }

  function initializeMap(mapElement) {
    if (map && activeMapElement !== mapElement) {
      map.remove();
      map = undefined;
      markers = [];
    }
    if (map || !window.L) return;
    mapElement.replaceChildren();
    activeMapElement = mapElement;
    const [center, zoom] = searchMapCenter();
    map = window.L.map(mapElement, { scrollWheelZoom: false }).setView(center, zoom);
    window.L.tileLayer("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png", {
      maxZoom: 18,
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap contributors</a>',
    }).addTo(map);

    updateMapMarkers(true);
  }

  function coordinatesForCard(card, index) {
    const latitude = Number(card.dataset.mapLatitude);
    const longitude = Number(card.dataset.mapLongitude);
    if (Number.isFinite(latitude) && Number.isFinite(longitude) && latitude && longitude) {
      return [latitude, longitude];
    }

    const city = readCity(card.dataset.mapCity || "").split(",")[0];
    const postalCode = (card.dataset.mapPostalCode || "").trim();
    const base = zipCoordinates[postalCode] || cityCoordinates[city];
    if (!base) return null;
    const id = Number(card.dataset.propertyId) || index + 1;
    const offset = ((id % 9) - 4) * 0.0015;
    return [base[0] + offset, base[1] - offset];
  }

  function formatPrice(card) {
    const price = Number(card.dataset.mapPriceValue);
    return price > 0
      ? "$" + new Intl.NumberFormat("en-US", { notation: "compact", maximumFractionDigits: 1 }).format(price)
      : "Ask";
  }

  function selectCard(card, openPopup) {
    document.querySelectorAll("[data-property-list] .listing-card").forEach((item) => {
      item.classList.toggle("is-map-active", item === card);
    });
    const id = String(card.dataset.propertyId || "");
    const marker = markerByProperty.get(id);
    if (marker && openPopup) {
      marker.openPopup();
      map.panTo(marker.getLatLng(), { animate: true });
    }
  }

  function updateMapMarkers(fitBounds) {
    const mapElement = document.getElementById("property-map");
    if (!map || !mapElement || !window.L) return;
    markers.forEach((marker) => marker.remove());
    markers = [];
    markerByProperty = new Map();
    mapElement.querySelectorAll(".map-no-markers").forEach((item) => item.remove());
    const cards = Array.from(document.querySelectorAll("[data-property-list] .listing-card"))
      .filter((card) => !card.hidden);
    cards.forEach((card, index) => {
      const coordinates = coordinatesForCard(card, index);
      if (!coordinates) return;
      const markerLabel = document.createElement("span");
      markerLabel.textContent = formatPrice(card);
      const icon = window.L.divIcon({
        className: "property-map-marker",
        html: markerLabel,
        iconSize: [92, 34],
        iconAnchor: [46, 17],
      });
      const marker = window.L.marker(coordinates, { icon }).addTo(map);
      const popup = document.createElement("div");
      popup.className = "property-map-popup";
      const heading = document.createElement("strong");
      heading.textContent = card.querySelector(".listing-card-heading h3")?.textContent?.trim() || "California property";
      const city = document.createElement("span");
      city.textContent = readCity(card.dataset.mapCity || "") + " · Approximate location";
      const link = document.createElement("a");
      link.href = card.querySelector(".listing-card-image")?.getAttribute("href") || "#";
      link.textContent = "View property";
      popup.append(heading, city, link);
      marker.bindPopup(popup);
      marker.on("click", () => {
        selectCard(card, false);
        card.scrollIntoView({ behavior: "smooth", block: "nearest" });
      });
      markers.push(marker);
      markerByProperty.set(String(card.dataset.propertyId || ""), marker);
    });

    if (markers.length) {
      if (fitBounds) {
        map.fitBounds(window.L.featureGroup(markers).getBounds().pad(0.18), { maxZoom: 11 });
      }
    } else {
      const message = document.createElement("p");
      message.className = "map-no-markers";
      message.textContent = "No matching listings have map locations in the displayed service areas.";
      mapElement.append(message);
    }
  }

  function applyDiscoveryFilters() {
    const list = document.querySelector("[data-property-list]");
    if (!list) return;
    const query = (document.getElementById("discovery-query")?.value || "").trim().toLowerCase();
    const minimum = Number(document.getElementById("discovery-min-price")?.value || 0);
    const maximum = Number(document.getElementById("discovery-max-price")?.value || 0);
    const beds = Number(document.getElementById("discovery-beds")?.value || 0);
    const baths = Number(document.getElementById("discovery-baths")?.value || 0);
    const type = (document.getElementById("discovery-type")?.value || "").toLowerCase();
    const status = (document.getElementById("discovery-status")?.value || "all").toLowerCase();
    let visible = 0;
    list.querySelectorAll(".listing-card").forEach((card) => {
      const price = Number(card.dataset.mapPriceValue) || 0;
      const cardStatus = (card.dataset.mapStatus || "active").toLowerCase();
      const searchable = [
        card.dataset.mapCity,
        card.dataset.mapCategory,
        card.querySelector(".listing-card-heading h3")?.textContent,
        card.querySelector(".listing-card-address")?.textContent,
      ].join(" ").toLowerCase();
      const matches = (!query || searchable.includes(query))
        && (!minimum || price >= minimum)
        && (!maximum || price <= maximum)
        && (!beds || Number(card.dataset.mapBeds) >= beds)
        && (!baths || Number(card.dataset.mapBaths) >= baths)
        && (!type || (card.dataset.mapCategory || "").toLowerCase().includes(type))
        && (status === "all" || cardStatus === status);
      card.hidden = !matches;
      if (matches) visible += 1;
    });
    const count = document.querySelector(".results-count");
    if (count) count.textContent = `${visible} ${visible === 1 ? "property" : "properties"} shown`;
    updateMapMarkers(false);
  }

  function initializeDiscoveryControls() {
    const params = new URLSearchParams(window.location.search);
    const values = {
      "discovery-query": params.get("q") || params.get("city") || "",
      "discovery-min-price": params.get("min_price") || "",
      "discovery-max-price": params.get("max_price") || "",
      "discovery-beds": params.get("beds") || "",
      "discovery-baths": params.get("min_bath") || "",
      "discovery-type": (params.get("category") || "").replaceAll("-", " "),
      "discovery-status": params.get("status") || "all",
    };
    Object.entries(values).forEach(([id, value]) => {
      const input = document.getElementById(id);
      if (input) input.value = value;
    });
  }

  function searchMapCenter() {
    const params = new URLSearchParams(window.location.search);
    const city = readCity(params.get("city") || "");
    const query = readCity(params.get("q") || "");
    const zip = query.match(/\b\d{5}\b/)?.[0];
    if (zip && zipCoordinates[zip]) return [zipCoordinates[zip], 12];

    const searchText = `${city} ${query}`.toLowerCase();
    const match = Object.entries(cityCoordinates).find(([name]) =>
      searchText.includes(name.toLowerCase()),
    );
    return match ? [match[1], 12] : [[38.65, -121.35], 9];
  }

  function showView(view) {
    const listElement = document.getElementById("property-list-view");
    const mapPanel = document.getElementById("property-map-view");
    const mapElement = document.getElementById("property-map");
    if (!listElement || !mapPanel || !mapElement) return;

    const showMap = view === "map";
    activeMapView = view;
    const isMobile = window.matchMedia("(max-width: 760px)").matches;
    listElement.hidden = isMobile && showMap;
    mapPanel.hidden = isMobile && !showMap;
    document.querySelectorAll("[data-property-view]").forEach((button) => {
      const active = button.dataset.propertyView === view;
      button.classList.toggle("is-active", active);
      button.setAttribute("aria-pressed", String(active));
    });
    const url = new URL(window.location.href);
    if (showMap) url.searchParams.set("view", "map");
    else url.searchParams.delete("view");
    window.history.replaceState({}, "", url);
    if (!isMobile || showMap) {
      loadLeaflet()
        .then(() => {
          initializeMap(mapElement);
          window.setTimeout(() => map?.invalidateSize(), 0);
        })
        .catch(() => {
          leafletLoading = undefined;
          mapElement.textContent =
            "The interactive map is unavailable right now. Please use List or try again.";
          mapElement.setAttribute("role", "alert");
        });
    }
  }

  function showSearchMode(modeButton) {
    const tabs = modeButton.closest(".search-mode-tabs");
    const experience = tabs?.closest(".search-experience");
    if (!tabs || !experience) return;
    const mode = modeButton.dataset.searchMode;

    tabs.querySelectorAll("[data-search-mode]").forEach((button) => {
      const active = button === modeButton;
      button.setAttribute("aria-selected", String(active));
      button.tabIndex = active ? 0 : -1;
    });
    experience.querySelectorAll("[data-search-panel]").forEach((panel) => {
      panel.hidden = panel.dataset.searchPanel !== mode;
    });
  }

  function activateInitialMapView() {
    if (
      window.location.pathname === "/properties" &&
      new URLSearchParams(window.location.search).get("view") === "map"
    ) {
      if (document.querySelector('[data-property-view="map"]')) {
        showView("map");
        return;
      }
      const observer = new MutationObserver(() => {
        if (document.querySelector('[data-property-view="map"]')) {
          observer.disconnect();
          showView("map");
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
    }
  }

  document.addEventListener("click", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    const modeButton = target?.closest("[data-search-mode]");
    if (modeButton) {
      showSearchMode(modeButton);
    }

    const viewButton = target?.closest("[data-property-view]");
    if (viewButton) showView(viewButton.dataset.propertyView);
    const card = target?.closest("[data-property-list] .listing-card");
    if (card && !target?.closest("a, button")) selectCard(card, true);

    if (target?.closest("[data-map-fit]")) {
      if (map && markers.length) {
        map.fitBounds(window.L.featureGroup(markers).getBounds().pad(0.35), { maxZoom: 9 });
      } else {
        document.getElementById("property-map")?.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    }
  });

  document.addEventListener("input", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest(".discovery-filters")) applyDiscoveryFilters();
  });

  document.addEventListener("change", (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest(".discovery-filters")) applyDiscoveryFilters();
  });

  window.addEventListener("resize", () => {
    const list = document.getElementById("property-list-view");
    const panel = document.getElementById("property-map-view");
    if (list && panel) {
      const mobile = window.matchMedia("(max-width: 760px)").matches;
      list.hidden = mobile && activeMapView === "map";
      panel.hidden = mobile && activeMapView !== "map";
      window.setTimeout(() => map?.invalidateSize(), 0);
    }
  });

  document.addEventListener("keydown", (event) => {
    const tab = event.target instanceof Element
      ? event.target.closest("[data-search-mode]")
      : null;
    if (!tab) return;
    const tabs = Array.from(tab.closest(".search-mode-tabs").querySelectorAll("[data-search-mode]"));
    const currentIndex = tabs.indexOf(tab);
    let nextIndex;
    if (event.key === "ArrowRight") nextIndex = (currentIndex + 1) % tabs.length;
    else if (event.key === "ArrowLeft") nextIndex = (currentIndex - 1 + tabs.length) % tabs.length;
    else if (event.key === "Home") nextIndex = 0;
    else if (event.key === "End") nextIndex = tabs.length - 1;
    else return;
    event.preventDefault();
    tabs[nextIndex].focus();
    showSearchMode(tabs[nextIndex]);
  });

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", activateInitialMapView, { once: true });
  } else {
    activateInitialMapView();
  }
  function bootDiscovery() {
    const listings = document.querySelector("[data-property-list]");
    if (!listings || listings.dataset.mapInitialized === "true") return Boolean(listings);
    listings.dataset.mapInitialized = "true";
    initializeDiscoveryControls();
    const refresh = () => {
      applyDiscoveryFilters();
      const mapElement = document.getElementById("property-map");
      if (!mapElement) return;
      loadLeaflet().then(() => {
        initializeMap(mapElement);
        updateMapMarkers(false);
        if (!window.matchMedia("(max-width: 760px)").matches || activeMapView === "map") {
          window.setTimeout(() => map?.invalidateSize(), 0);
        }
      }).catch(() => {
        leafletLoading = undefined;
        mapElement.textContent = "The interactive map is unavailable right now. Please use the property list or try again.";
        mapElement.setAttribute("role", "alert");
      });
    };
    const observer = new MutationObserver(refresh);
    observer.observe(listings, { childList: true });
    refresh();
    if (new URLSearchParams(window.location.search).get("view") === "map") showView("map");
    return true;
  }

  if (!bootDiscovery()) {
    const observer = new MutationObserver(() => {
      if (bootDiscovery()) observer.disconnect();
    });
    observer.observe(document.body, { childList: true, subtree: true });
  }
})();
