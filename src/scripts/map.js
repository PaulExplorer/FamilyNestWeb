function initMap() {
  const mapModalOverlay = document.getElementById("map-modal-overlay");
  const openMapBtn = document.getElementById("map-btn");
  const closeMapBtn = document.getElementById("close-map-modal-btn");
  const mapContainer = document.getElementById("map-container");

  let map = null;
  let markersLayer = null;

  function initializeMap() {
    if (!map && L) {
      map = L.map(mapContainer).setView([46.603354, 1.888334], 5); // Center on France

      L.tileLayer("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png", {
        attribution:
          '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
      }).addTo(map);

      markersLayer = L.layerGroup().addTo(map);
    }
  }

  function renderMapEvents() {
    if (!map || !markersLayer) return;

    markersLayer.clearLayers();

    const eventsByCity = window.wasmBindings.get_event_by_cities();

    if (eventsByCity.length === 0) {
      return;
    }

    eventsByCity.forEach(([cityName, lat, lon, eventCounts]) => {
      let popupContent = `<b>${cityName}</b><br/>`;
      let totalEvents = 0;

      for (const [eventType, count] of eventCounts.entries()) {
        const translatedType =
          translate(eventTypesTranslateKey[eventType]) || eventType;
        popupContent += `${translatedType}: ${count}<br/>`;
        totalEvents += count;
      }

      if (totalEvents > 0) {
        let markerColor = "#4CAF50";
        let markerRadius = 8;

        if (totalEvents > 60) {
          markerColor = "#5C0000";
          markerRadius = 24;
        } else if (totalEvents > 35) {
          markerColor = "#8B0000";
          markerRadius = 20;
        } else if (totalEvents > 15) {
          markerColor = "#F44336";
          markerRadius = 16;
        } else if (totalEvents > 5) {
          markerColor = "#FFC107";
          markerRadius = 12;
        }

        const marker = L.circleMarker([lat, lon], {
          radius: markerRadius,
          fillColor: markerColor,
          color: "#000",
          weight: 1,
          opacity: 1,
          fillOpacity: 0.8,
        });
        marker.bindPopup(popupContent);
        markersLayer.addLayer(marker);
      }
    });
  }

  openMapBtn.addEventListener("click", () => {
    mapModalOverlay.classList.add("visible");
    initializeMap();

    setTimeout(() => map.invalidateSize(), 10);
    renderMapEvents();
  });

  function closeModal() {
    mapModalOverlay.classList.remove("visible");
  }

  closeMapBtn.addEventListener("click", () => {
    closeModal();
  });

  mapModalOverlay.addEventListener("click", (event) => {
    if (event.target === mapModalOverlay) {
      closeModal();
    }
  });

  document.addEventListener("keydown", (event) => {
    if (
      event.key === "Escape" &&
      mapModalOverlay.classList.contains("visible")
    ) {
      closeModal();
    }
  });
}
