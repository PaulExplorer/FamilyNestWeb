function reconstructPersonFromSource(source) {
  if (!currentPerson) return;

  const reconstructedEvents = {};
  source.querySelectorAll(".events .event").forEach((eventEl) => {
    const [eventType, indexStr] = eventEl.id.split("-");
    const index = parseInt(indexStr, 10);
    const precision = eventEl.querySelector(".date-precision").value;
    const day = eventEl.querySelector(".day").value || "0";
    const month = eventEl.querySelector(".month").value || "0";
    const year = eventEl.querySelector(".year").value || "0";
    let place = eventEl.querySelector(".place").value;
    let name = eventEl.querySelector(".place-name").value;
    let latitude = eventEl.querySelector(".place-latitude").value;
    let longitude = eventEl.querySelector(".place-longitude").value;

    if (place.trim() === "") {
      name = "";
      latitude = "";
      longitude = "";
    }

    if (!reconstructedEvents[eventType]) reconstructedEvents[eventType] = [];
    reconstructedEvents[eventType][index] = {
      date: `${precision} ${year}-${month}-${day}`,
      place: {
        name: name,
        display_name: place,
        coord:
          latitude && longitude
            ? {
                latitude: parseFloat(latitude),
                longitude: parseFloat(longitude),
              }
            : null,
      },
      note: eventEl.querySelector(".note").value,
    };
  });

  const reconstructedSources = [];
  if (source.querySelector(".sources-list")) {
    source
      .querySelectorAll(".sources-list .source-input")
      .forEach((input) => reconstructedSources.push(input.value));
  }

  const reconstructedPerson = {
    id: currentPerson.id,
    firstname: source.querySelector(".first-name").value.trim(),
    lastname: source.querySelector(".last-name").value.toUpperCase().trim(),
    nickname: source.querySelector(".nickname").value.trim(),
    gender: source.querySelector(".sex").value,
    country: source.querySelector(".country").value.trim(),
    job: source.querySelector(".jobs").value.trim(),
    notes: source.querySelector(".notes")
      ? source.querySelector(".notes").value
      : currentPerson.notes,
    sources:
      reconstructedSources.length > 0
        ? reconstructedSources
        : currentPerson.sources,
    events: reconstructedEvents,
    parents: currentPerson.parents,
    spouses: currentPerson.spouses,
    photo: currentPerson.photo,
    documents: currentPerson.documents,
    version: currentPerson.version,
  };

  if (source.classList.contains("person-add")) {
    let relation = "";
    if (personAdd[1] == "son" || personAdd[1] == "daughter") relation = "child";
    else if (personAdd[1] == "father" || personAdd[1] == "mother")
      relation = "parent";
    else relation = "spouse";

    window.wasmBindings.add_person(
      personAdd[0],
      relation,
      reconstructedPerson,
      personAdd[3]
    );

    closeDetailsModal();
  } else {
    const personGroupTree = document.getElementById(
      "person-" + reconstructedPerson.id
    );
    if (personGroupTree) {
      personGroupTree.querySelector(".fullname").textContent = fullName(
        reconstructedPerson
      ).substring(0, 24);
      personGroupTree.querySelector(".life-span").textContent =
        lifeSpanStr(reconstructedPerson);
      personGroupTree.classList.remove("male", "female");
      if (reconstructedPerson.gender == "M")
        personGroupTree.classList.add("male");
      else if (reconstructedPerson.gender == "F")
        personGroupTree.classList.add("female");

      personGroupTree.querySelector("image").href.baseVal =
        reconstructedPerson.photo || "/static/images/default.png";
    }

    window.wasmBindings.update_person(reconstructedPerson);
  }
  source.classList.remove("open");
}

sidePanel
  .querySelector(".save-button")
  .addEventListener("click", () => reconstructPersonFromSource(sidePanel));
detailsModal
  .querySelector(".save-button")
  .addEventListener("click", () => reconstructPersonFromSource(detailsModal));
detailsModal
  .querySelector(".add-button")
  .addEventListener("click", () => reconstructPersonFromSource(detailsModal));
