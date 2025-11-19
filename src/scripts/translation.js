window.currentTranslations = {};

window.translate = function (key, variables = {}) {
  const keys = key.split(".");
  let template = window.currentTranslations;
  for (const k of keys) {
    template = template?.[k];
  }

  if (!template || typeof template !== "string") {
    return key;
  }

  let translatedText = template.replace(
    /\{(\w+)\}/g,
    (placeholder, varName) => {
      return variables[varName] !== undefined
        ? variables[varName]
        : placeholder;
    }
  );

  return translatedText;
};

function updateDOMTranslations() {
  document.querySelectorAll("[data-t]").forEach((element) => {
    const key = element.getAttribute("data-t");
    if (key) {
      element.innerText = window.translate(key);
    }
  });

  document
    .querySelectorAll(
      "[data-t-placeholder], [data-t-alt], [data-t-aria-label], [data-t-title]"
    )
    .forEach((element) => {
      for (const attr in element.dataset) {
        if (attr.startsWith("t") && attr.length > 1) {
          let targetAttr = attr.substring(1).toLowerCase();
          if (targetAttr === "arialabel") {
            targetAttr = "aria-label";
          }

          const key = element.dataset[attr];

          if (key) {
            element.setAttribute(targetAttr, window.translate(key));
          }
        }
      }
    });
}

window.initTranslations = async function (lang) {
  try {
    const response = await fetch(`/static/locales/${lang}.json`);
    window.currentTranslations = await response.json();
    updateDOMTranslations();
  } catch (e) {
    console.error("Error occurred while changing the language", e);
  }
};

const availableLanguages = ["en", "fr", "de", "es", "it", "pl"];
const defaultLanguage = "en";

function getBestLanguage() {
  const savedLang = localStorage.getItem("user_language");
  if (savedLang && availableLanguages.includes(savedLang)) {
    return savedLang;
  }

  const urlParams = new URLSearchParams(window.location.search);
  const urlLang = urlParams.get("lang");
  if (urlLang && availableLanguages.includes(urlLang)) {
    return urlLang;
  }

  const browserLangs = navigator.languages || [navigator.language];
  for (const lang of browserLangs) {
    if (availableLanguages.includes(lang)) {
      return lang;
    }
    const baseLang = lang.split("-")[0];
    if (availableLanguages.includes(baseLang)) {
      return baseLang;
    }
  }

  return defaultLanguage;
}
