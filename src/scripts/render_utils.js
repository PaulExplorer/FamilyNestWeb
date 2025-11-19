var panZoomTiger;
var conteneur;
var svg;
let viewBox;
var prevLocation;
const MAX_ZOOM_OUT = 16;
const MAX_ZOOM_IN = 0.5;

window.initializePanzoom = (svgContainerId) => {
  conteneur = document.getElementById(svgContainerId);
  if (!conteneur) {
    console.error(`Container with ID '${svgContainerId}' not found.`);
    return;
  }
  svg = conteneur.querySelector("svg");
  if (!svg) {
    console.error("SVG element not found inside the container.");
    return;
  }
  const initialViewBox = svg.getAttribute("viewBox").split(" ").map(Number);
  viewBox = {
    x: initialViewBox[0],
    y: initialViewBox[1],
    w: initialViewBox[2],
    h: initialViewBox[3],
  };
  const maxZoomWidth = initialViewBox[2] * MAX_ZOOM_OUT;
  const minZoomWidth = initialViewBox[2] * MAX_ZOOM_IN;
  let isPanning = false;
  let startPoint = { x: 0, y: 0 };
  let pinchStartDistance = 0;

  const updateSvgViewBox = () => {
    svg.setAttribute(
      "viewBox",
      `${viewBox.x} ${viewBox.y} ${viewBox.w} ${viewBox.h}`
    );
  };

  /**
   * Gets the coordinates of a mouse or single-touch event.
   * @param {MouseEvent|TouchEvent} e The event.
   * @returns {{x: number, y: number}} The pointer coordinates.
   */
  const getEventPoint = (e) => {
    if (e.touches) {
      return { x: e.touches[0].clientX, y: e.touches[0].clientY };
    }
    return { x: e.clientX, y: e.clientY };
  };

  /**
   * Calculates the distance between two touch points.
   * @param {TouchList} touches The list of touch points.
   * @returns {number} The distance.
   */
  const getTouchDistance = (touches) => {
    const dx = touches[0].clientX - touches[1].clientX;
    const dy = touches[0].clientY - touches[1].clientY;
    return Math.sqrt(dx * dx + dy * dy);
  };

  /**
   * Calculates the midpoint between two touch points.
   * @param {TouchList} touches The list of touch points.
   * @returns {{x: number, y: number}} The midpoint.
   */
  const getTouchCenter = (touches) => {
    return {
      x: (touches[0].clientX + touches[1].clientX) / 2,
      y: (touches[0].clientY + touches[1].clientY) / 2,
    };
  };

  /**
   * Generic function to apply zoom centered on a point.
   * @param {number} delta The zoom factor.
   * @param {{x: number, y: number}} point The point on which to center the zoom.
   */
  const zoomAtPoint = (delta, point) => {
    const { width, height, left, top } = conteneur.getBoundingClientRect();
    const svgPoint = {
      x: viewBox.x + ((point.x - left) * viewBox.w) / width,
      y: viewBox.y + ((point.y - top) * viewBox.h) / height,
    };
    const newW = viewBox.w * delta;
    const newH = viewBox.h * delta;
    // Limit zoom
    if (newW < minZoomWidth || newW > maxZoomWidth) {
      return;
    }
    // Apply zoom
    viewBox.w = newW;
    viewBox.h = newH;
    // Recenter the viewBox so the point under the cursor/finger stays fixed
    viewBox.x = svgPoint.x - ((point.x - left) * newW) / width;
    viewBox.y = svgPoint.y - ((point.y - top) * newH) / height;
    updateSvgViewBox();
  };

  /**
   * Handles the start of an interaction (mousedown or touchstart).
   */
  const onPointerDown = (e) => {
    if (e.touches && e.touches.length === 2) {
      isPanning = false;
      pinchStartDistance = getTouchDistance(e.touches);
    } else {
      isPanning = true;
      startPoint = getEventPoint(e);
    }
  };

  /**
   * Handles pointer movement (mousemove or touchmove).
   */
  const onPointerMove = (e) => {
    e.preventDefault();
    if (e.touches && e.touches.length === 2) {
      // Handle pinch zoom
      const newDistance = getTouchDistance(e.touches);
      const touchCenter = getTouchCenter(e.touches);
      const delta = pinchStartDistance / newDistance;
      zoomAtPoint(delta, touchCenter);
      pinchStartDistance = newDistance;
    } else if (isPanning) {
      const endPoint = getEventPoint(e);
      const dx = startPoint.x - endPoint.x;
      const dy = startPoint.y - endPoint.y;
      const { width } = conteneur.getBoundingClientRect();
      const ratio = viewBox.w / width;
      viewBox.x += dx * ratio;
      viewBox.y += dy * ratio;
      updateSvgViewBox();
      startPoint = endPoint;
    }
  };

  /**
   * Handles the end of an interaction (mouseup, mouseleave, touchend, touchcancel).
   */
  const onPointerUp = (e) => {
    isPanning = false;
    pinchStartDistance = 0;
  };

  /**
   * Handles mouse wheel zoom.
   */
  const onWheel = (e) => {
    e.preventDefault();
    const zoomIntensity = 0.1;
    const delta = e.deltaY < 0 ? 1 - zoomIntensity : 1 + zoomIntensity;
    const mousePoint = { x: e.clientX, y: e.clientY };
    zoomAtPoint(delta, mousePoint);
  };

  // Mouse events
  conteneur.addEventListener("mousedown", onPointerDown);
  conteneur.addEventListener("mousemove", onPointerMove);
  conteneur.addEventListener("mouseup", onPointerUp);
  conteneur.addEventListener("mouseleave", onPointerUp);
  conteneur.addEventListener("wheel", onWheel);

  // Touch events
  // { passive: false } is crucial to be able to call e.preventDefault()
  conteneur.addEventListener("touchstart", onPointerDown, { passive: false });
  conteneur.addEventListener("touchmove", onPointerMove, { passive: false });
  conteneur.addEventListener("touchend", onPointerUp);
  conteneur.addEventListener("touchcancel", onPointerUp);

  // Apply initial viewBox
  updateSvgViewBox();

  const zoomInButton = document.getElementById("zoom-in-button");
  const zoomOutButton = document.getElementById("zoom-out-button");

  const onZoomButtonClick = (zoomFactor) => {
    const { width, height, left, top } = conteneur.getBoundingClientRect();
    const centerPoint = {
      x: left + width / 2,
      y: top + height / 2,
    };
    zoomAtPoint(zoomFactor, centerPoint);
  };

  if (zoomInButton) {
    zoomInButton.addEventListener("click", () => onZoomButtonClick(0.8)); // Zoom in
  }
  if (zoomOutButton) {
    zoomOutButton.addEventListener("click", () => onZoomButtonClick(1.25)); // Zoom out
  }

  prevLocation = {
    x: viewBox.x + viewBox.w / 2,
    y: viewBox.y + viewBox.h / 2,
  };

  // Handle window resize
  const onResize = () => {
    const { width, height } = conteneur.getBoundingClientRect();
    if (width === 0 || height === 0) return;

    const newAspectRatio = width / height;
    const oldAspectRatio = viewBox.w / viewBox.h;

    const centerX = viewBox.x + viewBox.w / 2;
    const centerY = viewBox.y + viewBox.h / 2;

    if (newAspectRatio > oldAspectRatio) {
      viewBox.w = viewBox.h * newAspectRatio;
    } else {
      viewBox.h = viewBox.w / newAspectRatio;
    }
    viewBox.x = centerX - viewBox.w / 2;
    viewBox.y = centerY - viewBox.h / 2;
    updateSvgViewBox();
  };
  window.addEventListener("resize", onResize);
};

window.attachSvgEventListeners = () => {
  const personElements = svg.querySelectorAll(".person");
  personElements.forEach((element) => {
    let reduce_icon = element.querySelector(".reduce-icon");
    let add_icon = element.querySelector(".add_icon");
    let cancel_icon = element.querySelector(".cancel_icon");
    if (reduce_icon) {
      reduce_icon.addEventListener("click", () => selectPerson(element));
    }
    if (add_icon) {
      add_icon.addEventListener("click", () => addPersonInterface(element));
    }
    if (cancel_icon) {
      cancel_icon.addEventListener("click", () => cancelAddPerson(element));
    }
  });
};

function setRecenterOn(element) {
  const reel_x = parseInt(element.dataset.x);
  const reel_y = parseInt(element.dataset.y);
  prevLocation = {
    x: reel_x,
    y: reel_y,
  };
}

/// Element is an element in svg, a group
function selectPerson(element) {
  setRecenterOn(element);
  window.wasmBindings.select_person(
    element.dataset.id,
    element.dataset.mainspouse
  );
}

function addPersonInterface(element) {
  setRecenterOn(element);
  personAdd = [null, null, null, element.dataset.mainspouse];
  window.wasmBindings.add_person_interface(element.dataset.id);
}

const relationsTypeByID = {
  "-100": "mother",
  "-101": "father",
  "-102": "son",
  "-103": "daughter",
  "-104": "spouse",
};

async function addPerson(element, origin_person) {
  let relation = relationsTypeByID[element.dataset.id];
  let new_person = await window.wasmBindings.get_new_person(
    origin_person,
    relation
  );
  setRecenterOn(element);
  personAdd = [origin_person, relation, new_person, personAdd[3]];
  openAddPanel();
}

function cancelAddPerson(element) {
  selectPerson(element);
  personAdd = [null, null, null, null];
}

function displayPerson(id) {
  prevLocation = {
    x: viewBox.x + viewBox.w / 2,
    y: viewBox.y + viewBox.h / 2,
  };
  window.wasmBindings.select_person(id, null);
}

window.recenterOn = (personId) => {
  const element = svg.querySelector(`#person-${personId}`);
  const reel_x = parseInt(element.dataset.x);
  const reel_y = parseInt(element.dataset.y);
  const dx = reel_x - prevLocation.x;
  const dy = reel_y - prevLocation.y;
  viewBox.x += dx;
  viewBox.y += dy;
  svg.setAttribute(
    "viewBox",
    `${viewBox.x} ${viewBox.y} ${viewBox.w} ${viewBox.h}`
  );
};

const searchBar = document.getElementById("search-bar");
const searchResults = document.getElementById("results");

searchBar.addEventListener("input", function () {
  let results = window.wasmBindings.search_persons(searchBar.value); // (fullname, date, id)
  searchResults.innerHTML = "";
  results.forEach((result) => {
    const resultItem = document.createElement("div");
    resultItem.classList.add("result-item");
    resultItem.dataset.id = result[2];
    const nameSpan = document.createElement("span");
    nameSpan.classList.add("result-name");
    nameSpan.textContent = result[0];
    resultItem.appendChild(nameSpan);
    if (result[1]) {
      const datesSpan = document.createElement("span");
      datesSpan.classList.add("result-dates");
      datesSpan.textContent = `(${result[1]})`;
      resultItem.appendChild(datesSpan);
    }
    resultItem.addEventListener("click", () => {
      displayPerson(result[2]);
      searchResults.innerHTML = ""; // Clear results after selection
      searchBar.value = ""; // Clear search bar
    });
    searchResults.appendChild(resultItem);
  });
});
