const deleteConfirmModal = document.getElementById("delete-confirm-modal");
const deletePersonButton = document.getElementById("delete-person-button");
const cancelDeleteButton = document.getElementById("cancel-delete-button");
const confirmDeleteButton = document.getElementById("confirm-delete-button");
const deletePersonQuestion = document.querySelector(".delete-question");
const notRemovableMessage = document.querySelector(".not-removable-message");

deletePersonButton.addEventListener("click", () => {
  if (currentPerson) {
    prevLocation = {
      x: viewBox.x + viewBox.w / 2,
      y: viewBox.y + viewBox.h / 2,
    };
    const personName = fullName(currentPerson);
    deleteConfirmModal.classList.remove("not-removable");
    if (window.wasmBindings.is_removable(currentPerson.id)) {
      deletePersonQuestion.textContent = translate(
        "FORM.DELETE_MODAL.CONFIRM_DELETE",
        { fullname: personName }
      );
      cancelDeleteButton.textContent = translate("FORM.CANCEL");
    } else {
      deleteConfirmModal.classList.add("not-removable");
      notRemovableMessage.textContent = translate(
        "FORM.DELETE_MODAL.CANT_DELETE",
        { fullname: personName }
      );
      cancelDeleteButton.textContent = translate("FORM.OK");
    }
    deleteConfirmModal.classList.add("open");
  }
});

cancelDeleteButton.addEventListener("click", () => {
  deleteConfirmModal.classList.remove("open");
});

deleteConfirmModal.addEventListener("click", (e) => {
  if (e.target === deleteConfirmModal) {
    deleteConfirmModal.classList.remove("open");
  }
});

confirmDeleteButton.addEventListener("click", () => {
  if (currentPerson) {
    window.wasmBindings.delete_person(currentPerson.id);
    deleteConfirmModal.classList.remove("open");
    sidePanel.classList.remove("open");
    currentPerson = null;
  }
});
