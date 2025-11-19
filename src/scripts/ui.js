// ui.js Global variables for UI state
var personAdd;
let currentPerson = null;
let currentParentIndex = null; // To know which parent is being modified (0 or 1)

// DOM element selection
const sidePanel = document.getElementById("side-panel");
const closeButton = document.getElementById("close-button");
const detailsModal = document.getElementById("details-modal");
const detailsCloseButton = document.getElementById("details-close-button");
const openDetailsModalButton = document.getElementById(
  "open-details-modal-button"
);
const linkExistingModal = document.getElementById("link-existing-modal");
const linkExistingButton = detailsModal.querySelector(".link-existing-button");
const linkExistingCloseButton = document.getElementById(
  "link-existing-close-button"
);
const linkSearchBar = document.getElementById("link-search-bar");
const uploadImageModal = document.getElementById("upload-image-modal");
const sidePanelUploadButton = document.getElementById(
  "side-panel-upload-button"
);
const detailsModalUploadButton = document.getElementById(
  "details-modal-upload-button"
);
const uploadImageCloseButton = document.getElementById(
  "upload-image-close-button"
);
const imageUrlInput = document.getElementById("image-url");
const applyUrlButton = document.getElementById("apply-url-button");
const uploadFileButton = document.getElementById("upload-file-button");
const uploadDocumentFileButton = document.getElementById(
  "upload-document-file-button"
);

// Reset image buttons
const sidePanelImageReset = document.getElementById("side-panel-image-reset");
const detailsModalImageReset = document.getElementById(
  "details-modal-image-reset"
);
const addDocumentModal = document.getElementById("add-document-modal");
const addDocumentButton = detailsModal.querySelector(".add-document-button");
const addDocumentCloseButton = document.getElementById(
  "add-document-close-button"
);
const applyDocumentButton = document.getElementById("apply-document-button");
const documentNameInput = document.getElementById("document-name-input");
const documentUrlInput = document.getElementById("document-url-input");

// Elements for the change parent modal
const changeParentModal = document.getElementById("change-parent-modal");
const changeParentCloseButton = document.getElementById(
  "change-parent-close-button"
);
const changeParentSearchBar = document.getElementById(
  "change-parent-search-bar"
);

// Elements for the all persons modal
const allPersonsModal = document.getElementById("all-persons-modal");
const openAllPersonsModalButton = document.getElementById("all-persons-btn");
const closeAllPersonsModalButton = document.getElementById(
  "close-all-persons-modal-btn"
);

// Handle closures
closeButton.addEventListener("click", () => {
  sidePanel.classList.remove("open");
});
function closeDetailsModal() {
  detailsModal.classList.remove("open");
  detailsModal.classList.remove("person-add");
  ["son", "daughter", "father", "mother", "spouse"].forEach((element) => {
    detailsModal.classList.remove(element);
  });
  detailsModal.querySelector(".events").innerHTML = ""; // This is avoid duplicate IDs
  linkExistingButton.style.display = "none";
}
detailsCloseButton.addEventListener("click", () => {
  closeDetailsModal();
});
linkExistingCloseButton.addEventListener("click", () => {
  linkExistingModal.classList.remove("open");
});
closeAllPersonsModalButton.addEventListener("click", () => {
  allPersonsModal.classList.remove("open");
});
addDocumentCloseButton.addEventListener("click", () => {
  addDocumentModal.classList.remove("open");
});
addDocumentModal.addEventListener("click", (e) => {
  if (e.target === addDocumentModal) addDocumentModal.classList.remove("open");
});
uploadImageModal.addEventListener("click", (e) => {
  if (e.target === uploadImageModal) uploadImageModal.classList.remove("open");
});
uploadImageCloseButton.addEventListener("click", () => {
  uploadImageModal.classList.remove("open");
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    if (uploadImageModal.classList.contains("open")) {
      uploadImageModal.classList.remove("open");
    } else if (addDocumentModal.classList.contains("open")) {
      addDocumentModal.classList.remove("open");
    } else if (linkExistingModal.classList.contains("open")) {
      linkExistingModal.classList.remove("open");
    } else if (changeParentModal.classList.contains("open")) {
      changeParentModal.classList.remove("open");
    } else if (detailsModal.classList.contains("open")) {
      closeDetailsModal();
    } else if (allPersonsModal.classList.contains("open")) {
      allPersonsModal.classList.remove("open");
    }
  }
});

detailsModal.addEventListener("click", (event) => {
  if (event.target === detailsModal) {
    closeDetailsModal();
  }
});
linkExistingModal.addEventListener("click", (event) => {
  if (event.target === linkExistingModal) {
    linkExistingModal.classList.remove("open");
  }
});

// handle open
const openUploadModal = () => {
  uploadImageModal.classList.add("open");
};

sidePanelUploadButton.addEventListener("click", openUploadModal);
detailsModalUploadButton.addEventListener("click", openUploadModal);

addDocumentButton.addEventListener("click", () => {
  addDocumentModal.classList.add("open");
});

applyDocumentButton.addEventListener("click", () => {
  const name = documentNameInput.value.trim();
  const url = documentUrlInput.value.trim();

  if (!name || !url || !currentPerson) return;
  const newDocument = {
    name,
    url,
  };
  if (!currentPerson.documents) {
    currentPerson.documents = [];
  }

  currentPerson.documents.push(newDocument);
  const documentsListDiv = detailsModal.querySelector(".documents-list");
  documentsListDiv.appendChild(createDocumentElement(newDocument));

  // Close and reset the modal
  addDocumentModal.classList.remove("open");
  documentNameInput.value = "";
  documentUrlInput.value = "";
});
applyUrlButton.addEventListener("click", () => {
  if (!currentPerson) return;
  const newUrl = imageUrlInput.value.trim();

  // Update the currentPerson object. An empty URL will be interpreted as null on the Rust side
  currentPerson.photo = newUrl === "" ? null : newUrl;

  // Update images in the UI
  const imageUrl = currentPerson.photo || "/static/images/default.png";
  sidePanel.querySelector("#side-panel-image img").src = imageUrl;
  detailsModal.querySelector("#details-modal-image img").src = imageUrl;

  // Close the modal and clear the field
  uploadImageModal.classList.remove("open");
  imageUrlInput.value = "";
});

/**
 * Handles file upload (image or document) to the server.
 * @param {string} type - The file type ('image' or 'document').
 * @param {HTMLInputElement} targetInput - The input element where to place the returned URL.
 */
async function handleFileUpload(type, targetInput) {
  // 1. Create a file input and click it
  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = type === "image" ? "image/*" : "*/*"; // Restrict file types
  fileInput.style.display = "none";
  fileInput.addEventListener("change", async (event) => {
    const file = event.target.files[0];
    if (!file) return;
    // 2. Prepare form data
    const formData = new FormData();
    // The key now corresponds to the type ('image' or 'document')
    formData.append(type, file);
    // 3. Send the file to the server. Ensure the 'endpoint' variable is defined in your code
    const uploadUrl = `${endpoint}/upload/${type}`;
    try {
      const response = await fetch(uploadUrl, {
        method: "POST",
        body: formData,
        headers: {
          ...additionalHeaders,
        },
      });
      if (!response.ok) {
        const errorData = await response.json();
        throw new Error(
          `Server error: ${response.statusText} - ${errorData.error}`
        );
      }
      const result = await response.json();
      // 4. Update the input field with the returned file name
      if (result.url) {
        targetInput.value = result.url;
        if (type === "document") {
          documentNameInput.value = file.name;
        }
      }
    } catch (error) {
      console.error(`Error during file upload:`, error);
      alert(`File upload failed. See console for more details.`);
    }
  });
  fileInput.click();
}

const resetImage = () => {
  if (!currentPerson) return;
  // Update the currentPerson object
  currentPerson.photo = null;
  // Update images in the UI
  const imageUrl = "/static/images/default.png";
  sidePanel.querySelector("#side-panel-image img").src = imageUrl;
  detailsModal.querySelector("#details-modal-image img").src = imageUrl;
};

sidePanelImageReset.addEventListener("click", resetImage);
detailsModalImageReset.addEventListener("click", resetImage);

// Panel display logic
function personClick(element) {
  if (
    sidePanel.classList.contains("open") &&
    currentPerson.id == element.parentNode.dataset.id
  ) {
    if (currentPerson) {
      openDetailsModal(currentPerson);
      detailsModal.querySelector("#details-modal-scrolable").scrollTop = 0;
      sidePanel.classList.remove("open");
    }
    return;
  }
  let person = window.wasmBindings.get_person(element.parentNode.dataset.id);
  if (person) {
    sidePanel.querySelector(".fullname").textContent = fullName(person);
    if (person["photo"]) {
      sidePanel.querySelector("#side-panel-image img").src = person["photo"];
    } else {
      sidePanel.querySelector("#side-panel-image img").src =
        "/static/images/default.png";
    }
    sidePanel.querySelector("#side-panel-scrolable").scrollTop = 0;
    currentPerson = person;

    // Fill in the fields
    sidePanel.querySelector(".first-name").value = person["firstname"];
    sidePanel.querySelector(".nickname").value = person["nickname"];
    sidePanel.querySelector(".last-name").value = person["lastname"];
    sidePanel.querySelector(".sex").value = person["gender"];
    sidePanel.querySelector(".country").value = person["country"];
    sidePanel.querySelector(".jobs").value = person["job"];
    addEventToSource(sidePanel, person["events"]);
    sidePanel.classList.add("open");
  }
}
function openAddPanel() {
  currentPerson = personAdd[2];
  openDetailsModal(currentPerson);
  detailsModal.querySelector("#details-modal-scrolable").scrollTop = 0;
  detailsModal.classList.add("person-add");
  detailsModal.classList.add(personAdd[1]);
  detailsModal.querySelector(".fullname").textContent = "Add a person";
  sidePanel.classList.remove("open");

  // Show the "Link" button only for relevant relationships
  const relation = personAdd[1];
  if (relation === "father" || relation === "mother" || relation === "spouse") {
    linkExistingButton.style.display = "block";
  } else {
    linkExistingButton.style.display = "none";
  }
}

linkExistingButton.addEventListener("click", () => {
  linkExistingModal.classList.add("open");
  linkSearchBar.value = "";
  linkSearchBar.focus();
  document.getElementById("link-results").innerHTML = "";
});

linkSearchBar.addEventListener("input", () => {
  const query = linkSearchBar.value;
  const resultsContainer = document.getElementById("link-results");
  resultsContainer.innerHTML = "";
  if (query.length < 1) {
    return;
  }
  const results = window.wasmBindings.search_persons(query);
  results.forEach((result) => {
    const [fullname, life_span, id] = result;
    const resultItem = document.createElement("div");
    resultItem.classList.add("result-item");
    resultItem.textContent = `${fullname} ${life_span ? `(${life_span})` : ""}`;
    resultItem.addEventListener("click", () => {
      let [origin_person_id, relation] = personAdd;
      if (relation === "father" || relation === "mother") {
        relation = "parent";
      }
      window.wasmBindings.link_existing_person(origin_person_id, relation, id);
      closeDetailsModal();
      linkExistingModal.classList.remove("open");
    });
    resultsContainer.appendChild(resultItem);
  });
});

function createDocumentElement(edocument) {
  const docItem = document.createElement("div");
  docItem.classList.add("document-item");
  const docLink = document.createElement("a");
  docLink.href = edocument.url;
  docLink.textContent = edocument.name;
  docLink.target = "_blank"; // Opens the link in a new tab
  docLink.rel = "noopener noreferrer"; // Security
  docItem.appendChild(docLink);
  if (is_local_editable) {
    const deleteButton = document.createElement("button");
    deleteButton.classList.add("delete-document-button");
    const deleteIcon = document.createElement("img");
    deleteIcon.src =
      "/static/images/icons/delete_24dp_FFF_FILL0_wght400_GRAD0_opsz24.svg";
    deleteButton.appendChild(deleteIcon);
    deleteButton.addEventListener("click", () => {
      if (!currentPerson || !currentPerson.documents) return;
      currentPerson.documents = currentPerson.documents.filter(
        (doc) => doc.url !== edocument.url || doc.name !== edocument.name
      );
      docItem.remove();
    });
    docItem.appendChild(deleteButton);
  }
  return docItem;
}

function addDocumentsToContainer(container, documents) {
  const documentsListDiv = container.querySelector(".documents-list");
  documentsListDiv.innerHTML = "";
  if (documents && documents.length > 0) {
    documents.forEach((doc) =>
      documentsListDiv.appendChild(createDocumentElement(doc))
    );
  }
}

function openDetailsModal(person) {
  if (!person) return;
  detailsModal.querySelector(".fullname").textContent = fullName(person);
  if (person["photo"]) {
    detailsModal.querySelector("#details-modal-image img").src =
      person["photo"];
  } else {
    detailsModal.querySelector("#details-modal-image img").src =
      "/static/images/default.png";
  }
  sidePanel.classList.remove("open");
  sidePanel.querySelector(".events").innerHTML = ""; // This is to avoid duplicate IDs

  detailsModal.querySelector(".first-name").value = person["firstname"];
  detailsModal.querySelector(".nickname").value = person["nickname"];
  detailsModal.querySelector(".last-name").value = person["lastname"];
  detailsModal.querySelector(".sex").value = person["gender"];
  detailsModal.querySelector(".country").value = person["country"];
  detailsModal.querySelector(".jobs").value = person["job"];
  detailsModal.querySelector(".notes").value = person["notes"];

  addEventToSource(detailsModal, person["events"]);
  addSourcesToSource(detailsModal, person["sources"]);
  addDocumentsToContainer(detailsModal, person["documents"]);
  updateParentsInDetailsModal();
  updateSpousesInDetailsModal();

  // Attach event listeners for parent buttons
  attachParentButtonListeners();
  detailsModal.classList.add("open");
}
openDetailsModalButton.addEventListener("click", () => {
  if (currentPerson) {
    openDetailsModal(currentPerson);
    detailsModal.querySelector("#details-modal-scrolable").scrollTop = 0;
    sidePanel.classList.remove("open");
  }
});

uploadFileButton.addEventListener("click", () => {
  handleFileUpload("image", imageUrlInput);
});

uploadDocumentFileButton.addEventListener("click", () => {
  handleFileUpload("document", documentUrlInput);
});

// --- Logic for changing/deleting parents ---
changeParentCloseButton.addEventListener("click", () => {
  changeParentModal.classList.remove("open");
});
changeParentModal.addEventListener("click", (e) => {
  if (e.target === changeParentModal) {
    changeParentModal.classList.remove("open");
  }
});

function attachParentButtonListeners() {
  detailsModal.querySelectorAll(".change-parent").forEach((button) => {
    // Remove the old listener to avoid duplicates
    button.replaceWith(button.cloneNode(true));
  });
  detailsModal.querySelectorAll(".delete-parent").forEach((button) => {
    button.replaceWith(button.cloneNode(true));
  });
  detailsModal.querySelectorAll(".change-parent").forEach((button) => {
    button.addEventListener("click", handleChangeParent);
  });
  detailsModal.querySelectorAll(".delete-parent").forEach((button) => {
    button.addEventListener("click", handleDeleteParent);
  });
}
function handleChangeParent(event) {
  const parentDiv = event.target.closest(".parent");
  currentParentIndex = parseInt(parentDiv.dataset.parentIndex, 10);
  changeParentModal.classList.add("open");
  changeParentSearchBar.value = "";
  changeParentSearchBar.focus();
  document.getElementById("change-parent-results").innerHTML = "";
}
function handleDeleteParent(event) {
  if (!currentPerson) return;
  const parentDiv = event.target.closest(".parent");
  const parentIndex = parseInt(parentDiv.dataset.parentIndex, 10);
  currentPerson.parents.splice(parentIndex, 1);
  updateParentsInDetailsModal();
}

changeParentSearchBar.addEventListener("input", () => {
  const query = changeParentSearchBar.value;
  const resultsContainer = document.getElementById("change-parent-results");
  resultsContainer.innerHTML = "";
  if (query.length < 1) {
    return;
  }

  const results = window.wasmBindings.search_persons(query);
  results.forEach((result) => {
    const [fullname, life_span, id] = result;

    const resultItem = document.createElement("div");
    resultItem.classList.add("result-item");
    resultItem.textContent = `${fullname} ${life_span ? `(${life_span})` : ""}`;

    resultItem.addEventListener("click", () => {
      const newParent = window.wasmBindings.get_person(id);
      if (!newParent || !currentPerson) return;

      if (currentPerson.parents.length < 2) {
        if (newParent.gender === "F") {
          currentPerson.parents.unshift(newParent.id);
        } else {
          currentPerson.parents.push(newParent.id);
        }
      } else {
        currentPerson.parents[currentParentIndex] = newParent.id;
      }

      const personGroupTree = document.getElementById(
        "person-" + currentPerson.id
      );

      if (personGroupTree) {
        setRecenterOn(personGroupTree);
      }

      updateParentsInDetailsModal();
      changeParentModal.classList.remove("open");
    });

    resultsContainer.appendChild(resultItem);
  });
});
function updateParentsInDetailsModal() {
  detailsModal.querySelectorAll(".parent").forEach((element, index) => {
    const parentId = currentPerson.parents[index];
    if (parentId) {
      element.dataset.id = parentId;
      element.querySelector(".parent-fullname").textContent = fullName(
        window.wasmBindings.get_person(parentId)
      );
    } else {
      element.dataset.id = "";
      element.querySelector(".parent-fullname").textContent = translate(
        "PERSON.RELATIONSHIP.NOTHING"
      );
    }
  });
}
function updateSpousesInDetailsModal() {
  const detailsSpousesSection = detailsModal.querySelector("#details-spouses");
  const spousesContainer = detailsModal.querySelector("#spouses");
  spousesContainer.innerHTML = ""; // Clear the current list

  if (
    !currentPerson ||
    !currentPerson.spouses ||
    currentPerson.spouses.length === 0
  ) {
    detailsSpousesSection.style.display = "none";
    return;
  }
  currentPerson.spouses.forEach((spouseId) => {
    const spousePerson = window.wasmBindings.get_person(spouseId);
    if (!spousePerson) return;

    detailsSpousesSection.style.display = "block";
    const spouseDiv = document.createElement("div");
    spouseDiv.classList.add("spouse");

    const spouseName = document.createElement("p");
    spouseName.classList.add("spouse-fullname");
    spouseName.textContent = fullName(spousePerson);
    spouseDiv.appendChild(spouseName);

    if (
      !window.wasmBindings.has_child_together(currentPerson.id, spouseId) &&
      is_local_editable
    ) {
      const revokeButton = document.createElement("button");
      revokeButton.classList.add("revoke-spouse");
      revokeButton.setAttribute("data-t", "FORM.DELETE");
      revokeButton.textContent = translate("FORM.DELETE"); // Ensure the text is displayed

      revokeButton.addEventListener("click", () => {
        currentPerson.spouses = currentPerson.spouses.filter(
          (id) => id !== spouseId
        );
        const personGroupTree = document.getElementById(
          "person-" + currentPerson.id
        );
        if (personGroupTree) {
          setRecenterOn(personGroupTree);
        }
        updateSpousesInDetailsModal();
      });

      spouseDiv.appendChild(revokeButton);
    }

    spousesContainer.appendChild(spouseDiv);
  });
}

// --- Logic for the all persons modal ---
allPersonsModal.addEventListener("click", (event) => {
  if (event.target === allPersonsModal) {
    allPersonsModal.classList.remove("open");
  }
});

let allPersonsGrid = null;
openAllPersonsModalButton.addEventListener("click", () => {
  allPersonsModal.classList.add("open");

  // Initialize or update the grid only if it doesn't exist or if the modal is reopened
  if (!allPersonsGrid) {
    allPersonsGrid = new gridjs.Grid({
      columns: [
        { id: "id", name: "ID", hidden: true },
        { id: "fullname", name: translate("PERSON.FULLNAME") },
        {
          id: "gender",
          name: translate("PERSON.SEX.SEX"),
          formatter: (cell) => (cell === "M" ? "♂" : "♀"),
        },
        { id: "life_span", name: translate("PERSON.LIFESPAN") },
        { id: "country", name: translate("PERSON.COUNTRY") },
        { id: "job", name: translate("PERSON.JOBS") },
      ],
      data: () => {
        return new Promise((resolve) => {
          const persons = window.wasmBindings.get_persons();
          resolve(persons);
        });
      },
      search: true,
      sort: true,
      resizable: true,
      pagination: {
        limit: 15,
      },
      style: {
        td: { "data-id": (row) => row.cells[0].data },
      },
    }).render(document.getElementById("all-persons-grid-wrapper"));
    allPersonsGrid.on("rowClick", (_, row) => {
      const personId = row.cells[0].data;
      currentPerson = window.wasmBindings.get_person(personId);
      openDetailsModal(currentPerson);
    });
  } else {
    allPersonsGrid
      .updateConfig({
        data: () => {
          return new Promise((resolve) => {
            const persons = window.wasmBindings.get_persons();
            resolve(persons);
          });
        },
      })
      .forceRender();
  }
});
