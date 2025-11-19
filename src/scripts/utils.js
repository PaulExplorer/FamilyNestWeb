/**
 * Generates the full name of a person.
 * @param {object} person - The person object.
 * @returns {string} The full name.
 */
function fullName(person) {
  const lastname =
    person.lastname && person.lastname.length > 0 ? person.lastname : "UNKNOWN";
  const nicknamePart =
    person.nickname && person.nickname.length > 0
      ? `(${person.nickname}) `
      : "";
  return `${person.firstname} ${nicknamePart}${lastname}`;
}

/**
 * Generates a string representing the lifespan of a person.
 * @param {object} person - The person object.
 * @returns {string} The lifespan string (e.g., "ca 1900 - 1980").
 */
function lifeSpanStr(person) {
  const datePrecisionMapping = {
    "Nor.": "Exact",
    "Ab.": "About",
    "Bef.": "Before",
    "Aft.": "After",
  };

  const precisionPrefixes = {
    About: "ca ",
    After: "> ",
    Before: "< ",
    Exact: "",
  };

  const getEventDate = (eventList) => {
    if (!eventList || eventList.length === 0) {
      return { year: 0, precision: "Exact" };
    }
    const dateStr = eventList[0].date;
    const parts = dateStr.split(" ");
    const precisionAbbr = parts[0];
    const year = parseInt(parts[1].split("-")[0], 10);

    return {
      year: year || 0,
      precision: datePrecisionMapping[precisionAbbr] || "Exact",
    };
  };

  const birth = getEventDate(person.events.birth);
  const death = getEventDate(person.events.death);

  const birthStr =
    birth.year !== 0
      ? `${precisionPrefixes[birth.precision] || ""}${birth.year} `
      : "";
  const deathStr =
    death.year !== 0
      ? ` ${precisionPrefixes[death.precision] || ""}${death.year}`
      : "";

  return birthStr || deathStr
    ? `${birthStr.trim()} - ${deathStr.trim()}`.trim()
    : "";
}

// Global constants for events
const eventTypesTranslateKey = {
  birth: "PERSON.EVENT.BIRTH",
  baptism: "PERSON.EVENT.BAPTISM",
  marriage: "PERSON.EVENT.MARRIAGE",
  divorce: "PERSON.EVENT.DIVORCE",
  death: "PERSON.EVENT.DEATH",
  funeral: "PERSON.EVENT.FUNERAL",

  civil_baptism: "PERSON.EVENT.CIVIL_BAPTISM",
  census: "PERSON.EVENT.CENSUS",
  education: "PERSON.EVENT.EDUCATION",
  graduation: "PERSON.EVENT.GRADUATION",
  communion: "PERSON.EVENT.COMMUNION",
  confirmation: "PERSON.EVENT.CONFIRMATION",
  military_service: "PERSON.EVENT.MILITARY_SERVICE",
  adoption: "PERSON.EVENT.ADOPTION",
  pacs: "PERSON.EVENT.PACS",
  separation: "PERSON.EVENT.SEPARATION",
  emigration: "PERSON.EVENT.EMIGRATION",
  immigration: "PERSON.EVENT.IMMIGRATION",
  naturalization: "PERSON.EVENT.NATURALIZATION",
  job: "PERSON.EVENT.JOB",
  residence: "PERSON.EVENT.RESIDENCE",
  retirement: "PERSON.EVENT.RETIREMENT",
  decoration: "PERSON.EVENT.DECORATION",
  will: "PERSON.EVENT.WILL",
  burial: "PERSON.EVENT.BURIAL",
  relationship: "PERSON.EVENT.RELATIONSHIP",
  other: "PERSON.EVENT.OTHER",
};

const eventOrder = {
  birth: 0,
  baptism: 1,
  civil_baptism: 1,
  education: 1,
  graduation: 1,
  communion: 1,
  confirmation: 1,
  adoption: 2,
  marriage: 2,
  divorce: 2,
  residence: 2,
  job: 2,
  pacs: 2,
  separation: 2,
  military_service: 2,
  decoration: 2,
  emigration: 2,
  immigration: 2,
  census: 2,
  naturalization: 2,
  retirement: 2,
  will: 2,
  death: 3,
  burial: 4,
  funeral: 5,
  relationship: 2,
  other: 2,
};

const datePrecisionsTranslateKey = {
  "Nor.": "DATE.PRECISION.EXACT",
  "Ab.": "DATE.PRECISION.ABOUT",
  "Bef.": "DATE.PRECISION.BEFORE",
  "Aft.": "DATE.PRECISION.AFTER",
};

const repeatableEvents = new Set([
  "marriage",
  "divorce",
  "residence",
  "job",
  "education",
  "graduation",
  "census",
  "decoration",
  "emigration",
  "immigration",
  "military_service",
  "pacs",
  "separation",
  "relationship",
  "other",
]);

const NOMINATIM_API_URL =
  "https://nominatim.openstreetmap.org/search?format=json&q=";
