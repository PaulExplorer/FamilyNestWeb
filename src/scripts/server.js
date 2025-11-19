let endpoint = "";
let is_local_editable = true;

function initConnection(endpoint_first) {
  endpoint = endpoint_first;
  fetch(endpoint, {
    method: "GET",
    headers: {
      "Content-Type": "application/json",
      ...additionalHeaders,
    },
  })
    .then(async (response) => {
      if (!response.ok) {
        const errorData = await response.json().catch(() => null); // Gracefully handle non-JSON error responses
        const errorMessage =
          errorData?.error || `HTTP error! status: ${response.status}`;
        throw new Error(errorMessage);
      }
      return response.json();
    })
    .then((data) => window.wasmBindings.init_connection(data))
    .catch((error) => console.error("Error:", error.message));
}

window.getData = () => {
  fetch(endpoint + "/data", {
    method: "GET",
    headers: {
      "Content-Type": "application/json",
      ...additionalHeaders,
    },
  })
    .then(async (response) => {
      if (!response.ok) {
        const errorData = await response.json();
        throw new Error(
          errorData.error || `HTTP error! status: ${response.status}`
        );
      }
      return response.json();
    })
    .then((data) => window.wasmBindings.represent_data(data["data"]))
    .catch((error) => console.error("Error fetching data:", error.message));
};

window.batchUpdatePersons = (personsToAdd, personsToModify, idsToDelete) => {
  fetch(endpoint + "/persons/batch", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...additionalHeaders,
    },
    body: JSON.stringify({
      add: personsToAdd,
      modify: personsToModify,
      delete: idsToDelete,
    }),
  })
    .then(async (response) => {
      if (!response.ok) {
        const errorData = await response.json();
        throw new Error(
          errorData.error || `HTTP error! status: ${response.status}`
        );
      }
      return response.json();
    })
    .then((data) => {
      console.debug("Batch update successful:", data);
    })
    .catch((error) => {
      console.error("Error during batch update:", error.message);
      const errorModal = document.getElementById("error-modal");
      const errorMessageText = document.getElementById("error-message-text");
      const errorRefreshButton = document.getElementById(
        "error-refresh-button"
      );

      errorMessageText.textContent = error.message;
      errorModal.classList.add("visible");
      errorRefreshButton.onclick = () => window.location.reload();
    });
};

window.getNewID = () => {
  return fetch(endpoint + "/id/new", {
    method: "GET",
    headers: {
      "Content-Type": "application/json",
      ...additionalHeaders,
    },
  })
    .then(async (response) => {
      if (!response.ok) {
        const errorData = await response.json();
        throw new Error(
          errorData.error || `HTTP error! status: ${response.status}`
        );
      }
      return response.json();
    })
    .then((data) => data["id"])
    .catch((error) => console.error("Can't get new ID:", error.message));
};

window.disableEdition = () => {
  is_local_editable = false;

  const elementsToDisable = document.querySelectorAll(
    "input.is-edit, textarea.is-edit, button.is-edit, select.is-edit, .is-edit input, .is-edit textarea, .is-edit select"
  );

  elementsToDisable.forEach((el) => {
    el.disabled = true;
    el.setAttribute("contenteditable", "false");
  });
};
