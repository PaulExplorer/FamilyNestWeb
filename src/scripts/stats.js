const statsModal = document.getElementById("stats-modal-overlay");
const openStatsModalButton = document.getElementById("stats-btn");
const closeStatsModalButton = document.getElementById("close-stats-modal-btn");

let charts = {}; // To keep track of chart instances

function destroyCharts() {
  Object.values(charts).forEach((chart) => {
    if (chart) {
      chart.destroy();
    }
  });
  charts = {};
}

openStatsModalButton.addEventListener("click", () => {
  statsModal.classList.add("open");
  loadStats();
});

closeStatsModalButton.addEventListener("click", () => {
  statsModal.classList.remove("open");
  destroyCharts();
});

statsModal.addEventListener("click", (e) => {
  if (e.target === statsModal) {
    statsModal.classList.remove("open");
    destroyCharts();
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && statsModal.classList.contains("open")) {
    statsModal.classList.remove("open");
    destroyCharts();
  }
});

function createChart(canvasId, type, data, options) {
  const ctx = document.getElementById(canvasId).getContext("2d");
  if (charts[canvasId]) {
    charts[canvasId].destroy();
  }
  charts[canvasId] = new Chart(ctx, { type, data, options });
}

function loadStats() {
  const stats = window.wasmBindings.get_stats();

  // Total Persons
  document.getElementById("total-persons").textContent = stats.total_persons;

  const chartOptions = {
    responsive: true,
    maintainAspectRatio: false,
    plugins: {
      legend: {
        labels: {
          color: "#e3e3e3",
        },
      },
    },
    scales: {
      y: {
        beginAtZero: true,
        ticks: { color: "#e3e3e3" },
        grid: { color: "rgba(227, 227, 227, 0.2)" },
      },
      x: {
        ticks: { color: "#e3e3e3" },
        grid: { color: "rgba(227, 227, 227, 0.2)" },
      },
    },
  };

  // Top 10 Lastnames
  createChart(
    "top-10-lastname-chart",
    "bar",
    {
      labels: stats.top_10_lastname.map((item) => item[0]),
      datasets: [
        {
          label: translate("STATS.LASTNAMES"),
          data: stats.top_10_lastname.map((item) => item[1]),
          backgroundColor: "rgba(54, 162, 235, 0.6)",
        },
      ],
    },
    chartOptions
  );

  // Top 10 Firstnames
  createChart(
    "top-10-firstname-chart",
    "bar",
    {
      labels: stats.top_10_firstname.map((item) => item[0]),
      datasets: [
        {
          label: translate("STATS.FIRSTNAMES"),
          data: stats.top_10_firstname.map((item) => item[1]),
          backgroundColor: "rgba(255, 99, 132, 0.6)",
        },
      ],
    },
    chartOptions
  );

  // Event Types
  createChart(
    "event-types-chart",
    "bar",
    {
      labels: stats.event_types.map((item) =>
        translate(eventTypesTranslateKey[item[0]])
      ),
      datasets: [
        {
          label: translate("STATS.EVENTS"),
          data: stats.event_types.map((item) => item[1]),
          backgroundColor: "rgba(75, 192, 192, 0.6)",
        },
      ],
    },
    chartOptions
  );

  // Ages when died
  const ageData = stats.ages_when_died;
  const ageLabels = [...new Set(ageData.map((d) => d[1]))].sort();
  const maleData = ageLabels.map(
    (label) => ageData.find((d) => d[0] === "M" && d[1] === label)?.[2] || 0
  );
  const femaleData = ageLabels.map(
    (label) => ageData.find((d) => d[0] === "F" && d[1] === label)?.[2] || 0
  );

  createChart(
    "ages-when-died-chart",
    "bar",
    {
      labels: ageLabels,
      datasets: [
        {
          label: translate("PERSON.SEX.MALE"),
          data: maleData,
          backgroundColor: "rgba(54, 162, 235, 0.6)",
        },
        {
          label: translate("PERSON.SEX.FEMALE"),
          data: femaleData,
          backgroundColor: "rgba(255, 99, 132, 0.6)",
        },
      ],
    },
    {
      ...chartOptions,
      scales: {
        ...chartOptions.scales,
        x: { ...chartOptions.scales.x, stacked: true },
        y: { ...chartOptions.scales.y, stacked: true },
      },
    }
  );

  const piePolarOptions = {
    responsive: true,
    maintainAspectRatio: false,
    plugins: { legend: { labels: { color: "#e3e3e3" } } },
  };

  // Children per family
  createChart(
    "child-per-family-chart",
    "pie",
    {
      labels: stats.child_per_family.map((item) =>
        translate("STATS.CHILDREN", { count: item[0] })
      ),
      datasets: [
        {
          data: stats.child_per_family.map((item) => item[1]),
        },
      ],
    },
    piePolarOptions
  );

  // Has Photo
  createChart(
    "as-photo-chart",
    "pie",
    {
      labels: [translate("STATS.WITH_PHOTO"), translate("STATS.WITHOUT_PHOTO")],
      datasets: [
        {
          data: stats.as_photo
            .sort((a, b) => (a[0] === b[0] ? 0 : a[0] ? -1 : 1))
            .map((item) => item[1]), // true first
          backgroundColor: [
            "rgba(75, 192, 192, 0.6)",
            "rgba(255, 99, 132, 0.6)",
          ],
        },
      ],
    },
    piePolarOptions
  );

  // Origin Country
  createChart(
    "origin-country-chart",
    "polarArea",
    {
      labels: stats.origin_country.map((item) => item[0]),
      datasets: [
        {
          data: stats.origin_country.map((item) => item[1]),
        },
      ],
    },
    piePolarOptions
  );

  // Gender Distribution
  createChart(
    "gender-distribution-chart",
    "pie",
    {
      labels: stats.gender_distribution.map((item) => item[0]),
      datasets: [
        {
          data: stats.gender_distribution.map((item) => item[1]),
          backgroundColor: [
            "rgba(54, 162, 235, 0.6)",
            "rgba(255, 99, 132, 0.6)",
            "rgba(201, 203, 207, 0.6)",
          ],
        },
      ],
    },
    piePolarOptions
  );

  // With Sources
  createChart(
    "with-sources-chart",
    "pie",
    {
      labels: [
        translate("STATS.WITH_SOURCES"),
        translate("STATS.WITHOUT_SOURCES"),
      ],
      datasets: [
        {
          data: stats.with_sources
            .sort((a, b) => (a[0] === b[0] ? 0 : a[0] ? -1 : 1))
            .map((item) => item[1]), // true first
          backgroundColor: [
            "rgba(75, 192, 192, 0.6)",
            "rgba(255, 99, 132, 0.6)",
          ],
        },
      ],
    },
    piePolarOptions
  );

  // Life Expectancy by Century
  createChart(
    "life-expectancy-chart",
    "bar",
    {
      labels: stats.life_expectancy_by_century.map((item) =>
        translate("STATS.CENTURY", { century: item[0] })
      ),
      datasets: [
        {
          label: translate("STATS.AGE"),
          data: stats.life_expectancy_by_century.map((item) => item[1]),
          backgroundColor: "rgba(153, 102, 255, 0.6)",
        },
      ],
    },
    {
      ...chartOptions,
      plugins: {
        ...chartOptions.plugins,
        legend: {
          display: false,
        },
      },
      scales: {
        ...chartOptions.scales,
        y: {
          ...chartOptions.scales.y,
          title: {
            display: true,
            text: translate("STATS.AGE"),
            color: "#e3e3e3",
          },
        },
      },
    }
  );

  // Birth Months
  createChart(
    "birth-months-chart",
    "bar",
    {
      labels: stats.birth_months.map((item) => translate(item[0])),
      datasets: [
        {
          label: translate("STATS.BIRTH_MONTHS"),
          data: stats.birth_months.map((item) => item[1]),
          backgroundColor: "rgba(255, 206, 86, 0.6)",
        },
      ],
    },
    chartOptions
  );
}
