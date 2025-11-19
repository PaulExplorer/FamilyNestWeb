async function fetchNominatim(query) {
  try {
    const response = await fetch(
      `${NOMINATIM_API_URL}${encodeURIComponent(query)}`
    );
    if (!response.ok) throw new Error(`HTTP error! status: ${response.status}`);
    return await response.json();
  } catch (error) {
    console.error("Error fetching Nominatim data:", error);
    return [];
  }
}

function displayPlaceSearchResults(
  resultsDiv,
  placeInput,
  nameInput,
  latitudeInput,
  longitudeInput,
  results
) {
  resultsDiv.innerHTML = "";
  if (results.length === 0) {
    resultsDiv.innerHTML = `<div class='no-results'>${translate(
      "FORM.NO_RESULT_FOUND"
    )}</div>`;
    return;
  }
  results.forEach((result) => {
    const resultItem = document.createElement("div");
    resultItem.classList.add("place-search-result-item");
    resultItem.textContent = result.display_name;
    resultItem.addEventListener("click", () => {
      placeInput.value = result.display_name;
      nameInput.value = result.name;
      latitudeInput.value = result.lat;
      longitudeInput.value = result.lon;
      resultsDiv.innerHTML = "";
    });
    resultsDiv.appendChild(resultItem);
  });
}

function createEventElement(eventType, event = null, index = 0) {
  const eventDiv = document.createElement("div");
  eventDiv.classList.add("event");
  eventDiv.id = `${eventType}-${index}`;
  const eventHeader = document.createElement("div");
  eventHeader.classList.add("event-header");
  const event_title = document.createElement("p");
  event_title.textContent = translate(eventTypesTranslateKey[eventType]);
  eventHeader.appendChild(event_title);
  const removeButton = document.createElement("button");
  removeButton.classList.add("remove-event-button");
  removeButton.innerHTML = `<img src="/static/images/icons/delete_24dp_FFF_FILL0_wght400_GRAD0_opsz24.svg" alt="${translate(
    "ALT.DELETE"
  )}"/>`;
  removeButton.addEventListener("click", () => {
    const source = eventDiv.closest(".modal") || eventDiv.closest("aside");
    const eventChoiceSelect = source.querySelector(".event-choice");
    const [eventType] = eventDiv.id.split("-");
    eventDiv.remove();
    if (!repeatableEvents.has(eventType)) {
      eventChoiceSelect.appendChild(
        new Option(translate(eventTypesTranslateKey[eventType]), eventType)
      );
      const options = Array.from(eventChoiceSelect.options);
      options.sort((a, b) => eventOrder[a.value] - eventOrder[b.value]);
      eventChoiceSelect.innerHTML = "";
      options.forEach((option) => eventChoiceSelect.appendChild(option));
    }
    if (source.querySelector(".events-selector").style.display === "none") {
      source.querySelector(".events-selector").style.display = "flex";
    }
  });
  if (is_local_editable) {
    eventHeader.appendChild(removeButton);
  }
  eventDiv.appendChild(eventHeader);

  const dateDiv = document.createElement("div");
  dateDiv.classList.add("date");
  const datePrecision = document.createElement("select");
  datePrecision.name = "date-precision";
  datePrecision.classList.add("date-precision");
  datePrecision.id = `date-precision-${eventDiv.id}`;
  for (const precisionKey in datePrecisionsTranslateKey) {
    const option = document.createElement("option");
    option.value = precisionKey;
    option.textContent = translate(datePrecisionsTranslateKey[precisionKey]);
    datePrecision.appendChild(option);
  }
  datePrecision.value = event ? event.date.split(" ")[0] : "Nor.";
  dateDiv.appendChild(datePrecision);

  let dateParts = event ? event.date.split(" ")[1].split("-") : ["", "", ""];
  const dateInputDay = document.createElement("input");
  dateInputDay.classList.add("day");
  dateInputDay.name = "date-day";
  dateInputDay.type = "number";
  dateInputDay.placeholder = translate("DATE.DAY");
  dateInputDay.value = dateParts[2] || "";
  dateInputDay.min = "0";
  dateInputDay.max = "31";
  dateDiv.appendChild(dateInputDay);

  const dateInputMonth = document.createElement("input");
  dateInputMonth.classList.add("month");
  dateInputMonth.name = "date-month";
  dateInputMonth.type = "number";
  dateInputMonth.placeholder = translate("DATE.MONTH");
  dateInputMonth.value = dateParts[1] || "";
  dateInputMonth.min = "0";
  dateInputMonth.max = "12";
  dateDiv.appendChild(dateInputMonth);

  const dateInputYear = document.createElement("input");
  dateInputYear.classList.add("year");
  dateInputYear.name = "date-year";
  dateInputYear.type = "number";
  dateInputYear.placeholder = translate("DATE.YEAR");
  dateInputYear.value = dateParts[0] || "";
  dateInputYear.min = "0";
  dateInputYear.max = "9999";
  dateDiv.appendChild(dateInputYear);
  eventDiv.appendChild(dateDiv);

  const placeSearchContainer = document.createElement("div");
  placeSearchContainer.classList.add("place-search-container");
  const placeInput = document.createElement("input");
  placeInput.classList.add("place");
  placeInput.name = "place";
  placeInput.type = "text";
  placeInput.placeholder = translate("PLACEHOLDER.PLACE");
  placeInput.value = event ? event.place.display_name : "";
  placeSearchContainer.appendChild(placeInput);

  const searchResultsDiv = document.createElement("div");
  searchResultsDiv.classList.add("place-search-results");
  placeSearchContainer.appendChild(searchResultsDiv);
  eventDiv.appendChild(placeSearchContainer);

  const nameInput = document.createElement("input");
  nameInput.type = "hidden";
  nameInput.classList.add("place-name");
  nameInput.value = event && event.place.name ? event.place.name : "";
  eventDiv.appendChild(nameInput);

  const latitudeInput = document.createElement("input");
  latitudeInput.type = "hidden";
  latitudeInput.classList.add("place-latitude");
  latitudeInput.value =
    event && event.place.coord ? event.place.coord.latitude : "";
  eventDiv.appendChild(latitudeInput);

  const longitudeInput = document.createElement("input");
  longitudeInput.type = "hidden";
  longitudeInput.classList.add("place-longitude");
  longitudeInput.value =
    event && event.place.coord ? event.place.coord.longitude : "";
  eventDiv.appendChild(longitudeInput);

  let searchTimeout;
  placeInput.addEventListener("input", () => {
    clearTimeout(searchTimeout);
    searchTimeout = setTimeout(async () => {
      const query = placeInput.value.trim();
      if (query.length > 2) {
        latitudeInput.value = "";
        longitudeInput.value = "";
        searchResultsDiv.innerHTML = "";
        const results = await fetchNominatim(query);
        displayPlaceSearchResults(
          searchResultsDiv,
          placeInput,
          nameInput,
          latitudeInput,
          longitudeInput,
          results
        );
      } else {
        searchResultsDiv.innerHTML = "";
      }
    }, 500);
  });

  const noteInput = document.createElement("textarea");
  noteInput.classList.add("note");
  noteInput.name = "note";
  noteInput.placeholder = translate("PLACEHOLDER.NOTE");
  noteInput.value = event ? event.note : "";
  eventDiv.appendChild(noteInput);

  if (!is_local_editable) {
    datePrecision.disabled = true;
    dateInputDay.disabled = true;
    dateInputMonth.disabled = true;
    dateInputYear.disabled = true;
    placeInput.disabled = true;
    noteInput.disabled = true;
  }
  return eventDiv;
}

function createSourceElement(sourceText = "") {
  const sourceItem = document.createElement("div");
  sourceItem.classList.add("source-item");
  const sourceInput = document.createElement("input");
  sourceInput.type = "text";
  sourceInput.classList.add("source-input");
  sourceInput.value = sourceText;
  sourceInput.placeholder = translate("PLACEHOLDER.SOURCE");
  sourceItem.appendChild(sourceInput);
  if (is_local_editable) {
    const removeButton = document.createElement("button");
    removeButton.classList.add("remove-source-button");
    removeButton.innerHTML = `<img src="/static/images/icons/delete_24dp_FFF_FILL0_wght400_GRAD0_opsz24.svg" alt="${translate(
      "ALT.DELETE"
    )}"/>`;
    removeButton.addEventListener("click", () => {
      sourceItem.remove();
      currentPerson.sources.splice(
        currentPerson.sources.indexOf(sourceInput.value),
        1
      );
    });
    sourceItem.appendChild(removeButton);
  } else {
    sourceInput.disabled = true;
  }
  return sourceItem;
}

/**
 * Analyzes a date string and converts it into a comparable object.
 * @param {string} dateStr - The date string (e.g., "Nor. 1990-5-15").
 * @returns {{year: number, month: number, day: number}} An object representing the date.
 */
function parseDate(dateStr) {
  if (!dateStr || typeof dateStr !== "string") {
    return { year: 0, month: 0, day: 0 };
  }
  const parts = dateStr.split(" ");
  const datePart = parts.length > 1 ? parts[1] : parts[0];
  const [year, month, day] = datePart
    .split("-")
    .map((p) => parseInt(p, 10) || 0);
  return { year, month, day };
}

function addEventToSource(source, events) {
  const eventsDiv = source.querySelector(".events");
  const eventChoiceSelect = source.querySelector(".event-choice");
  eventsDiv.innerHTML = "";
  eventChoiceSelect.innerHTML = "";
  // Group events by their `eventOrder` value
  const eventsByOrder = new Map();
  for (const [eventType, eventList] of events.entries()) {
    if (eventTypesTranslateKey[eventType]) {
      const order = eventOrder[eventType];
      if (!eventsByOrder.has(order)) {
        eventsByOrder.set(order, []);
      }
      const group = eventsByOrder.get(order);
      eventList.forEach((event, index) => {
        group.push({ eventType, event, originalIndex: index });
      });
    }
  }
  const sortedGroups = Array.from(eventsByOrder.entries()).sort(
    ([orderA], [orderB]) => orderA - orderB
  );
  for (const [, eventGroup] of sortedGroups) {
    eventGroup.sort((a, b) => {
      const dateA = parseDate(a.event.date);
      const dateB = parseDate(b.event.date);
      if (dateA.year !== dateB.year) return dateA.year - dateB.year;
      if (dateA.month !== dateB.month) return dateA.month - dateB.month;
      return dateA.day - dateB.day;
    });
    // Display sorted events
    eventGroup.forEach(({ eventType, event, originalIndex }) => {
      eventsDiv.appendChild(
        createEventElement(eventType, event, originalIndex)
      );
    });
  }
  const eventDefined = Array.from(events.keys());
  const availableEvents = Object.keys(eventTypesTranslateKey).filter(
    (et) => !eventDefined.includes(et) || repeatableEvents.has(et)
  );
  source.querySelector(".events-selector").style.display =
    availableEvents.length === 0 ? "none" : "flex";
  availableEvents.forEach((eventType) =>
    eventChoiceSelect.appendChild(
      new Option(translate(eventTypesTranslateKey[eventType]), eventType)
    )
  );
}

function addSourcesToSource(source, sources) {
  const sourcesListDiv = source.querySelector(".sources-list");
  sourcesListDiv.innerHTML = "";
  if (sources && sources.length > 0) {
    sources.forEach((sourceText) =>
      sourcesListDiv.appendChild(createSourceElement(sourceText))
    );
  }
}

detailsModal
  .querySelector(".add-source-button")
  .addEventListener("click", () => {
    detailsModal
      .querySelector(".sources-list")
      .appendChild(createSourceElement());
  });

function addEventBoutonFunction(source) {
  const eventChoiceSelect = source.querySelector(".event-choice");
  const selectedOption = eventChoiceSelect.selectedOptions[0];
  if (!selectedOption) return;
  const eventType = selectedOption.value;
  const eventsDiv = source.querySelector(".events");
  const existingEventsOfType = Array.from(eventsDiv.children).filter((el) =>
    el.id.startsWith(`${eventType}-`)
  );
  const newEventElement = createEventElement(
    eventType,
    null,
    existingEventsOfType.length
  );
  const newEventOrder = eventOrder[eventType];
  const nextEvent = Array.from(eventsDiv.children).find(
    (el) => eventOrder[el.id.split("-")[0]] > newEventOrder
  );
  eventsDiv.insertBefore(newEventElement, nextEvent);
  if (!repeatableEvents.has(eventType)) {
    selectedOption.remove();
  }
  source.querySelector(".events-selector").style.display =
    eventChoiceSelect.children.length === 0 ? "none" : "flex";
}

sidePanel
  .querySelector(".event-add")
  .addEventListener("click", () => addEventBoutonFunction(sidePanel));

detailsModal
  .querySelector(".event-add")
  .addEventListener("click", () => addEventBoutonFunction(detailsModal));
