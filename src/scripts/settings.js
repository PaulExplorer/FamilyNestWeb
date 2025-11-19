function initSettings() {
  const { get_settings, set_settings, reset_settings } = window.wasmBindings;

  const settingsButton = document.getElementById("settings-btn");
  const modalOverlay = document.getElementById("settings-modal-overlay");
  const closeButton = document.getElementById("close-modal-btn");
  const resetButton = document.getElementById("reset-settings-btn");
  const saveButton = document.getElementById("save-settings-btn");

  const settingsMap = {
    lang: "language-selector",
    render: {
      node: {
        width: "node-width",
        height: "node-height",
        width_distance: "node-width-distance",
        height_distance: "node-height-distance",
      },
      color: {
        background_color: "background-color",
        female_color: "female-color",
        male_color: "male-color",
        neutral_color: "neutral-color",
        edge_color: "edge-color",
        edge_color_fill: "edge-color-fill",
        text_color: "text-color",
      },
    },
  };

  const openModal = () => {
    const currentSettings = get_settings();
    populateForm(currentSettings);
    modalOverlay.classList.add("visible");
  };

  const closeModal = () => {
    modalOverlay.classList.remove("visible");
  };

  const populateForm = (settings) => {
    function traverseSettings(config, path) {
      for (const key in path) {
        if (typeof path[key] === "object") {
          traverseSettings(config[key], path[key]);
        } else {
          const elementId = path[key];
          const element = document.getElementById(elementId);
          if (element) {
            if (element.type === "number") {
              element.value = Math.round(config[key] * 100) / 100;
            } else {
              element.value = config[key];
            }
          } else {
            console.warn(
              `Element with ID '${elementId}' not found for setting '${key}'.`
            );
          }
        }
      }
    }
    traverseSettings(settings, settingsMap);
  };

  const getSettingsFromForm = () => {
    const newSettings = {};

    function traverseMap(path, targetObj) {
      for (const key in path) {
        if (typeof path[key] === "object") {
          targetObj[key] = {};
          traverseMap(path[key], targetObj[key]);
        } else {
          const elementId = path[key];
          const element = document.getElementById(elementId);
          if (element) {
            targetObj[key] =
              element.type === "number"
                ? parseFloat(element.value)
                : element.value;
          }
        }
      }
    }

    traverseMap(settingsMap, newSettings);
    return newSettings;
  };

  const handleSave = (event) => {
    event.preventDefault();
    const newSettings = getSettingsFromForm();

    set_settings(newSettings);

    closeModal();
  };

  const handleReset = (event) => {
    event.preventDefault();
    reset_settings();
    const defaultSettings = get_settings();
    populateForm(defaultSettings);
  };

  settingsButton.addEventListener("click", openModal);
  closeButton.addEventListener("click", closeModal);
  saveButton.addEventListener("click", handleSave);
  resetButton.addEventListener("click", handleReset);

  modalOverlay.addEventListener("click", (event) => {
    if (event.target === modalOverlay) {
      closeModal();
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && modalOverlay.classList.contains("visible")) {
      closeModal();
    }
  });
}
